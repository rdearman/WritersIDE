//! Selection identity for an in-progress outline destination workflow.

use story_core::{NodeId, SceneId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OutlineMoveTarget {
    Scene(SceneId),
    Structural(NodeId),
}

#[derive(Default)]
pub(super) struct OutlineMovementState {
    target: Option<OutlineMoveTarget>,
}

impl OutlineMovementState {
    pub(super) fn begin_scene(&mut self, scene: SceneId) {
        self.target = Some(OutlineMoveTarget::Scene(scene));
    }

    pub(super) fn begin_structural(&mut self, node: NodeId) {
        self.target = Some(OutlineMoveTarget::Structural(node));
    }

    pub(super) fn scene_target(&self) -> Option<SceneId> {
        match self.target {
            Some(OutlineMoveTarget::Scene(scene)) => Some(scene),
            Some(OutlineMoveTarget::Structural(_)) | None => None,
        }
    }

    pub(super) fn structural_target(&self) -> Option<NodeId> {
        match self.target {
            Some(OutlineMoveTarget::Structural(node)) => Some(node),
            Some(OutlineMoveTarget::Scene(_)) | None => None,
        }
    }

    pub(super) fn take_scene_target(&mut self) -> Option<SceneId> {
        match self.target.take() {
            Some(OutlineMoveTarget::Scene(scene)) => Some(scene),
            Some(OutlineMoveTarget::Structural(_)) | None => None,
        }
    }

    pub(super) fn clear(&mut self) {
        self.target = None;
    }
}

#[cfg(test)]
mod tests {
    use super::OutlineMovementState;
    use story_core::{NodeId, SceneId};

    #[test]
    fn one_typed_move_target_is_active_and_can_be_taken_or_cleared() {
        let scene = SceneId::new();
        let node = NodeId::new();
        let mut state = OutlineMovementState::default();

        state.begin_scene(scene);
        assert_eq!(state.scene_target(), Some(scene));
        assert_eq!(state.structural_target(), None);
        assert_eq!(state.take_scene_target(), Some(scene));
        assert_eq!(state.scene_target(), None);

        state.begin_structural(node);
        assert_eq!(state.structural_target(), Some(node));
        assert_eq!(state.scene_target(), None);
        state.clear();
        assert_eq!(state.structural_target(), None);
    }
}
