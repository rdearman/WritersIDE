//! Controlled operating-system process handoffs initiated by the terminal UI.
//!
//! These functions do not own application state or terminal rendering. Their
//! callers decide when to run them and how to present success or failure.

use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

pub(super) fn submit_pdf_to_printer(pdf: &[u8], title: &str) -> Result<String, String> {
    submit_pdf_to_printer_command(std::ffi::OsStr::new("lp"), pdf, title)
}

pub(super) fn submit_pdf_to_printer_command(
    command: &std::ffi::OsStr,
    pdf: &[u8],
    title: &str,
) -> Result<String, String> {
    let mut child = Command::new(command)
        .arg("-t")
        .arg(title)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                "No CUPS-compatible `lp` command is installed; save the PDF using Enter instead"
                    .to_owned()
            } else {
                format!("Could not start `lp`: {error}")
            }
        })?;
    let Some(mut stdin) = child.stdin.take() else {
        return Err("The `lp` process did not accept PDF input".into());
    };
    if let Err(error) = stdin.write_all(pdf) {
        drop(stdin);
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!("Could not send the compiled PDF to `lp`: {error}"));
    }
    drop(stdin);
    let output = child
        .wait_with_output()
        .map_err(|error| format!("Could not read the `lp` result: {error}"))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if detail.is_empty() {
            format!("`lp` exited with {}", output.status)
        } else {
            detail
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

pub(super) fn open_with_system_viewer(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    let commands: &[(&str, &[&str])] = &[("xdg-open", &[]), ("gio", &["open"])];
    #[cfg(target_os = "macos")]
    let commands: &[(&str, &[&str])] = &[("open", &[])];
    #[cfg(target_os = "windows")]
    let commands: &[(&str, &[&str])] = &[("explorer", &[])];
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    let commands: &[(&str, &[&str])] = &[];

    let mut failures = Vec::new();
    for (program, prefix) in commands {
        let mut command = Command::new(program);
        command
            .args(*prefix)
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        match command.spawn() {
            Ok(_) => return Ok(()),
            Err(error) => failures.push(format!("{program}: {error}")),
        }
    }
    Err(format!(
        "Could not launch a system viewer for {} ({})",
        path.display(),
        failures.join("; ")
    )
    .into())
}
