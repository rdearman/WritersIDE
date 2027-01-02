//! Structural item identities retained by Outliner copy/cut/paste.

use story_core::{NodeId, SceneId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum OutlineClipboardItem {
    Structural(NodeId),
    Scene(SceneId),
}

#[derive(Clone, Debug, Default)]
pub(super) struct OutlineClipboardState {
    items: Option<Vec<OutlineClipboardItem>>,
}

impl OutlineClipboardState {
    pub(super) fn items(&self) -> Option<&[OutlineClipboardItem]> {
        self.items.as_deref()
    }

    pub(super) fn store(&mut self, items: Vec<OutlineClipboardItem>) {
        self.items = Some(items);
    }

    pub(super) fn clear(&mut self) {
        self.items = None;
    }
}

#[cfg(test)]
mod tests {
    use super::{OutlineClipboardItem, OutlineClipboardState};
    use story_core::{NodeId, SceneId};

    #[test]
    fn outline_clipboard_replaces_and_clears_stable_item_identities() {
        let scene = SceneId::new();
        let section = NodeId::new();
        let mut state = OutlineClipboardState::default();
        assert!(state.items().is_none());
        state.store(vec![OutlineClipboardItem::Scene(scene)]);
        assert_eq!(
            state.items(),
            Some([OutlineClipboardItem::Scene(scene)].as_slice())
        );
        state.store(vec![OutlineClipboardItem::Structural(section)]);
        assert_eq!(
            state.items(),
            Some([OutlineClipboardItem::Structural(section)].as_slice())
        );
        state.clear();
        assert!(state.items().is_none());
    }
}
