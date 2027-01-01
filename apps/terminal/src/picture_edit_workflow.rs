//! Semantic manuscript image editing operations.

use super::*;

#[derive(Clone, Debug)]
pub(super) struct PictureReplacementTarget {
    pub(super) buffer_id: String,
    pub(super) range: std::ops::Range<usize>,
    pub(super) original: String,
    pub(super) alt_text: String,
    pub(super) title: Option<String>,
}

impl AppState {
    fn picture_alt_edit_target(&self) -> Option<(String, std::ops::Range<usize>)> {
        let buffer = self.focused_registered_buffer()?;
        let source = buffer.lines().join("\n");
        let source_offset = if self.renders_manuscript_markdown() {
            let projection =
                story_document::SemanticDocument::parse(source.clone()).editable_projection();
            self.rendered_source_offset_for_cursor(&projection, self.cursor)?
        } else {
            editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1)
        };
        let document = story_document::SemanticDocument::parse(source.clone());
        let range = document.nodes.iter().find_map(|node| {
            (matches!(node.kind, story_document::SemanticKind::Image { .. })
                && node.source.start <= source_offset
                && source_offset <= node.source.end)
                .then(|| markdown_image_alt_range(&source, node))
                .flatten()
        })?;
        Some((source, range))
    }

    pub(super) fn start_picture_alt_text_edit(&mut self) {
        if self.workspace != Workspace::Editor
            || self.focused_registered_buffer_identity().is_none()
        {
            self.message =
                "Focus a manuscript editor before editing picture alternative text".into();
            return;
        }
        let Some((source, range)) = self.picture_alt_edit_target() else {
            self.message = "Place the manuscript cursor on an inserted picture first".into();
            return;
        };
        self.mode = Some('i');
        self.prompt = source[range]
            .replace("\\[", "[")
            .replace("\\]", "]")
            .replace("\\\\", "\\");
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        self.message =
            "Picture alternative text · edit description · Enter applies · Esc cancels".into();
    }

    pub(super) fn set_picture_alt_text(&mut self, text: &str) {
        let Some((source, range)) = self.picture_alt_edit_target() else {
            self.message =
                "The picture is no longer at the cursor · alternative text unchanged".into();
            return;
        };
        let replacement = escape_markdown_image_alt_text(text);
        if source.get(range.clone()) == Some(replacement.as_str()) {
            self.message = "Picture alternative text is unchanged".into();
            return;
        }
        self.replace_editor_range(
            range.start,
            range.end,
            &replacement,
            "Picture alternative text updated",
        );
    }

    pub(super) fn picture_replacement_target(&self) -> Option<PictureReplacementTarget> {
        let buffer_id = self.focused_registered_buffer_identity()?.to_owned();
        let buffer = self.editor.get_buffer(&buffer_id)?;
        let source = buffer.lines().join("\n");
        let source_offset = if self.renders_manuscript_markdown() {
            let projection =
                story_document::SemanticDocument::parse(source.clone()).editable_projection();
            self.rendered_source_offset_for_cursor(&projection, self.cursor)?
        } else {
            editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1)
        };
        let document = story_document::SemanticDocument::parse(source.clone());
        let image = document.nodes.iter().find(|node| {
            matches!(node.kind, story_document::SemanticKind::Image { .. })
                && node.source.start <= source_offset
                && source_offset <= node.source.end
        })?;
        let alt_range = markdown_image_alt_range(&source, image)?;
        let title = match &image.kind {
            story_document::SemanticKind::Image { title, .. } if !title.is_empty() => {
                Some(title.clone())
            }
            _ => None,
        };
        Some(PictureReplacementTarget {
            buffer_id,
            range: image.source.start..image.source.end,
            original: source[image.source.start..image.source.end].to_owned(),
            alt_text: source[alt_range]
                .replace("\\[", "[")
                .replace("\\]", "]")
                .replace("\\\\", "\\"),
            title,
        })
    }
}
