//! Controlled operating-system process handoffs initiated by the terminal UI.
//!
//! These functions do not own application state or terminal rendering. Their
//! callers decide when to run them and how to present success or failure.

use std::{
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
    let mut child = Command::new(command);
    child.arg("-t").arg(title).arg("-");
    let output = story_process::run_bounded(
        &mut child,
        Some(pdf),
        story_process::ProcessLimits {
            timeout: std::time::Duration::from_secs(30),
            stdout_bytes: 1024 * 1024,
            stderr_bytes: 1024 * 1024,
        },
    )
    .map_err(|error| match error {
        story_process::ProcessError::Launch(error)
            if error.kind() == std::io::ErrorKind::NotFound =>
        {
            "No CUPS-compatible `lp` command is installed; save the PDF using Enter instead"
                .to_owned()
        }
        error => format!("Could not run `lp`: {error}"),
    })?;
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
