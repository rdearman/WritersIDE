use sha2::{Digest, Sha256};
use std::{fs, io::Write, process::Command};

fn synthetic_ranperen_ods(path: &std::path::Path) {
    let xml = r#"<document-content xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0">
      <table:table table:name="Arc">
        <table:table-row><table:table-cell office:value-type="string"><text:p>Timeline</text:p></table:table-cell></table:table-row>
        <table:table-row><table:table-cell office:value-type="string"><text:p>Scene Description</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Purpose</text:p></table:table-cell></table:table-row>
        <table:table-row><table:table-cell office:value-type="string"><text:p>Opening</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Introduce the story</text:p></table:table-cell></table:table-row>
      </table:table>
    </document-content>"#;
    let file = fs::File::create(path).unwrap();
    let mut archive = zip::ZipWriter::new(file);
    archive
        .start_file("content.xml", zip::write::FileOptions::default())
        .unwrap();
    archive.write_all(xml.as_bytes()).unwrap();
    archive.finish().unwrap();
}

#[test]
fn ranperen_cli_imports_context_rows_and_refuses_overwrite() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("planning.ods");
    synthetic_ranperen_ods(&source);
    let original_fingerprint = format!("{:x}", Sha256::digest(fs::read(&source).unwrap()));
    let destination = temp.path().join("Imported");
    let executable = env!("CARGO_BIN_EXE_writers-ide");

    let imported = Command::new(executable)
        .args([
            "import-ranperen",
            source.to_str().unwrap(),
            destination.to_str().unwrap(),
            "Planning import",
        ])
        .output()
        .unwrap();
    assert!(
        imported.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&imported.stdout),
        String::from_utf8_lossy(&imported.stderr)
    );
    let stdout = String::from_utf8_lossy(&imported.stdout);
    assert!(
        stdout.contains("Ranperen import status: completed"),
        "{stdout}"
    );
    assert!(stdout.contains("1 scenes"), "{stdout}");
    let report: serde_json::Value = serde_json::from_slice(
        &fs::read(destination.join("exports/ranperen-import-report.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(report["result"]["status"], "completed");
    assert_eq!(report["result"]["source_rows"], 2);
    let references = fs::read_dir(destination.join("research/readings"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    let original_copy = references
        .iter()
        .find(|path| path.extension().is_some_and(|extension| extension == "ods"))
        .expect("original ODS workbook is retained");
    assert_eq!(fs::read(original_copy).unwrap(), fs::read(&source).unwrap());
    let readable_inventory = references
        .iter()
        .find(|path| path.extension().is_some_and(|extension| extension == "txt"))
        .expect("readable inventory is available in the Research library");
    assert!(
        fs::read_to_string(readable_inventory)
            .unwrap()
            .contains("Column 1: Timeline")
    );

    let marker = destination.join("author-marker.txt");
    fs::write(&marker, "preserve me").unwrap();
    let refused = Command::new(executable)
        .args([
            "import-ranperen",
            source.to_str().unwrap(),
            destination.to_str().unwrap(),
            "replacement attempt",
        ])
        .output()
        .unwrap();
    assert!(!refused.status.success());
    assert!(
        String::from_utf8_lossy(&refused.stderr)
            .contains("refusing to overwrite existing destination")
    );
    assert_eq!(fs::read_to_string(marker).unwrap(), "preserve me");
    assert_eq!(
        format!("{:x}", Sha256::digest(fs::read(&source).unwrap())),
        original_fingerprint
    );
}
