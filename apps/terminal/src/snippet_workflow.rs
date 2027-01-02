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
            self.snippet_state.personal().get(name)
        } else {
            self.snippet_state
                .project()
                .get(name)
                .or_else(|| self.snippet_state.personal().get(name))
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
            (self.snippet_state.personal().get(name), "personal")
        } else if let Some(template) = self.snippet_state.project().get(name) {
            (Some(template), "project")
        } else {
            (self.snippet_state.personal().get(name), "personal")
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
        self.snippet_state.set_preview(SnippetPreview {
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

impl AppState {
    pub(super) fn handle_legacy_snippet_command(
        &mut self,
        cmd: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if let Some(rest) = cmd.strip_prefix("snippet ") {
            let (name, body) = rest.split_once(' ').ok_or("use snippet NAME TEXT")?;
            self.snippet_state
                .set_project(name.to_owned(), body.to_owned());
            self.persist_editor_tools()?;
            self.message = format!("Snippet {name} saved in this project");
        } else if let Some(rest) = cmd.strip_prefix("snippet-user-set ") {
            let (name, body) = rest
                .split_once(' ')
                .ok_or("use snippet-user-set NAME TEXT")?;
            let name = name.to_owned();
            let body = body.to_owned();
            let mut snippets = self.snippet_state.personal().clone();
            snippets.insert(name.clone(), body);
            save_user_snippets_file(self.snippet_state.personal_path(), &snippets)?;
            self.snippet_state.replace_personal(snippets);
            self.message = format!("Saved personal snippet {name}");
        } else if let Some(name) = cmd.strip_prefix("snippet-user-remove ") {
            let name = name.trim();
            let mut snippets = self.snippet_state.personal().clone();
            if snippets.remove(name).is_none() {
                return Err("unknown personal snippet".into());
            }
            save_user_snippets_file(self.snippet_state.personal_path(), &snippets)?;
            self.snippet_state.replace_personal(snippets);
            self.message = format!("Removed personal snippet {name}");
        } else if cmd == "snippet-list" {
            let mut rows = self
                .snippet_state
                .project()
                .keys()
                .map(|name| format!("{name} [project]"))
                .collect::<Vec<_>>();
            rows.extend(
                self.snippet_state
                    .personal()
                    .keys()
                    .filter(|name| !self.snippet_state.project().contains_key(*name))
                    .map(|name| format!("{name} [personal]")),
            );
            self.message = if rows.is_empty() {
                "No project or personal snippets".into()
            } else {
                rows.join(" | ")
            };
        } else if let Some(arguments) = cmd.strip_prefix("snippet-preview ") {
            self.preview_named_snippet(arguments, false)?;
        } else if let Some(arguments) = cmd.strip_prefix("snippet-insert ") {
            self.insert_named_snippet(arguments, false)?;
        } else if let Some(arguments) = cmd.strip_prefix("snippet-user-preview ") {
            self.preview_named_snippet(arguments, true)?;
        } else if let Some(arguments) = cmd.strip_prefix("snippet-user-insert ") {
            self.insert_named_snippet(arguments, true)?;
        } else {
            return Ok(false);
        }
        Ok(true)
    }
}
