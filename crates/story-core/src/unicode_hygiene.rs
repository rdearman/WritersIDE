//! Non-destructive inspection and explicitly selected normalisation of unusual
//! whitespace and invisible Unicode characters in manuscript text.
//!
//! Scanning never rewrites source text. Callers can present findings for review
//! and apply only the exact, source-validated occurrences selected by an author.

use std::ops::Range;

use serde::{Deserialize, Serialize};

/// Project policy for unusual whitespace encountered at a controlled text
/// insertion boundary. Normalisation remains explicit; inspection never
/// changes canonical manuscript text by itself.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UnicodeInputPolicy {
    /// Preserve inserted bytes without opening a review.
    Preserve,
    /// Pause for author review when unusual characters are present.
    Review,
    /// Apply only fully unambiguous, source-mapped safe whitespace changes.
    #[default]
    Normalise,
}

/// Project-local insertion policy, with optional document-language overrides.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UnicodeHygienePolicy {
    pub default: UnicodeInputPolicy,
    pub language_overrides: std::collections::BTreeMap<String, UnicodeInputPolicy>,
}

impl Default for UnicodeHygienePolicy {
    fn default() -> Self {
        Self {
            // English projects prevent common non-standard spacing from
            // entering new prose; ambiguous characters still require review.
            default: UnicodeInputPolicy::Normalise,
            language_overrides: std::collections::BTreeMap::new(),
        }
    }
}

impl UnicodeHygienePolicy {
    pub fn policy_for_language(&self, language: Option<&str>) -> UnicodeInputPolicy {
        let Some(language) = language else {
            return self.default;
        };
        let mut candidate = language;
        loop {
            if let Some((_, policy)) = self
                .language_overrides
                .iter()
                .find(|(tag, _)| tag.eq_ignore_ascii_case(candidate))
            {
                return *policy;
            }
            let Some((parent, _)) = candidate.rsplit_once('-') else {
                break;
            };
            candidate = parent;
        }
        self.default
    }

    pub fn validate(&self) -> Result<(), String> {
        for language in self.language_overrides.keys() {
            if !super::is_valid_language_tag(language) {
                return Err(format!("invalid BCP 47 language override '{language}'"));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HygieneAction {
    /// A line ending may be normalised to the canonical LF representation.
    NormalizeLineEnding,
    /// Replace unusual spacing with an ordinary U+0020 space.
    ReplaceWithSpace,
    /// Remove an invisible character that has no semantic text role.
    Remove,
    /// Preserve until the author decides; this character may be meaningful.
    Review,
    /// Report a control or bidi character without offering a default edit.
    Inspect,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnicodeHygieneFinding {
    /// UTF-8 byte range in the inspected source. CRLF findings cover both bytes.
    pub byte_range: Range<usize>,
    /// One-based line and Unicode-scalar column in the original source.
    pub line: usize,
    pub column: usize,
    /// Exact source text covered by `byte_range`; used to reject stale previews.
    pub matched: String,
    pub code_point: String,
    pub name: String,
    pub action: HygieneAction,
    pub suggested_replacement: Option<String>,
}

/// Result of applying a project policy at a controlled text-ingestion
/// boundary. `findings` always describe the exact input bytes; only safe
/// replacements are applied when the policy explicitly requests normalising.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnicodeInputResult {
    pub text: String,
    pub findings: Vec<UnicodeHygieneFinding>,
    pub normalised_count: usize,
}

pub fn apply_input_policy(
    source: &str,
    language: Option<&str>,
    policy: UnicodeInputPolicy,
) -> Result<UnicodeInputResult, String> {
    let findings = inspect(source, language);
    let selected = match policy {
        UnicodeInputPolicy::Preserve | UnicodeInputPolicy::Review => Vec::new(),
        UnicodeInputPolicy::Normalise => findings
            .iter()
            .filter(|finding| finding.suggested_replacement.is_some())
            .map(|finding| finding.byte_range.clone())
            .collect(),
    };
    let normalised_count = selected.len();
    let text = apply_selected(source, &findings, &selected)?;
    Ok(UnicodeInputResult {
        text,
        findings,
        normalised_count,
    })
}

/// Inspect text without modifying it. English/default-language strict mode
/// identifies unusual spacing for review and proposes conservative fixes.
/// French typography is preserved by default because NBSP/NNBSP are expected
/// before punctuation such as `;?!:`.
pub fn inspect(text: &str, language: Option<&str>) -> Vec<UnicodeHygieneFinding> {
    let primary_language = language.and_then(|tag| tag.split(['-', '_']).next());
    let french = primary_language.is_some_and(|tag| tag.eq_ignore_ascii_case("fr"));
    let zero_width_space_may_be_semantic = primary_language.is_some_and(|tag| {
        ["th", "lo", "km", "my", "zh", "ja"]
            .iter()
            .any(|language| tag.eq_ignore_ascii_case(language))
    });
    let chars = text.char_indices().collect::<Vec<_>>();
    let code_ranges = markdown_code_ranges(text);
    let mut findings = Vec::new();
    let mut line = 1usize;
    let mut column = 1usize;
    let mut index = 0usize;

    while index < chars.len() {
        let (start, ch) = chars[index];
        let end = chars.get(index + 1).map_or(text.len(), |(next, _)| *next);

        if ch == '\r' {
            let crlf = chars.get(index + 1).is_some_and(|(_, next)| *next == '\n');
            let range_end = if crlf { end + 1 } else { end };
            findings.push(finding(
                text,
                start..range_end,
                line,
                column,
                (
                    if crlf { "U+000D U+000A" } else { "U+000D" },
                    if crlf {
                        "CRLF line ending"
                    } else {
                        "carriage return"
                    },
                    HygieneAction::NormalizeLineEnding,
                    Some("\n".into()),
                ),
            ));
            line += 1;
            column = 1;
            index += if crlf { 2 } else { 1 };
            continue;
        }

        if ch == '\n' {
            line += 1;
            column = 1;
            index += 1;
            continue;
        }

        let previous = index
            .checked_sub(1)
            .and_then(|previous| chars.get(previous))
            .map(|(_, ch)| *ch);
        let next = chars.get(index + 1).map(|(_, ch)| *ch);
        let french_nonbreaking_layout = french
            && matches!(ch as u32, 0x00A0 | 0x202F)
            && (previous == Some('«')
                || next.is_some_and(|next| matches!(next, ';' | ':' | '?' | '!' | '»')));
        // The Scrivener RTF importer uses a leading run of NBSPs to preserve
        // paragraph indentation without emitting Markdown's four-space code
        // block marker. Treat that run as semantic layout, not accidental
        // prose whitespace, so the default import policy cannot turn an
        // indented paragraph back into code.
        let nonbreaking_paragraph_indent = ch == '\u{00a0}'
            && text[..start]
                .rsplit(['\n', '\r'])
                .next()
                .is_some_and(|prefix| prefix.chars().all(|character| character == '\u{00a0}'));
        let protected_code = code_ranges.iter().any(|range| range.contains(&start));
        if !french_nonbreaking_layout
            && !nonbreaking_paragraph_indent
            && let Some((code_point, name, action, replacement)) = classify(ch)
        {
            let code_point = if code_point == "control character" {
                format!("U+{cp:04X}", cp = ch as u32)
            } else {
                code_point.to_owned()
            };
            let (action, replacement) = if protected_code {
                (HygieneAction::Inspect, None)
            } else if code_point == "U+200B" && zero_width_space_may_be_semantic {
                (HygieneAction::Review, None)
            } else {
                (action, replacement)
            };
            findings.push(finding(
                text,
                start..end,
                line,
                column,
                (&code_point, name, action, replacement),
            ));
        }
        column += 1;
        index += 1;
    }
    findings
}

/// Find Markdown code regions so hygiene previews never offer automatic
/// whitespace changes inside literal code. Such characters remain visible as
/// informational findings for deliberate inspection.
fn markdown_code_ranges(text: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut offset = 0usize;
    let mut fence: Option<(u8, usize)> = None;
    for line in text.split_inclusive('\n') {
        let content = line.strip_suffix('\n').unwrap_or(line);
        if let Some((marker, minimum)) = fence {
            ranges.push(offset..offset + content.len());
            if markdown_fence_closes(content, marker, minimum) {
                fence = None;
            }
        } else if let Some((marker, length)) = markdown_fence_opens(content) {
            fence = Some((marker, length));
            ranges.push(offset..offset + content.len());
        } else if content.starts_with('\t') || content.starts_with("    ") {
            ranges.push(offset..offset + content.len());
        } else {
            ranges.extend(inline_code_ranges(content, offset));
        }
        offset += line.len();
    }
    ranges
}

fn markdown_fence_opens(line: &str) -> Option<(u8, usize)> {
    let bytes = line.as_bytes();
    let mut start = 0usize;
    while start < bytes.len() && bytes[start] == b' ' && start < 4 {
        start += 1;
    }
    if start > 3 {
        return None;
    }
    let marker = *bytes.get(start)?;
    if !matches!(marker, b'`' | b'~') {
        return None;
    }
    let mut end = start;
    while bytes.get(end) == Some(&marker) {
        end += 1;
    }
    (end - start >= 3).then_some((marker, end - start))
}

fn markdown_fence_closes(line: &str, marker: u8, minimum: usize) -> bool {
    let bytes = line.as_bytes();
    let mut start = 0usize;
    while start < bytes.len() && bytes[start] == b' ' && start < 4 {
        start += 1;
    }
    if start > 3 || bytes.get(start) != Some(&marker) {
        return false;
    }
    let mut end = start;
    while bytes.get(end) == Some(&marker) {
        end += 1;
    }
    end - start >= minimum && bytes[end..].iter().all(u8::is_ascii_whitespace)
}

fn inline_code_ranges(line: &str, offset: usize) -> Vec<Range<usize>> {
    let bytes = line.as_bytes();
    let mut ranges = Vec::new();
    let mut opening: Option<(usize, usize)> = None;
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] != b'`' {
            index += 1;
            continue;
        }
        let start = index;
        while bytes.get(index) == Some(&b'`') {
            index += 1;
        }
        let length = index - start;
        match opening {
            Some((open_start, open_length)) if open_length == length => {
                ranges.push(offset + open_start..offset + index);
                opening = None;
            }
            None => opening = Some((start, length)),
            Some(_) => {}
        }
    }
    ranges
}

/// Apply only explicitly selected findings produced for this exact source.
/// A stale, overlapping, duplicated, or unsafe range rejects the whole edit.
pub fn apply_selected(
    source: &str,
    findings: &[UnicodeHygieneFinding],
    selected: &[Range<usize>],
) -> Result<String, String> {
    if selected.is_empty() {
        return Ok(source.to_owned());
    }
    let mut edits = selected
        .iter()
        .map(|range| {
            let finding = findings
                .iter()
                .find(|finding| finding.byte_range == *range)
                .ok_or_else(|| "selected Unicode finding is no longer available".to_owned())?;
            if range.start > range.end
                || range.end > source.len()
                || !source.is_char_boundary(range.start)
                || !source.is_char_boundary(range.end)
                || source.get(range.clone()) != Some(finding.matched.as_str())
            {
                return Err("manuscript changed since Unicode preview; scan again".to_owned());
            }
            let replacement = finding.suggested_replacement.clone().ok_or_else(|| {
                "selected character requires review and has no safe replacement".to_owned()
            })?;
            Ok((range.clone(), replacement))
        })
        .collect::<Result<Vec<_>, String>>()?;
    edits.sort_by_key(|(range, _)| range.start);
    if edits.windows(2).any(|pair| pair[0].0.end > pair[1].0.start) {
        return Err("selected Unicode findings overlap".into());
    }
    let mut result = source.to_owned();
    for (range, replacement) in edits.into_iter().rev() {
        result.replace_range(range, &replacement);
    }
    Ok(result)
}

fn finding(
    source: &str,
    byte_range: Range<usize>,
    line: usize,
    column: usize,
    description: (&str, &str, HygieneAction, Option<String>),
) -> UnicodeHygieneFinding {
    let (code_point, name, action, suggested_replacement) = description;
    UnicodeHygieneFinding {
        matched: source[byte_range.clone()].to_owned(),
        byte_range,
        line,
        column,
        code_point: code_point.into(),
        name: name.into(),
        action,
        suggested_replacement,
    }
}

fn classify(ch: char) -> Option<(&'static str, &'static str, HygieneAction, Option<String>)> {
    let cp = ch as u32;
    let space = || Some(" ".to_owned());
    let remove = || Some(String::new());
    let item = match cp {
        0x00A0 => (
            "U+00A0",
            "no-break space",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x1680 => (
            "U+1680",
            "Ogham space mark",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x202F => (
            "U+202F",
            "narrow no-break space",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x2002 => (
            "U+2002",
            "en space",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x2003 => (
            "U+2003",
            "em space",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x2009 => (
            "U+2009",
            "thin space",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x200A => (
            "U+200A",
            "hair space",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x2000 => (
            "U+2000",
            "en quad",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x2001 => (
            "U+2001",
            "em quad",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x2004 => (
            "U+2004",
            "three-per-em space",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x2005 => (
            "U+2005",
            "four-per-em space",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x2006 => (
            "U+2006",
            "six-per-em space",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x2007 => (
            "U+2007",
            "figure space",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x2008 => (
            "U+2008",
            "punctuation space",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x205F => (
            "U+205F",
            "medium mathematical space",
            HygieneAction::ReplaceWithSpace,
            space(),
        ),
        0x3000 => ("U+3000", "ideographic space", HygieneAction::Review, None),
        0x200B => (
            "U+200B",
            "zero-width space",
            HygieneAction::Remove,
            remove(),
        ),
        0x2060 => ("U+2060", "word joiner", HygieneAction::Remove, remove()),
        0xFEFF => (
            "U+FEFF",
            "zero-width no-break space / BOM",
            HygieneAction::Remove,
            remove(),
        ),
        0x200C => (
            "U+200C",
            "zero-width non-joiner",
            HygieneAction::Review,
            None,
        ),
        0x200D => ("U+200D", "zero-width joiner", HygieneAction::Review, None),
        0x00AD => ("U+00AD", "soft hyphen", HygieneAction::Review, None),
        0x061C => (
            "U+061C",
            "Arabic letter mark (bidi control)",
            HygieneAction::Inspect,
            None,
        ),
        0x200E => ("U+200E", "left-to-right mark", HygieneAction::Inspect, None),
        0x200F => ("U+200F", "right-to-left mark", HygieneAction::Inspect, None),
        0x2028 => ("U+2028", "line separator", HygieneAction::Review, None),
        0x2029 => ("U+2029", "paragraph separator", HygieneAction::Review, None),
        0x202A => (
            "U+202A",
            "left-to-right embedding (bidi control)",
            HygieneAction::Inspect,
            None,
        ),
        0x202B => (
            "U+202B",
            "right-to-left embedding (bidi control)",
            HygieneAction::Inspect,
            None,
        ),
        0x202C => (
            "U+202C",
            "pop directional formatting (bidi control)",
            HygieneAction::Inspect,
            None,
        ),
        0x202D => (
            "U+202D",
            "left-to-right override (bidi control)",
            HygieneAction::Inspect,
            None,
        ),
        0x202E => (
            "U+202E",
            "right-to-left override (bidi control)",
            HygieneAction::Inspect,
            None,
        ),
        0x2066 => (
            "U+2066",
            "left-to-right isolate (bidi control)",
            HygieneAction::Inspect,
            None,
        ),
        0x2067 => (
            "U+2067",
            "right-to-left isolate (bidi control)",
            HygieneAction::Inspect,
            None,
        ),
        0x2068 => (
            "U+2068",
            "first-strong isolate (bidi control)",
            HygieneAction::Inspect,
            None,
        ),
        0x2069 => (
            "U+2069",
            "pop directional isolate (bidi control)",
            HygieneAction::Inspect,
            None,
        ),
        0x0000..=0x0008 | 0x000B..=0x000C | 0x000E..=0x001F => (
            "control character",
            "embedded C0 control",
            HygieneAction::Inspect,
            None,
        ),
        0x007F..=0x009F => (
            "control character",
            "embedded C1 control",
            HygieneAction::Inspect,
            None,
        ),
        _ => return None,
    };
    Some(item)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_policy_defaults_to_safe_normalisation_and_language_overrides_inherit_by_tag() {
        let mut policy = UnicodeHygienePolicy::default();
        assert_eq!(
            policy.policy_for_language(Some("en-GB")),
            UnicodeInputPolicy::Normalise
        );
        policy.default = UnicodeInputPolicy::Preserve;
        policy
            .language_overrides
            .insert("fr".into(), UnicodeInputPolicy::Normalise);
        policy
            .language_overrides
            .insert("en-GB".into(), UnicodeInputPolicy::Review);

        assert_eq!(
            policy.policy_for_language(Some("en-GB")),
            UnicodeInputPolicy::Review
        );
        assert_eq!(
            policy.policy_for_language(Some("en-GB-x-private")),
            UnicodeInputPolicy::Review
        );
        assert_eq!(
            policy.policy_for_language(Some("fr-CA")),
            UnicodeInputPolicy::Normalise
        );
        assert_eq!(
            policy.policy_for_language(Some("it-IT")),
            UnicodeInputPolicy::Preserve
        );
        assert_eq!(
            policy.policy_for_language(None),
            UnicodeInputPolicy::Preserve
        );
        assert!(policy.validate().is_ok());

        policy
            .language_overrides
            .insert("en--GB".into(), UnicodeInputPolicy::Review);
        assert!(policy.validate().is_err());
    }

    #[test]
    fn default_english_input_policy_normalises_only_unambiguous_spacing() {
        let policy = UnicodeHygienePolicy::default();
        let result = apply_input_policy(
            "A\u{00a0}B\u{200b}C\u{200d}D",
            Some("en-GB"),
            policy.policy_for_language(Some("en-GB")),
        )
        .unwrap();
        assert_eq!(result.text, "A BC\u{200d}D");
        assert_eq!(result.normalised_count, 2);
        assert!(result.findings.iter().any(|finding| {
            finding.code_point == "U+200D" && finding.suggested_replacement.is_none()
        }));
    }

    #[test]
    fn imported_nonbreaking_paragraph_indentation_survives_default_policy() {
        let source =
            "\u{00a0}\u{00a0}Indented prose.\nOrdinary\u{00a0}spacing.\n\u{00a0}Next indent.";
        let result =
            apply_input_policy(source, Some("en-GB"), UnicodeInputPolicy::Normalise).unwrap();
        assert_eq!(
            result.text,
            "\u{00a0}\u{00a0}Indented prose.\nOrdinary spacing.\n\u{00a0}Next indent."
        );
        assert_eq!(result.normalised_count, 1);
        assert_eq!(result.findings.len(), 1);
        assert_eq!(result.findings[0].byte_range, 28..30);
        assert_eq!(
            result.findings[0].suggested_replacement.as_deref(),
            Some(" ")
        );
    }

    #[test]
    fn zero_width_space_requires_review_in_languages_that_use_it_for_breaking() {
        for language in ["th-TH", "lo-LA", "km-KH", "my-MM", "zh-Hans", "ja-JP"] {
            let findings = inspect("word\u{200b}boundary", Some(language));
            assert_eq!(findings.len(), 1, "language {language}");
            assert_eq!(
                findings[0].action,
                HygieneAction::Review,
                "language {language}"
            );
            assert!(
                findings[0].suggested_replacement.is_none(),
                "language {language}"
            );
        }
        let english = inspect("word\u{200b}boundary", Some("en-GB"));
        assert_eq!(english[0].action, HygieneAction::Remove);
    }

    #[test]
    fn import_boundary_policy_preserves_review_and_changes_only_safe_selected_spacing() {
        let source = "A\u{00a0}B\n\n  literal\u{200c} code";
        let review = apply_input_policy(source, Some("en-GB"), UnicodeInputPolicy::Review).unwrap();
        assert_eq!(review.text, source);
        assert_eq!(review.normalised_count, 0);
        assert!(!review.findings.is_empty());

        let normalised =
            apply_input_policy(source, Some("en-GB"), UnicodeInputPolicy::Normalise).unwrap();
        assert_eq!(normalised.text, "A B\n\n  literal\u{200c} code");
        assert_eq!(normalised.normalised_count, 1);
        assert!(normalised.findings.iter().any(|finding| {
            finding.code_point == "U+200C" && finding.suggested_replacement.is_none()
        }));

        let preserve =
            apply_input_policy(source, Some("en-GB"), UnicodeInputPolicy::Preserve).unwrap();
        assert_eq!(preserve.text, source);
        assert_eq!(preserve.normalised_count, 0);
    }

    #[test]
    fn import_boundary_policy_respects_french_no_break_punctuation() {
        let source = "Bonjour\u{00a0}: oui";
        let result =
            apply_input_policy(source, Some("fr-FR"), UnicodeInputPolicy::Normalise).unwrap();
        assert_eq!(result.text, source);
        assert_eq!(result.normalised_count, 0);
        assert!(result.findings.is_empty());
    }

    #[test]
    fn strict_english_inspection_classifies_spacing_controls_and_line_endings() {
        let source = "one\u{00A0}two\u{202F}three\u{200B}\u{2060}\u{FEFF}\r\nlast\r";
        let findings = inspect(source, Some("en-GB"));
        assert_eq!(findings.len(), 7);
        assert_eq!(findings[0].name, "no-break space");
        assert_eq!(findings[0].suggested_replacement.as_deref(), Some(" "));
        assert_eq!(findings[1].name, "narrow no-break space");
        assert_eq!(findings[2].action, HygieneAction::Remove);
        assert_eq!(findings[3].name, "word joiner");
        assert_eq!(findings[4].name, "zero-width no-break space / BOM");
        assert_eq!(findings[5].name, "CRLF line ending");
        assert_eq!(&source[findings[5].byte_range.clone()], "\r\n");
        assert_eq!(findings[6].line, 2);
        assert_eq!(findings[6].name, "carriage return");
    }

    #[test]
    fn inspection_preserves_normal_spacing_indentation_french_typography_and_graphemes() {
        let source = "a b\t\n\r\nCafé e\u{301} 👩‍💻 Bonjour\u{202F}!";
        let findings = inspect(source, Some("fr-FR"));
        assert_eq!(
            findings.len(),
            2,
            "only line endings and the ZWJ are reported"
        );
        assert!(
            findings
                .iter()
                .any(|finding| finding.action == HygieneAction::NormalizeLineEnding)
        );
        let zwj = findings
            .iter()
            .find(|finding| finding.name == "zero-width joiner")
            .unwrap();
        assert_eq!(zwj.action, HygieneAction::Review);
        assert!(zwj.suggested_replacement.is_none());
        assert!(
            findings
                .iter()
                .all(|finding| finding.name != "narrow no-break space")
        );
        assert_eq!(source, "a b\t\n\r\nCafé e\u{301} 👩‍💻 Bonjour\u{202F}!");
    }

    #[test]
    fn french_nonbreaking_spaces_are_preserved_only_in_typographic_context() {
        let source = "«\u{00A0}bonjour\u{202F}; texte\u{00A0}ordinaire";
        let findings = inspect(source, Some("fr-FR"));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].name, "no-break space");
        assert_eq!(&source[findings[0].byte_range.clone()], "\u{00A0}");
        assert!(findings[0].column > 1);
    }

    #[test]
    fn markdown_code_regions_are_reported_without_destructive_suggestions() {
        let source = "ordinary\u{00A0}space\n    literal\u{00A0}code\n```text\nzero\u{200B}width\n```\ninline `thin\u{202F}space`";
        let findings = inspect(source, Some("en-GB"));
        assert_eq!(findings.len(), 4);

        let ordinary = findings
            .iter()
            .find(|finding| finding.code_point == "U+00A0")
            .unwrap();
        assert_eq!(ordinary.action, HygieneAction::ReplaceWithSpace);
        assert_eq!(ordinary.suggested_replacement.as_deref(), Some(" "));

        for finding in findings
            .iter()
            .filter(|finding| finding.byte_range.start > ordinary.byte_range.start)
        {
            assert_eq!(finding.action, HygieneAction::Inspect);
            assert_eq!(finding.suggested_replacement, None);
        }
        assert!(apply_selected(source, &findings, &[findings[1].byte_range.clone()]).is_err());
    }

    #[test]
    fn bidi_and_ambiguous_joiners_are_inspection_only_and_never_auto_removed() {
        let findings = inspect("x\u{202E}y\u{200D}z", Some("en-GB"));
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].action, HygieneAction::Inspect);
        assert!(findings[0].suggested_replacement.is_none());
        assert_eq!(findings[1].action, HygieneAction::Review);
        assert!(findings[1].suggested_replacement.is_none());
    }

    #[test]
    fn embedded_control_reports_its_exact_codepoint() {
        let findings = inspect("a\u{0001}b", Some("en-GB"));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].code_point, "U+0001");
        assert_eq!(findings[0].name, "embedded C0 control");
    }

    #[test]
    fn selected_normalisation_is_source_validated_and_changes_only_selected_occurrences() {
        let source = "a\u{00A0}b\u{200B}c";
        let findings = inspect(source, Some("en-GB"));
        let normalized =
            apply_selected(source, &findings, &[findings[1].byte_range.clone()]).unwrap();
        assert_eq!(normalized, "a\u{00A0}bc");
        assert!(apply_selected("changed", &findings, &[findings[0].byte_range.clone()]).is_err());
    }
}
