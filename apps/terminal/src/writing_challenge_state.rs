//! Ephemeral challenge-session state and its start/finish lifecycle.

use super::{EditorDisplay, Workspace, pane_registry};
use std::time::Instant;
use story_core::SceneId;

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
}

#[cfg(test)]
mod tests {
    use super::{ActiveWritingChallenge, WritingChallengeState};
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
}
