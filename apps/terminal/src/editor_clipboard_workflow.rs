//! Kill-ring clipboard lifecycle for manuscript buffers.

use super::*;

impl AppState {
    pub(super) fn remember_kill(&mut self, text: String) -> Result<(), Box<dyn std::error::Error>> {
        if !self.kill_ring_state.remember(text) {
            return Ok(());
        }
        self.persist_editor_tools()
    }
    pub(super) fn insert_kill_ring_entry(
        &mut self,
        index: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let text = self
            .kill_ring_state
            .select(index)
            .ok_or("kill-ring index is out of range")?;
        self.clipboard_state.set_text(text.clone());
        self.push_undo();
        self.paste_text(&text);
        Ok(())
    }
    pub(super) fn yank_pop(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let last = self
            .kill_ring_state
            .last_yank()
            .cloned()
            .ok_or("yank-pop requires a recent manuscript paste")?;
        let buffer_id = self
            .focused_registered_buffer_identity()
            .ok_or("yank-pop requires an open document buffer")?
            .to_owned();
        if last.buffer_id() != buffer_id {
            return Err("yank-pop cannot cross a document-buffer change".into());
        }
        let (next_index, replacement) = self
            .kill_ring_state
            .next_entry()
            .ok_or("yank-pop needs at least two retained entries")?;
        let mut text = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("yank-pop requires a loaded document buffer")?
            .lines()
            .join("\n");
        let last_range = last.range();
        if text.get(last_range.clone()) != Some(last.text()) {
            return Err("the last yanked passage changed; yank-pop was cancelled".into());
        }
        let before = text.clone();
        self.push_undo();
        text.replace_range(last_range.clone(), &replacement);
        let mut lines = text.split('\n').map(str::to_owned).collect::<Vec<_>>();
        if lines.is_empty() {
            lines.push(String::new());
        }
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .expect("yank-pop document buffer must remain loaded");
        buffer.replace_lines(lines);
        buffer.dirty = true;
        self.cursor = editor_position_from_byte(&text, last_range.start + replacement.len())
            .ok_or("replacement cursor is not a valid UTF-8 position")?;
        self.update_narrowed_passage_with_text(&before, &text);
        self.kill_ring_state.set_selected(next_index);
        self.kill_ring_state.set_last_yank(LastYank::new(
            buffer_id,
            last_range.start..last_range.start + replacement.len(),
            replacement,
        ));
        Ok(())
    }
}
