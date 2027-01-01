//! Snippet expansion and manuscript insertion lifecycle.

use super::*;

impl AppState {
    pub(super) fn insert_named_snippet(
        &mut self,
        arguments: &str,
        personal_only: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut parts = arguments.split_whitespace();
        let name = parts
            .next()
            .ok_or("use snippet-insert NAME [key=value ...]")?;
        let values = parts
            .map(|item| {
                let (key, value) = item
                    .split_once('=')
                    .ok_or("snippet values must use key=value")?;
                Ok((key.to_owned(), value.to_owned()))
            })
            .collect::<Result<BTreeMap<_, _>, Box<dyn std::error::Error>>>()?;
        let source = if personal_only {
            self.user_snippets.get(name)
        } else {
            self.snippets
                .get(name)
                .or_else(|| self.user_snippets.get(name))
        }
        .ok_or("unknown snippet in the requested scope")?
        .clone();
        let expansion = story_core::expand_snippet(&source, &values)?;
        let buffer_id = self
            .focused_registered_buffer_identity()
            .ok_or("open a registered manuscript buffer before inserting a snippet")?
            .to_owned();
        self.insert_text_at_cursor(&expansion.text)?;
        let buffer = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("focused manuscript buffer is unavailable")?;
        let text = buffer.lines().join("\n");
        if let Some((row, column)) = editor_position_from_byte(
            &text,
            editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1)
                .saturating_sub(expansion.text.len())
                .saturating_add(expansion.cursor_byte),
        ) {
            self.cursor = (row, column);
        }
        self.message = format!(
            "Inserted {} snippet {name}",
            if personal_only {
                "personal"
            } else {
                "effective"
            }
        );
        Ok(())
    }
    pub(super) fn preview_named_snippet(
        &mut self,
        arguments: &str,
        personal_only: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut parts = arguments.split_whitespace();
        let name = parts
            .next()
            .ok_or("use snippet-preview NAME [key=value ...]")?;
        let values = parts
            .map(|item| {
                let (key, value) = item
                    .split_once('=')
                    .ok_or("snippet values must use key=value")?;
                Ok((key.to_owned(), value.to_owned()))
            })
            .collect::<Result<BTreeMap<_, _>, Box<dyn std::error::Error>>>()?;
        let (template, scope) = if personal_only {
            (self.user_snippets.get(name), "personal")
        } else if let Some(template) = self.snippets.get(name) {
            (Some(template), "project")
        } else {
            (self.user_snippets.get(name), "personal")
        };
        let expansion = story_core::expand_snippet(
            template.ok_or("unknown snippet in the requested scope")?,
            &values,
        )?;
        let buffer_id = self
            .focused_registered_buffer_identity()
            .ok_or("open a registered manuscript buffer before previewing a snippet")?
            .to_owned();
        let buffer = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("focused manuscript buffer is unavailable")?;
        let source = buffer.lines().join("\n");
        self.snippet_preview = Some(SnippetPreview {
            buffer_id,
            name: name.to_owned(),
            scope: scope.to_owned(),
            source,
            proposed: expansion.text,
            cursor_byte: editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1),
            expansion_cursor_byte: expansion.cursor_byte,
        });
        self.message = format!("Previewing {scope} snippet {name} · Enter inserts, Esc cancels");
        Ok(())
    }
}
