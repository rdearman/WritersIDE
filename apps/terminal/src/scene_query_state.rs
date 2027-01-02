//! State for building a saved Outliner scene query before persistence.

use story_core::{FieldId, SceneQueryFilter};

#[derive(Default)]
pub(super) struct SceneQueryBuilderState {
    name: Option<String>,
    custom_field: Option<FieldId>,
    filters: Vec<SceneQueryFilter>,
}

impl SceneQueryBuilderState {
    pub(super) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub(super) fn set_name(&mut self, name: impl Into<String>) {
        self.name = Some(name.into());
    }

    pub(super) fn clear_name(&mut self) {
        self.name = None;
    }

    pub(super) fn custom_field(&self) -> Option<FieldId> {
        self.custom_field
    }

    pub(super) fn set_custom_field(&mut self, field: FieldId) {
        self.custom_field = Some(field);
    }

    pub(super) fn clear_custom_field(&mut self) {
        self.custom_field = None;
    }

    pub(super) fn filters(&self) -> &[SceneQueryFilter] {
        &self.filters
    }

    pub(super) fn add_filter(&mut self, filter: SceneQueryFilter) {
        self.filters.push(filter);
    }

    pub(super) fn clear_filters(&mut self) {
        self.filters.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::SceneQueryBuilderState;
    use story_core::{FieldId, SceneQueryFilter};

    #[test]
    fn query_builder_owns_name_custom_field_and_filter_lifecycle() {
        let mut state = SceneQueryBuilderState::default();
        assert_eq!(state.name(), None);
        assert!(state.filters().is_empty());

        state.set_name("Night scenes");
        let field = FieldId::new();
        state.set_custom_field(field);
        state.add_filter(SceneQueryFilter::CustomMetadataEquals {
            field_id: field,
            value: story_core::FieldValue::Text("night".into()),
        });

        assert_eq!(state.name(), Some("Night scenes"));
        assert_eq!(state.custom_field(), Some(field));
        assert_eq!(state.filters().len(), 1);

        state.clear_custom_field();
        state.clear_filters();
        state.clear_name();
        assert_eq!(state.custom_field(), None);
        assert!(state.filters().is_empty());
        assert_eq!(state.name(), None);
    }
}
