//! Application-facing backup status and management workflow.
//!
//! Archive discovery and state validation remain in `backup_policy`.

use super::*;

impl AppState {
    pub(super) fn open_backup_status(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let project = self.app.get_project()?;
        let project_id = project.id.to_string();
        let destination = if self.editor_preferences.backup_destination.trim().is_empty() {
            backup_policy::default_destination(&project_id)?
        } else {
            PathBuf::from(self.editor_preferences.backup_destination.trim())
        };
        let mut lines = vec![format!("Project: {}", project.title)];
        lines.push(format!("Backup destination: {}", destination.display()));
        match backup_policy::load_state(&destination, &project_id) {
            Ok(state) => match (state.last_archive, state.last_success_unix) {
                (Some(archive), Some(timestamp)) => {
                    let safe_path = archive
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| {
                            name.starts_with(&format!("wide-auto-{project_id}-"))
                                && name.ends_with(".wide.zip")
                        })
                        && archive
                            .parent()
                            .and_then(|parent| parent.canonicalize().ok())
                            == destination.canonicalize().ok();
                    let archive_status = if safe_path {
                        match std::fs::symlink_metadata(&archive) {
                            Ok(metadata)
                                if metadata.is_file() && !metadata.file_type().is_symlink() =>
                            {
                                format!("present · {} bytes", metadata.len())
                            }
                            Ok(_) => "missing or not a regular archive".into(),
                            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                                "missing from the configured destination".into()
                            }
                            Err(error) => format!("cannot inspect archive: {error}"),
                        }
                    } else {
                        "recorded path does not match this project's managed backup location".into()
                    };
                    let recorded_at = i64::try_from(timestamp)
                        .ok()
                        .and_then(|value| time::OffsetDateTime::from_unix_timestamp(value).ok())
                        .map(|value| {
                            let date = value.date();
                            format!(
                                "{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC",
                                date.year(),
                                date.month() as u8,
                                date.day(),
                                value.hour(),
                                value.minute(),
                                value.second()
                            )
                        })
                        .unwrap_or_else(|| "unavailable (invalid recorded timestamp)".into());
                    lines.push(format!("Last successful backup: {recorded_at}"));
                    lines.push(format!("Recorded archive: {}", archive.display()));
                    lines.push(format!("Archive status: {archive_status}"));
                    lines.push("Integrity was verified when WIDE created the archive; this view does not re-verify its contents.".into());
                }
                _ => lines
                    .push("No successful automatic backup is recorded for this project.".into()),
            },
            Err(error) => lines.push(format!("Backup status could not be read safely: {error}")),
        }
        lines.push("Esc closes this status view.".into());
        self.help_panel = Some(HelpPanel {
            title: "Backup Status".into(),
            lines,
            scroll: 0,
        });
        self.menu_state.close();
        self.message = "Backup Status · arrows scroll · Esc closes".into();
        Ok(())
    }
}
