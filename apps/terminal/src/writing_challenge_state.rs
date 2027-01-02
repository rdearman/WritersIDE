//! Ephemeral challenge-session state and its start/finish lifecycle.

use super::{EditorDisplay, Workspace, pane_registry};
use serde::{Deserialize, Serialize};
use std::time::Instant;
use story_core::SceneId;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct ChallengeDraftFile {
    pub(super) version: u16,
    pub(super) challenge_id: String,
    pub(super) text: String,
    pub(super) target_words: u32,
    pub(super) mode: String,
    pub(super) duration_seconds: u32,
    pub(super) words_deleted: u32,
    pub(super) pauses_consumed: u32,
    #[serde(default)]
    pub(super) destination_scene: Option<SceneId>,
    pub(super) started_at: i64,
    pub(super) updated_at: i64,
}

#[derive(Clone, Debug)]
pub(super) struct ChallengeDraftPicker {
    pub(super) drafts: Vec<ChallengeDraftFile>,
    pub(super) selected: usize,
    pub(super) confirming_discard: bool,
}

#[derive(Clone, Debug)]
pub(super) struct ChallengeDraftSaveDialog {
    pub(super) draft: ChallengeDraftFile,
    pub(super) chapters: Vec<(story_core::NodeId, String)>,
    pub(super) selected_chapter: usize,
    pub(super) title: String,
    pub(super) title_cursor: usize,
    pub(super) title_selection_anchor: Option<usize>,
    pub(super) editing_title: bool,
}

#[derive(Clone, Debug)]
pub(super) struct ChallengeSetupDialog {
    pub(super) target_words: String,
    pub(super) duration_minutes: String,
    pub(super) mode: String,
    pub(super) inactivity_seconds: String,
    pub(super) grace_pauses: String,
    pub(super) deletion_words: String,
    pub(super) destinations: Vec<(SceneId, String)>,
    pub(super) destination: Option<SceneId>,
    pub(super) focus: usize,
}

#[derive(Clone, Debug)]
pub(super) struct ActiveWritingChallenge {
    pub(super) id: String,
    pub(super) buffer_id: String,
    pub(super) previous_buffer_id: String,
    pub(super) previous_pane_id: u64,
    pub(super) previous_pane_title: String,
    pub(super) previous_display: EditorDisplay,
    pub(super) previous_insertion_format: pane_registry::InlineFormatState,
    pub(super) initial_words: u32,
    pub(super) target_words: u32,
    pub(super) duration_seconds: u32,
    pub(super) deadline: Instant,
    pub(super) mode: String,
    pub(super) last_activity: Instant,
    pub(super) kamikaze_idle_seconds: u64,
    pub(super) previous_cursor: (usize, usize),
    pub(super) previous_scene: Option<SceneId>,
    pub(super) previous_selection: Option<(usize, usize)>,
    pub(super) previous_workspace: Workspace,
    pub(super) grace_pauses_remaining: u8,
    pub(super) penalties_applied: u32,
    pub(super) deletion_words_per_penalty: u32,
    pub(super) words_deleted: u32,
    pub(super) pauses_consumed: u32,
    pub(super) failure_taunt: String,
    pub(super) destination_scene: Option<SceneId>,
    pub(super) started_at: i64,
}

#[derive(Clone, Debug, Default)]
pub(super) struct WritingChallengeState {
    active: Option<ActiveWritingChallenge>,
    setup: Option<ChallengeSetupDialog>,
    draft_picker: Option<ChallengeDraftPicker>,
    draft_save: Option<ChallengeDraftSaveDialog>,
}

impl WritingChallengeState {
    pub(super) fn active(&self) -> Option<&ActiveWritingChallenge> {
        self.active.as_ref()
    }

    pub(super) fn active_mut(&mut self) -> Option<&mut ActiveWritingChallenge> {
        self.active.as_mut()
    }

    pub(super) fn is_active(&self) -> bool {
        self.active.is_some()
    }

    pub(super) fn is_idle(&self) -> bool {
        self.active.is_none()
    }

    pub(super) fn start(&mut self, challenge: ActiveWritingChallenge) {
        self.active = Some(challenge);
    }

    pub(super) fn finish(&mut self) {
        self.active = None;
    }

    pub(super) fn setup(&self) -> Option<&ChallengeSetupDialog> {
        self.setup.as_ref()
    }

    pub(super) fn setup_mut(&mut self) -> Option<&mut ChallengeSetupDialog> {
        self.setup.as_mut()
    }

    pub(super) fn open_setup(&mut self, setup: ChallengeSetupDialog) {
        self.setup = Some(setup);
    }

    pub(super) fn take_setup(&mut self) -> Option<ChallengeSetupDialog> {
        self.setup.take()
    }

    pub(super) fn close_setup(&mut self) {
        self.setup = None;
    }

    pub(super) fn draft_picker(&self) -> Option<&ChallengeDraftPicker> {
        self.draft_picker.as_ref()
    }

    pub(super) fn draft_picker_mut(&mut self) -> Option<&mut ChallengeDraftPicker> {
        self.draft_picker.as_mut()
    }

    pub(super) fn open_draft_picker(&mut self, picker: ChallengeDraftPicker) {
        self.draft_picker = Some(picker);
    }

    pub(super) fn close_draft_picker(&mut self) {
        self.draft_picker = None;
    }

    pub(super) fn draft_save(&self) -> Option<&ChallengeDraftSaveDialog> {
        self.draft_save.as_ref()
    }

    pub(super) fn draft_save_mut(&mut self) -> Option<&mut ChallengeDraftSaveDialog> {
        self.draft_save.as_mut()
    }

    pub(super) fn open_draft_save(&mut self, dialog: ChallengeDraftSaveDialog) {
        self.draft_save = Some(dialog);
    }

    pub(super) fn close_draft_save(&mut self) {
        self.draft_save = None;
    }

    pub(super) fn has_draft_dialog(&self) -> bool {
        self.draft_picker.is_some() || self.draft_save.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{ActiveWritingChallenge, ChallengeSetupDialog, WritingChallengeState};
    use crate::{EditorDisplay, Workspace, pane_registry};
    use std::time::Instant;

    fn challenge() -> ActiveWritingChallenge {
        ActiveWritingChallenge {
            id: "session-1".into(),
            buffer_id: "scratch:challenge".into(),
            previous_buffer_id: "scene:one".into(),
            previous_pane_id: 1,
            previous_pane_title: "Scene One".into(),
            previous_display: EditorDisplay::default(),
            previous_insertion_format: pane_registry::InlineFormatState::default(),
            initial_words: 0,
            target_words: 50,
            duration_seconds: 60,
            deadline: Instant::now(),
            mode: "pressure".into(),
            last_activity: Instant::now(),
            kamikaze_idle_seconds: 5,
            previous_cursor: (0, 0),
            previous_scene: None,
            previous_selection: None,
            previous_workspace: Workspace::Editor,
            grace_pauses_remaining: 0,
            penalties_applied: 0,
            deletion_words_per_penalty: 1,
            words_deleted: 0,
            pauses_consumed: 0,
            failure_taunt: String::new(),
            destination_scene: None,
            started_at: 0,
        }
    }

    #[test]
    fn challenge_owner_controls_active_lifecycle_and_allows_timing_updates() {
        let mut state = WritingChallengeState::default();
        assert!(state.is_idle());
        assert!(state.setup().is_none());
        assert!(state.active().is_none());

        state.start(challenge());
        assert!(state.is_active());
        assert_eq!(
            state.active().map(|challenge| challenge.target_words),
            Some(50)
        );
        state.active_mut().unwrap().grace_pauses_remaining = 2;
        assert_eq!(state.active().unwrap().grace_pauses_remaining, 2);

        state.finish();
        assert!(state.is_idle());
    }

    #[test]
    fn challenge_owner_controls_setup_dialog_lifecycle() {
        let mut state = WritingChallengeState::default();
        let setup = ChallengeSetupDialog {
            target_words: "500".into(),
            duration_minutes: "25".into(),
            mode: "pressure".into(),
            inactivity_seconds: "10".into(),
            grace_pauses: "1".into(),
            deletion_words: "1".into(),
            destinations: Vec::new(),
            destination: None,
            focus: 0,
        };
        state.open_setup(setup);
        assert_eq!(
            state.setup().map(|dialog| dialog.target_words.as_str()),
            Some("500")
        );
        state.setup_mut().unwrap().focus = 3;
        assert_eq!(state.setup().unwrap().focus, 3);
        assert_eq!(state.take_setup().unwrap().focus, 3);
        assert!(state.setup().is_none());

        state.open_setup(ChallengeSetupDialog {
            target_words: "300".into(),
            duration_minutes: "15".into(),
            mode: "pressure".into(),
            inactivity_seconds: "10".into(),
            grace_pauses: "1".into(),
            deletion_words: "1".into(),
            destinations: Vec::new(),
            destination: None,
            focus: 0,
        });
        state.close_setup();
        assert!(state.setup().is_none());
    }
}
