use super::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::hash::{Hash, Hasher};

#[derive(Default)]
struct Entry {
    key: u64,
    rows: Option<Vec<OutlineRow>>,
    items: Option<Vec<String>>,
}

#[derive(Default)]
struct Cache {
    entries: VecDeque<Entry>,
    hits: u64,
    misses: u64,
}

impl Cache {
    fn entry(&mut self, key: u64) -> &mut Entry {
        let entry = match self.entries.iter().position(|entry| entry.key == key) {
            Some(index) => self
                .entries
                .remove(index)
                .expect("cached Outline entry exists"),
            None => Entry {
                key,
                ..Entry::default()
            },
        };
        if self.entries.len() == 4 {
            self.entries.pop_front();
        }
        self.entries.push_back(entry);
        self.entries
            .back_mut()
            .expect("Outline entry was just inserted")
    }
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

fn key(state: &AppState, pane: &PaneState) -> u64 {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    state.app.cache_revision().hash(&mut hash);
    for (id, revision) in state.editor.manuscript_revisions() {
        id.hash(&mut hash);
        revision.hash(&mut hash);
    }
    pane.collapsed_outline_nodes.hash(&mut hash);
    pane.collapsed_outline_scenes.hash(&mut hash);
    pane.outline_book_collapsed.hash(&mut hash);
    pane.selected_scenes.hash(&mut hash);
    pane.selected_structural_nodes.hash(&mut hash);
    pane.removed_content_units_list.hash(&mut hash);
    pane.removed_structural_nodes_list.hash(&mut hash);
    pane.outline_root.hash(&mut hash);
    pane.outliner_columns.hash(&mut hash);
    pane.outliner_column_widths.hash(&mut hash);
    pane.scene_presentation_sort.hash(&mut hash);
    pane.outline_filter_query.hash(&mut hash);
    for (id, title, status, words) in state.scene_projection.scenes() {
        id.hash(&mut hash);
        title.hash(&mut hash);
        status.as_str().hash(&mut hash);
        words.hash(&mut hash);
    }
    hash.finish()
}

pub(super) fn rows(
    state: &AppState,
    pane: &PaneState,
    build: impl FnOnce() -> Vec<OutlineRow>,
) -> Vec<OutlineRow> {
    let key = key(state, pane);
    if let Some(rows) = CACHE.with_borrow_mut(|cache| {
        let rows = cache.entry(key).rows.clone();
        if rows.is_some() {
            cache.hits += 1;
        }
        rows
    }) {
        return rows;
    }
    let rows = build();
    CACHE.with_borrow_mut(|cache| {
        cache.misses += 1;
        cache.entry(key).rows = Some(rows.clone());
    });
    rows
}

pub(super) fn items(
    state: &AppState,
    pane: &PaneState,
    build: impl FnOnce() -> Vec<String>,
) -> Vec<String> {
    let key = key(state, pane);
    if let Some(items) = CACHE.with_borrow_mut(|cache| {
        let items = cache.entry(key).items.clone();
        if items.is_some() {
            cache.hits += 1;
        }
        items
    }) {
        return items;
    }
    let items = build();
    CACHE.with_borrow_mut(|cache| {
        cache.misses += 1;
        cache.entry(key).items = Some(items.clone());
    });
    items
}

pub(super) fn statistics() -> (usize, u64, u64) {
    CACHE.with_borrow(|cache| {
        (
            cache
                .entries
                .iter()
                .filter_map(|entry| entry.items.as_ref())
                .flat_map(|items| items.iter())
                .map(String::capacity)
                .sum(),
            cache.hits,
            cache.misses,
        )
    })
}

pub(super) fn clear() {
    CACHE.with_borrow_mut(|cache| *cache = Cache::default());
}
