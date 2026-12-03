use super::*;
use std::cell::RefCell;
use std::hash::{Hash, Hasher};

#[derive(Default)]
struct Cache {
    key: u64,
    rows: Option<Vec<OutlineRow>>,
    items: Option<Vec<String>>,
    hits: u64,
    misses: u64,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

fn key(state: &AppState) -> u64 {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    state.app.cache_revision().hash(&mut hash);
    state.collapsed_outline_nodes.hash(&mut hash);
    state.selected_scenes.hash(&mut hash);
    state.removed_content_units_list.hash(&mut hash);
    state.removed_structural_nodes_list.hash(&mut hash);
    for (id, title, status, words) in &state.scenes {
        id.hash(&mut hash);
        title.hash(&mut hash);
        status.as_str().hash(&mut hash);
        words.hash(&mut hash);
    }
    hash.finish()
}

pub(super) fn rows(state: &AppState, build: impl FnOnce() -> Vec<OutlineRow>) -> Vec<OutlineRow> {
    let key = key(state);
    if let Some(rows) = CACHE.with_borrow_mut(|cache| {
        if cache.key == key && cache.rows.is_some() {
            cache.hits += 1;
            cache.rows.clone()
        } else {
            None
        }
    }) {
        return rows;
    }
    let rows = build();
    CACHE.with_borrow_mut(|cache| {
        if cache.key != key {
            cache.items = None;
        }
        cache.key = key;
        cache.misses += 1;
        cache.rows = Some(rows.clone());
    });
    rows
}

pub(super) fn items(state: &AppState, build: impl FnOnce() -> Vec<String>) -> Vec<String> {
    let key = key(state);
    if let Some(items) = CACHE.with_borrow_mut(|cache| {
        if cache.key == key && cache.items.is_some() {
            cache.hits += 1;
            cache.items.clone()
        } else {
            None
        }
    }) {
        return items;
    }
    let items = build();
    CACHE.with_borrow_mut(|cache| {
        if cache.key != key {
            cache.rows = None;
        }
        cache.key = key;
        cache.misses += 1;
        cache.items = Some(items.clone());
    });
    items
}

pub(super) fn statistics() -> (usize, u64, u64) {
    CACHE.with_borrow(|cache| {
        (
            cache
                .items
                .as_ref()
                .map_or(0, |items| items.iter().map(String::capacity).sum()),
            cache.hits,
            cache.misses,
        )
    })
}

pub(super) fn clear() {
    CACHE.with_borrow_mut(|cache| *cache = Cache::default());
}
