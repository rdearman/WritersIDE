//! Kill-ring clipboard lifecycle for manuscript buffers.

use super::*;

impl AppState {
    pub(super) fn remember_kill(&mut self, text: String) -> Result<(), Box<dyn std::error::Error>> {
        self.last_yank = None;
        if text.is_empty() {
            return Ok(());
        }
        if self.kill_ring.first() != Some(&text) {
            self.kill_ring.insert(0, text);
            self.kill_ring.truncate(32);
        }
        self.kill_ring_index = 0;
        self.persist_editor_tools()
    }
    pub(super) fn insert_kill_ring_entry(
        &mut self,
        index: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let text = self
            .kill_ring
            .get(index)
            .ok_or("kill-ring index is out of range")?
            .clone();
        self.kill_ring_index = index;
        self.clipboard = text.clone();
        self.push_undo();
        self.paste_text(&text);
        Ok(())
    }
    pub(super) fn yank_pop(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let last = self
            .last_yank
            .clone()
            .ok_or("yank-pop requires a recent manuscript paste")?;
        let buffer_id = self
            .focused_registered_buffer_identity()
            .ok_or("yank-pop requires an open document buffer")?
            .to_owned();
        if last.buffer_id != buffer_id {
            return Err("yank-pop cannot cross a document-buffer change".into());
        }
        if self.kill_ring.len() < 2 {
            return Err("yank-pop needs at least two retained entries".into());
        }
        let next_index = (self.kill_ring_index + 1) % self.kill_ring.len();
        let replacement = self.kill_ring[next_index].clone();
        let mut text = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("yank-pop requires a loaded document buffer")?
            .lines()
            .join("\n");
        if text.get(last.range.clone()) != Some(last.text.as_str()) {
            return Err("the last yanked passage changed; yank-pop was cancelled".into());
        }
        let before = text.clone();
        self.push_undo();
        text.replace_range(last.range.clone(), &replacement);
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
        self.cursor = editor_position_from_byte(&text, last.range.start + replacement.len())
            .ok_or("replacement cursor is not a valid UTF-8 position")?;
        self.update_narrowed_passage_with_text(&before, &text);
        self.kill_ring_index = next_index;
        self.last_yank = Some(LastYank {
            buffer_id,
            range: last.range.start..last.range.start + replacement.len(),
            text: replacement,
        });
        Ok(())
    }
}
