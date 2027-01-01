//! Buffer-aware manuscript editing operations.
//!
//! The child modules operate on the single terminal `AppState`; they do not
//! introduce another state container or a parallel editor implementation.

mod clipboard;
mod continuous;
mod formatting;
mod history;
mod navigation;
mod notes;
mod objects;
mod semantic_index;
mod table;
mod text;
mod wordstar;

pub(crate) use continuous::{
    continuous_selected_text, continuous_selection_source_ranges, joined_line_range,
};
#[cfg(test)]
pub(crate) use formatting::inline_format_state_for_range;
pub(crate) use formatting::{
    inline_format_label, inline_format_ranges_needing_state, inline_format_state_at_range_start,
    uniform_inline_format_state_for_range,
};
#[cfg(test)]
pub(super) use history::map_text_offset_between_revisions;
pub(crate) use objects::{
    escape_markdown_image_alt_text, markdown_image_alt_range, parse_table_dimensions,
};
pub(crate) use table::TableEdit;
pub(crate) use wordstar::handle_wordstar_editor_key;
