//! Print scope capture and external printer workflow.

use crate::editor_ops::{continuous_selected_text, joined_line_range};
use crate::external_process::submit_pdf_to_printer;
use crate::{
    AppState, FileBrowserPurpose, FileBrowserState, PrintScope, PrintScopeContext,
    compile_source_id_from_buffer_key, editor_position_byte, ordered_editor_positions,
};
pub(super) struct PrintExecutionState {
    pending: Option<PendingSystemPrint>,
}

impl Default for PrintExecutionState {
    fn default() -> Self {
        Self { pending: None }
    }
}

struct PendingSystemPrint {
    receiver: mpsc::Receiver<Result<String, String>>,
}

impl PrintExecutionState {
    fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    fn start(&mut self, receiver: mpsc::Receiver<Result<String, String>>) {
        self.pending = Some(PendingSystemPrint { receiver });
    }

    fn poll(&mut self) -> Option<Result<String, String>> {
        let pending = self.pending.as_ref()?;
        let completion = match pending.receiver.try_recv() {
            Ok(result) => Some(result),
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(
                "The system print worker ended before reporting a result".into(),
            )),
            Err(mpsc::TryRecvError::Empty) => None,
        };
        if completion.is_some() {
            self.pending = None;
        }
        completion
    }
}

#[cfg(test)]
mod state_tests {
    use super::PrintExecutionState;
    use std::sync::mpsc;

    #[test]
    fn print_state_keeps_pending_worker_until_completion_then_releases_it() {
        let mut state = PrintExecutionState::default();
        assert!(!state.is_pending());
        assert!(state.poll().is_none());

        let (sender, receiver) = mpsc::channel();
        state.start(receiver);
        assert!(state.is_pending());
        assert!(state.poll().is_none());

        sender.send(Ok("job-17".into())).unwrap();
        assert_eq!(state.poll(), Some(Ok("job-17".into())));
        assert!(!state.is_pending());
    }

    #[test]
    fn print_state_reports_a_worker_disconnect_and_clears_pending_state() {
        let mut state = PrintExecutionState::default();
        let (sender, receiver) = mpsc::channel();
        state.start(receiver);
        drop(sender);

        let result = state.poll().expect("disconnect completes the operation");
        assert_eq!(
            result.unwrap_err(),
            "The system print worker ended before reporting a result"
        );
        assert!(!state.is_pending());
    }
}
use std::{sync::mpsc, thread};

impl AppState {
    pub(super) fn start_print_file_browser(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let context = self.capture_print_scope_context();
        self.start_file_browser(FileBrowserPurpose::Compile(
            story_document::CompileFormat::Pdf,
        ))?;
        if let Some(browser) = self.file_browser.as_mut() {
            browser.print_scope = Some(PrintScope::EntireManuscript);
            browser.print_context = Some(context);
        }
        self.message =
            "Print PDF · Enter saves a copy · F5 sends to printer · Alt+S changes scope".into();
        Ok(())
    }

    pub(super) fn capture_print_scope_context(&self) -> PrintScopeContext {
        let Some(pane) = self.focused_registered_pane() else {
            return PrintScopeContext::default();
        };
        let current_source_id = compile_source_id_from_buffer_key(&pane.source_key);
        let continuous_source_ids = pane
            .continuous_edit
            .as_ref()
            .map(|context| {
                context
                    .sources
                    .iter()
                    .filter_map(|source| compile_source_id_from_buffer_key(&source.key))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let single_source_selection = pane
            .continuous_edit
            .as_ref()
            .and_then(|context| context.selection_anchor.as_ref())
            .is_none_or(|anchor| anchor.source_key == pane.source_key);
        let selected_text = single_source_selection
            .then(|| continuous_selected_text(&self.editor, pane, pane.cursor))
            .flatten()
            .or_else(|| {
                if pane
                    .continuous_edit
                    .as_ref()
                    .is_some_and(|context| context.selection_anchor.is_some())
                {
                    return None;
                }
                let anchor = pane.editor_selection?;
                let buffer = self.editor.get_buffer(&pane.source_key)?;
                let (start, end) = ordered_editor_positions(pane.cursor, anchor);
                let start = editor_position_byte(buffer.lines(), start.0, start.1);
                let end = editor_position_byte(buffer.lines(), end.0, end.1);
                (start < end)
                    .then(|| joined_line_range(buffer.lines(), start..end))
                    .flatten()
            });
        PrintScopeContext {
            current_source_id,
            current_title: pane.title.clone(),
            continuous_source_ids,
            selected_text,
        }
    }

    pub(super) fn start_system_print(&mut self, browser: &FileBrowserState) -> Result<(), String> {
        if self.print_execution.is_pending() {
            return Err("A PDF print job is already being submitted".into());
        }
        let FileBrowserPurpose::Compile(format) = browser.purpose else {
            return Err("System printing is only available from File → Print".into());
        };
        if format != story_document::CompileFormat::Pdf {
            return Err("System printing requires PDF; press F2 until PDF is selected".into());
        }
        self.save_all_before_transition("Print")
            .map_err(|error| format!("Print not started; resolve unsaved changes: {error}"))?;
        let scope = browser.print_scope.ok_or("No print scope was captured")?;
        let context = browser
            .print_context
            .as_ref()
            .ok_or("The print scope context was not captured")?;
        let design = story_document::BookDesign::default().profile();
        let artifact = match scope {
            PrintScope::Selection => {
                let source_id = context
                    .current_source_id
                    .as_deref()
                    .ok_or("Selection printing needs a manuscript document")?;
                let selection = context
                    .selected_text
                    .as_deref()
                    .ok_or("The selected text is no longer available")?;
                self.app.compile_artifact_from_selection(
                    story_document::CompileFormat::Pdf,
                    source_id,
                    &context.current_title,
                    selection,
                    design,
                )
            }
            PrintScope::CurrentDocument => {
                let source_id = context
                    .current_source_id
                    .as_ref()
                    .ok_or("The focused pane has no manuscript document")?;
                self.app.compile_artifact_for_source_ids(
                    story_document::CompileFormat::Pdf,
                    false,
                    design,
                    &std::collections::BTreeSet::from([source_id.clone()]),
                )
            }
            PrintScope::CurrentContinuousView => self.app.compile_artifact_for_source_ids(
                story_document::CompileFormat::Pdf,
                false,
                design,
                &context.continuous_source_ids.iter().cloned().collect(),
            ),
            PrintScope::EntireManuscript => self.app.compile_artifact_recording_failure(
                story_document::CompileFormat::Pdf,
                false,
                design,
            ),
        }
        .map_err(|error| format!("Print compilation failed: {error}"))?;
        let title = self
            .app
            .get_project()
            .map(|project| project.title)
            .unwrap_or_else(|_| "Manuscript".into());
        let (sender, receiver) = mpsc::channel();
        thread::Builder::new()
            .name("wide-system-print".into())
            .spawn(move || {
                let result = submit_pdf_to_printer(&artifact.bytes, &title);
                let _ = sender.send(result);
            })
            .map_err(|error| format!("Could not start the system print job: {error}"))?;
        self.print_execution.start(receiver);
        self.message = format!(
            "Submitting {} PDF to the default system printer in the background",
            context.label(scope)
        );
        Ok(())
    }

    pub(super) fn poll_pending_system_print(&mut self) -> bool {
        let Some(result) = self.print_execution.poll() else {
            return false;
        };
        self.message = match result {
            Ok(job) if job.is_empty() => "PDF accepted by the default system printer".into(),
            Ok(job) => format!("PDF accepted by the default system printer · {job}"),
            Err(error) => format!("System print failed; manuscript unchanged: {error}"),
        };
        true
    }
}
