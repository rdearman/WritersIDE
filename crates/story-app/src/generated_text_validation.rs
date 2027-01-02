//! Inspect generated publication text and report Unicode hygiene without
//! changing the manuscript or publication artifact.

use super::{AppError, Result};
use std::{io::Read, process::Command};

pub(crate) fn generated_xml_text(source: &str) -> std::result::Result<String, String> {
    use quick_xml::events::Event;

    let mut reader = quick_xml::Reader::from_str(source);
    reader.config_mut().trim_text(false);
    let mut text = String::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                if matches!(event.local_name().as_ref(), b"p" | b"h" | b"li")
                    && !text.is_empty()
                    && !text.ends_with('\n')
                {
                    text.push('\n');
                }
            }
            Ok(Event::Empty(event)) => match event.local_name().as_ref() {
                b"br" | b"cr" => text.push('\n'),
                b"tab" => text.push('\t'),
                _ => {}
            },
            Ok(Event::Text(event)) => {
                let decoded = event
                    .xml_content(quick_xml::XmlVersion::Implicit1_0)
                    .map_err(|error| format!("decode generated XML text: {error}"))?;
                text.push_str(
                    &quick_xml::escape::unescape(&decoded)
                        .map_err(|error| format!("decode generated XML entity: {error}"))?,
                );
            }
            Ok(Event::GeneralRef(event)) => {
                let reference = event
                    .xml_content(quick_xml::XmlVersion::Implicit1_0)
                    .map_err(|error| format!("decode generated XML reference: {error}"))?;
                if let Some(character) = event
                    .resolve_char_ref()
                    .map_err(|error| format!("decode generated XML character: {error}"))?
                {
                    text.push(character);
                } else {
                    text.push_str(
                        &quick_xml::escape::unescape(&format!("&{reference};"))
                            .map_err(|error| format!("decode generated XML entity: {error}"))?,
                    );
                }
            }
            Ok(Event::End(event)) if matches!(event.local_name().as_ref(), b"p" | b"h" | b"li") => {
                if !text.ends_with('\n') {
                    text.push('\n');
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(format!("parse generated XML: {error}")),
        }
    }
    Ok(text)
}

pub(crate) fn generated_text_payloads_with_extractors(
    format: story_document::CompileFormat,
    bytes: &[u8],
    pdf_extractor: &std::ffi::OsStr,
    ebook_extractor: &std::ffi::OsStr,
) -> std::result::Result<Vec<(String, String)>, String> {
    use std::io::Read;

    match format {
        story_document::CompileFormat::PlainText
        | story_document::CompileFormat::Markdown
        | story_document::CompileFormat::Latex => {
            let text = std::str::from_utf8(bytes)
                .map_err(|error| format!("generated text is not UTF-8: {error}"))?;
            Ok(vec![(format.extension().to_owned(), text.to_owned())])
        }
        story_document::CompileFormat::Html => {
            let xml = std::str::from_utf8(bytes)
                .map_err(|error| format!("generated HTML is not UTF-8: {error}"))?;
            Ok(vec![(
                format.extension().to_owned(),
                generated_xml_text(xml)?,
            )])
        }
        story_document::CompileFormat::Epub
        | story_document::CompileFormat::Docx
        | story_document::CompileFormat::Odt => {
            let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
                .map_err(|error| format!("open generated archive: {error}"))?;
            let mut payloads = Vec::new();
            for index in 0..archive.len() {
                let mut file = archive
                    .by_index(index)
                    .map_err(|error| format!("read generated archive entry: {error}"))?;
                let name = file.name().to_owned();
                let relevant = match format {
                    story_document::CompileFormat::Epub => {
                        name.ends_with(".xhtml") || name.ends_with(".html")
                    }
                    story_document::CompileFormat::Docx => matches!(
                        name.as_str(),
                        "word/document.xml" | "word/footnotes.xml" | "word/endnotes.xml"
                    ),
                    story_document::CompileFormat::Odt => name == "content.xml",
                    _ => false,
                };
                if relevant {
                    let mut xml = String::new();
                    file.read_to_string(&mut xml)
                        .map_err(|error| format!("read generated {name}: {error}"))?;
                    payloads.push((name, generated_xml_text(&xml)?));
                }
            }
            if payloads.is_empty() {
                return Err(format!(
                    "generated {} contains no readable manuscript text parts",
                    format.extension().to_ascii_uppercase()
                ));
            }
            Ok(payloads)
        }
        story_document::CompileFormat::Pdf | story_document::CompileFormat::TypstPdf => {
            match generated_pdf_text(bytes, pdf_extractor)? {
                Some(text) => Ok(vec![("generated.pdf".into(), text)]),
                None => Ok(Vec::new()),
            }
        }
        story_document::CompileFormat::Rtf => {
            let text = story_import::extract_rtf_text_for_validation(bytes)
                .map_err(|error| format!("extract generated RTF text: {error}"))?;
            Ok(vec![("generated.rtf".into(), text)])
        }
        story_document::CompileFormat::Azw3 | story_document::CompileFormat::Mobi => {
            let extension = format.extension();
            match generated_kindle_text(bytes, extension, ebook_extractor)? {
                Some(text) => Ok(vec![(format!("generated.{extension}"), text)]),
                None => Ok(Vec::new()),
            }
        }
    }
}

pub(crate) fn generated_kindle_text(
    bytes: &[u8],
    extension: &str,
    converter: &std::ffi::OsStr,
) -> std::result::Result<Option<String>, String> {
    let staging = tempfile::Builder::new()
        .prefix("wide-output-check-")
        .tempdir()
        .map_err(|error| format!("create private output-inspection directory: {error}"))?;
    let input_path = staging.path().join(format!("publication.{extension}"));
    let output_path = staging.path().join("publication.txt");
    let config_path = staging.path().join("calibre-config");
    std::fs::create_dir(&config_path)
        .map_err(|error| format!("create temporary Calibre settings directory: {error}"))?;
    std::fs::write(&input_path, bytes)
        .map_err(|error| format!("stage generated {extension} for local inspection: {error}"))?;

    let mut command = Command::new(converter);
    command
        .arg(&input_path)
        .arg(&output_path)
        .env("CALIBRE_CONFIG_DIRECTORY", &config_path);
    let output = match story_process::run_bounded(
        &mut command,
        None,
        story_process::ProcessLimits {
            timeout: std::time::Duration::from_secs(120),
            stdout_bytes: 1024 * 1024,
            stderr_bytes: 1024 * 1024,
        },
    ) {
        Ok(output) => output,
        Err(story_process::ProcessError::Launch(error))
            if error.kind() == std::io::ErrorKind::NotFound =>
        {
            return Ok(None);
        }
        Err(error) => return Err(format!("run local ebook-convert: {error}")),
    };
    if !output.status.success() {
        return Ok(None);
    }
    const MAX_EXTRACTED_TEXT_BYTES: u64 = 16 * 1024 * 1024;
    let mut bytes = Vec::new();
    std::fs::File::open(&output_path)
        .map_err(|error| format!("open local ebook-convert text output: {error}"))?
        .take(MAX_EXTRACTED_TEXT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("read local ebook-convert text output: {error}"))?;
    if bytes.len() as u64 > MAX_EXTRACTED_TEXT_BYTES {
        return Err("local ebook-convert text output exceeded the 16 MiB inspection limit".into());
    }
    let text = String::from_utf8(bytes)
        .map_err(|error| format!("local ebook-convert text is not UTF-8: {error}"))?;
    Ok(Some(text))
}

pub(crate) fn generated_pdf_text(
    bytes: &[u8],
    extractor: &std::ffi::OsStr,
) -> std::result::Result<Option<String>, String> {
    use std::process::Command;

    let mut command = Command::new(extractor);
    command.args(["-enc", "UTF-8", "-", "-"]);
    let output = match story_process::run_bounded(
        &mut command,
        Some(bytes),
        story_process::ProcessLimits {
            timeout: std::time::Duration::from_secs(30),
            stdout_bytes: 16 * 1024 * 1024,
            stderr_bytes: 1024 * 1024,
        },
    ) {
        Ok(output) => output,
        Err(story_process::ProcessError::Launch(error))
            if error.kind() == std::io::ErrorKind::NotFound =>
        {
            return Ok(None);
        }
        Err(error) => return Err(format!("run local PDF text extractor: {error}")),
    };
    if !output.status.success() {
        return Err("local PDF text extraction failed".into());
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|error| format!("local PDF text is not UTF-8: {error}"))?;
    Ok(Some(text))
}

pub(crate) fn validate_generated_unicode(
    artifact: &mut story_document::CompileArtifact,
    language: Option<&str>,
) -> Result<()> {
    validate_generated_unicode_with_pdf_extractor(
        artifact,
        language,
        std::ffi::OsStr::new("pdftotext"),
    )
}

pub(crate) fn validate_generated_unicode_with_pdf_extractor(
    artifact: &mut story_document::CompileArtifact,
    language: Option<&str>,
    pdf_extractor: &std::ffi::OsStr,
) -> Result<()> {
    validate_generated_unicode_with_extractors(
        artifact,
        language,
        pdf_extractor,
        std::ffi::OsStr::new("ebook-convert"),
    )
}

pub(crate) fn validate_generated_unicode_with_extractors(
    artifact: &mut story_document::CompileArtifact,
    language: Option<&str>,
    pdf_extractor: &std::ffi::OsStr,
    ebook_extractor: &std::ffi::OsStr,
) -> Result<()> {
    let payloads = generated_text_payloads_with_extractors(
        artifact.format,
        &artifact.bytes,
        pdf_extractor,
        ebook_extractor,
    )
    .map_err(|error| AppError::Domain(format!("could not validate generated text: {error}")))?;
    if payloads.is_empty() {
        let message = match artifact.format {
            story_document::CompileFormat::Pdf | story_document::CompileFormat::TypstPdf => {
                "Generated PDF text was not inspected because the local pdftotext utility is unavailable".to_owned()
            }
            story_document::CompileFormat::Azw3 | story_document::CompileFormat::Mobi => format!(
                "Generated {} text was not inspected because the optional local ebook-convert utility is unavailable or could not read the artifact",
                artifact.format.extension().to_ascii_uppercase()
            ),
            _ => format!(
                "Generated {} text was not inspected because this format has no text extractor",
                artifact.format.extension().to_ascii_uppercase()
            ),
        };
        artifact
            .diagnostics
            .push(story_document::CompileDiagnostic {
                code: "generated-text-validation-unavailable".into(),
                category: "generated-text-validation".into(),
                severity: story_document::DiagnosticSeverity::Information,
                effective_level: None,
                message,
                remediation_hint: Some(
                    "Use a local format validator or inspect the publication before release".into(),
                ),
                source_entity_id: None,
                source_range: None,
                generated_file: Some(artifact.format.extension().to_owned()),
                generated_line: None,
                suppressed_by: None,
                suppressed: false,
            });
        return Ok(());
    }

    for (file, text) in payloads {
        for finding in story_core::unicode_hygiene::inspect(&text, language) {
            let (severity, remediation_hint) = match finding.action {
                story_core::unicode_hygiene::HygieneAction::Review
                | story_core::unicode_hygiene::HygieneAction::Inspect => (
                    story_document::DiagnosticSeverity::Information,
                    "Review this generated character in context; it may be intentional",
                ),
                story_core::unicode_hygiene::HygieneAction::NormalizeLineEnding
                | story_core::unicode_hygiene::HygieneAction::ReplaceWithSpace
                | story_core::unicode_hygiene::HygieneAction::Remove => (
                    story_document::DiagnosticSeverity::Warning,
                    "Review the source and generated text; publication output is never normalised automatically",
                ),
            };
            artifact
                .diagnostics
                .push(story_document::CompileDiagnostic {
                    code: format!(
                        "generated-{}",
                        finding
                            .code_point
                            .to_ascii_lowercase()
                            .replace("u+", "u")
                            .replace(' ', "-")
                    ),
                    category: "generated-text-unicode-hygiene".into(),
                    severity,
                    effective_level: None,
                    message: format!(
                        "{} in generated output at text line {}, column {}",
                        finding.code_point, finding.line, finding.column
                    ),
                    remediation_hint: Some(remediation_hint.into()),
                    source_entity_id: None,
                    source_range: None,
                    generated_file: Some(file.clone()),
                    generated_line: u32::try_from(finding.line).ok(),
                    suppressed_by: None,
                    suppressed: false,
                });
        }
    }
    Ok(())
}

pub(crate) fn import_unicode_feedback(
    policy: story_core::unicode_hygiene::UnicodeInputPolicy,
    findings: usize,
    normalised: usize,
) -> Option<String> {
    match policy {
        story_core::unicode_hygiene::UnicodeInputPolicy::Preserve => None,
        story_core::unicode_hygiene::UnicodeInputPolicy::Review if findings > 0 => Some(format!(
            "Unicode review: {findings} unusual character occurrence(s) were preserved; use Tools > Inspect Unicode after import"
        )),
        story_core::unicode_hygiene::UnicodeInputPolicy::Normalise if normalised > 0 => {
            let remaining = findings.saturating_sub(normalised);
            Some(format!(
                "Unicode import policy applied {normalised} safe spacing change(s); {remaining} occurrence(s) remain for review"
            ))
        }
        story_core::unicode_hygiene::UnicodeInputPolicy::Normalise if findings > 0 => {
            Some(format!(
                "Unicode review: {findings} occurrence(s) need manual review; no safe automatic change was available"
            ))
        }
        _ => None,
    }
}
