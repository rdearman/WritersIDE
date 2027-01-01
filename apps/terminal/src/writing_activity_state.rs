//! Ephemeral authoring-session counters and lifecycle state for the terminal.
//!
//! Persisted writing sessions remain owned by `WriterApp`; this type owns only
//! the terminal's currently active session handle and its session-local input
//! counters.

use story_core::SceneId;

#[derive(Clone, Debug)]
pub(super) struct ActiveWritingSession {
    pub(super) id: String,
    pub(super) scene_id: Option<SceneId>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct WritingActivityState {
    enabled: bool,
    typed_characters: u64,
    pasted_characters: u64,
    successful_saves: u64,
    active: Option<ActiveWritingSession>,
}

impl WritingActivityState {
    pub(super) fn from_active(active: Option<ActiveWritingSession>) -> Self {
        Self {
            enabled: active.is_some(),
            active,
            ..Self::default()
        }
    }

    pub(super) fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub(super) fn active(&self) -> Option<&ActiveWritingSession> {
        self.active.as_ref()
    }

    pub(super) fn start(&mut self, session: ActiveWritingSession) {
        self.active = Some(session);
        self.enabled = true;
    }

    pub(super) fn finish(&mut self) {
        self.active = None;
        self.enabled = false;
    }

    pub(super) fn record_typed(&mut self, count: usize) {
        if self.enabled {
            self.typed_characters = self.typed_characters.saturating_add(count as u64);
        }
    }

    pub(super) fn record_pasted(&mut self, count: usize) {
        if self.enabled {
            self.pasted_characters = self.pasted_characters.saturating_add(count as u64);
        }
    }

    pub(super) fn record_save(&mut self) {
        if self.enabled {
            self.successful_saves = self.successful_saves.saturating_add(1);
        }
    }

    pub(super) fn counters(&self) -> (u64, u64, u64) {
        (
            self.typed_characters,
            self.pasted_characters,
            self.successful_saves,
        )
    }

    pub(super) fn reset_counters(&mut self) {
        self.typed_characters = 0;
        self.pasted_characters = 0;
        self.successful_saves = 0;
    }

    pub(super) fn restore_counters(
        &mut self,
        enabled: bool,
        typed_characters: u64,
        pasted_characters: u64,
        successful_saves: u64,
    ) {
        self.enabled = enabled && self.active.is_some();
        self.typed_characters = typed_characters;
        self.pasted_characters = pasted_characters;
        self.successful_saves = successful_saves;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_are_scoped_to_enabled_writing_activity() {
        let mut activity = WritingActivityState::default();
        activity.record_typed(3);
        activity.record_pasted(2);
        activity.record_save();
        assert_eq!(activity.counters(), (0, 0, 0));

        activity.start(ActiveWritingSession {
            id: "session-1".into(),
            scene_id: None,
        });
        activity.record_typed(3);
        activity.record_pasted(2);
        activity.record_save();
        assert_eq!(activity.counters(), (3, 2, 1));

        activity.finish();
        activity.record_typed(1);
        assert_eq!(activity.counters(), (3, 2, 1));
        assert!(!activity.is_enabled());
    }

    #[test]
    fn restored_enablement_requires_an_active_session() {
        let mut activity = WritingActivityState::default();
        activity.restore_counters(true, 8, 5, 2);
        assert!(!activity.is_enabled());
        assert_eq!(activity.counters(), (8, 5, 2));

        activity.start(ActiveWritingSession {
            id: "session-2".into(),
            scene_id: None,
        });
        activity.restore_counters(true, 8, 5, 2);
        assert!(activity.is_enabled());
        assert_eq!(activity.counters(), (8, 5, 2));
    }
}
