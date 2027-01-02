use story_core::{CharacterId, ManuscriptStatusDefinition, SceneId};

#[derive(Clone, Debug, Default)]
pub(super) struct SelectionPickerState {
    character_choice: Option<CharacterChoicePicker>,
    scene_status: Option<SceneStatusPicker>,
}

impl SelectionPickerState {
    pub(super) fn character_choice(&self) -> Option<&CharacterChoicePicker> {
        self.character_choice.as_ref()
    }

    pub(super) fn character_choice_mut(&mut self) -> Option<&mut CharacterChoicePicker> {
        self.character_choice.as_mut()
    }

    pub(super) fn set_character_choice(&mut self, picker: CharacterChoicePicker) {
        self.character_choice = Some(picker);
    }

    pub(super) fn take_character_choice(&mut self) -> Option<CharacterChoicePicker> {
        self.character_choice.take()
    }

    pub(super) fn clear_character_choice(&mut self) {
        self.character_choice = None;
    }

    pub(super) fn scene_status(&self) -> Option<&SceneStatusPicker> {
        self.scene_status.as_ref()
    }

    pub(super) fn scene_status_mut(&mut self) -> Option<&mut SceneStatusPicker> {
        self.scene_status.as_mut()
    }

    pub(super) fn set_scene_status(&mut self, picker: SceneStatusPicker) {
        self.scene_status = Some(picker);
    }

    pub(super) fn clear_scene_status(&mut self) {
        self.scene_status = None;
    }

    pub(super) fn is_scene_status_open(&self) -> bool {
        self.scene_status.is_some()
    }
}

#[derive(Clone, Debug)]
pub(super) struct CharacterChoicePicker {
    pub(super) character: CharacterId,
    pub(super) choices: Vec<(String, Option<String>)>,
    pub(super) selected: usize,
    pub(super) field: CharacterChoiceField,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CharacterChoiceField {
    Role,
    PrimaryPlotline,
    Gender,
}

#[derive(Clone, Debug)]
pub(super) struct SceneStatusPicker {
    pub(super) scenes: Vec<SceneId>,
    pub(super) title: String,
    pub(super) choices: Vec<ManuscriptStatusDefinition>,
    pub(super) selected: usize,
    pub(super) purpose: SceneStatusPickerPurpose,
}

#[derive(Clone, Debug)]
pub(super) enum SceneStatusPickerPurpose {
    EditScenes,
    SaveQuery,
}
