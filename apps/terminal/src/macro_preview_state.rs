//! Owns the pending destructive editor-macro preview and its lifecycle.

#[derive(Clone, Debug)]
pub(super) struct MacroPreview {
    pub(super) name: String,
    pub(super) repetitions: usize,
    pub(super) buffer_id: String,
    pub(super) source: String,
    pub(super) proposed: String,
}

#[derive(Default)]
pub(super) struct MacroPreviewState {
    preview: Option<MacroPreview>,
}

impl MacroPreviewState {
    pub(super) fn is_open(&self) -> bool {
        self.preview.is_some()
    }

    pub(super) fn current(&self) -> Option<&MacroPreview> {
        self.preview.as_ref()
    }

    pub(super) fn set(&mut self, preview: MacroPreview) {
        self.preview = Some(preview);
    }

    pub(super) fn clear(&mut self) {
        self.preview = None;
    }
}

#[cfg(test)]
mod tests {
    use super::{MacroPreview, MacroPreviewState};

    #[test]
    fn preview_owner_replaces_and_clears_document_bound_preview() {
        let mut state = MacroPreviewState::default();
        assert!(!state.is_open());
        state.set(MacroPreview {
            name: "repeat".into(),
            repetitions: 2,
            buffer_id: "scene-a".into(),
            source: "a".into(),
            proposed: "aa".into(),
        });
        assert_eq!(
            state.current().map(|preview| preview.buffer_id.as_str()),
            Some("scene-a")
        );
        state.set(MacroPreview {
            name: "repeat".into(),
            repetitions: 3,
            buffer_id: "scene-b".into(),
            source: "b".into(),
            proposed: "bbb".into(),
        });
        assert_eq!(
            state.current().map(|preview| preview.proposed.as_str()),
            Some("bbb")
        );
        state.clear();
        assert!(!state.is_open());
    }
}
