//! Pane identity, pane-local view state, and document buffer registry.
//!
//! Workspace selection is owned by each registered pane. The terminal's
//! production command handlers resolve buffer identity explicitly. A
//! test-only active-buffer facade remains for compatibility regressions.
//! Some older primary/additional consumers remain and are tracked in
//! DEVELOPMENT_STATUS.

use super::*;

#[derive(Debug)]
pub(super) struct UnknownPaneIdentity(pub(super) u64);

impl std::fmt::Display for UnknownPaneIdentity {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "pane identity {} is not registered", self.0)
    }
}

impl std::error::Error for UnknownPaneIdentity {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PaneIdentityError {
    UnknownCurrent(u64),
    ReplacementAlreadyRegistered(u64),
}

impl std::fmt::Display for PaneIdentityError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownCurrent(identity) => {
                write!(formatter, "pane identity {identity} is not registered")
            }
            Self::ReplacementAlreadyRegistered(identity) => {
                write!(
                    formatter,
                    "replacement pane identity {identity} is already registered"
                )
            }
        }
    }
}

impl std::error::Error for PaneIdentityError {}

/// In-memory manuscript texts indexed by stable document identity. Panes refer
/// to these identities through `source_key`; focusing another view selects a
/// buffer without moving its text out of or into a pane.
#[derive(Clone, Debug)]
pub(super) struct DocumentBuffers {
    #[cfg(test)]
    active_id: String,
    documents: BTreeMap<String, DocumentBuffer>,
    render_cache_order: VecDeque<String>,
    source_cache_hits: u64,
    source_cache_misses: u64,
}

#[derive(Clone, Debug)]
pub(super) struct DocumentBuffer {
    lines: Vec<String>,
    pub(super) revision: u64,
    loaded: bool,
    pub(super) saved_hash: String,
    pub(super) dirty: bool,
    pub(super) named_path: Option<PathBuf>,
    pub(super) undo_stack: Vec<EditorSnapshot>,
    pub(super) redo_stack: Vec<EditorSnapshot>,
    render_cache: Option<BufferRenderCache>,
    markdown_hint: Option<bool>,
    word_count_cache: std::cell::RefCell<Option<BufferWordCounts>>,
    pub(super) mention_source_cache: Option<MentionSourceCache>,
}

#[derive(Clone, Debug)]
pub(super) struct MentionSourceCache {
    pub(super) hash: String,
    pub(super) text: Arc<str>,
    pub(super) crlf_starts: Arc<[usize]>,
}

#[derive(Clone, Debug)]
struct BufferWordCounts {
    policy: story_core::WordCountPolicy,
    lines: Vec<(String, u32)>,
    total: u64,
    valid: bool,
    #[cfg(test)]
    counted_lines: usize,
}

#[derive(Clone, Debug)]
struct BufferRenderCache {
    source: Arc<str>,
    projection: Option<Arc<story_document::RenderedProjection>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct RecoveryBuffer {
    id: String,
    lines: Vec<String>,
    dirty: bool,
    saved_hash: String,
    named_path: Option<PathBuf>,
}

impl RecoveryBuffer {
    pub(super) fn has_lines(&self) -> bool {
        !self.lines.is_empty()
    }

    pub(super) fn id(&self) -> &str {
        &self.id
    }

    pub(super) fn lines(&self) -> &[String] {
        &self.lines
    }

    pub(super) fn has_supported_identity(&self) -> bool {
        self.id
            .strip_prefix("scratch-buffer:")
            .or_else(|| self.id.strip_prefix("assembly-draft:"))
            .is_some_and(|suffix| !suffix.is_empty())
    }
}

impl Default for DocumentBuffers {
    fn default() -> Self {
        let initial = DocumentBuffer {
            loaded: true,
            ..DocumentBuffer::default()
        };
        Self {
            #[cfg(test)]
            active_id: "manuscript-editor".into(),
            documents: BTreeMap::from([("manuscript-editor".into(), initial)]),
            render_cache_order: VecDeque::new(),
            source_cache_hits: 0,
            source_cache_misses: 0,
        }
    }
}

#[cfg(test)]
impl From<Vec<String>> for DocumentBuffers {
    fn from(lines: Vec<String>) -> Self {
        let mut buffers = Self::default();
        buffers.replace_active(lines);
        buffers
    }
}

impl Default for DocumentBuffer {
    fn default() -> Self {
        Self {
            lines: vec![String::new()],
            revision: 0,
            loaded: false,
            saved_hash: String::new(),
            dirty: false,
            named_path: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            render_cache: None,
            markdown_hint: None,
            word_count_cache: std::cell::RefCell::new(None),
            mention_source_cache: None,
        }
    }
}

impl DocumentBuffer {
    fn invalidate_text_caches(&mut self) {
        self.revision = self.revision.saturating_add(1);
        self.render_cache = None;
        self.markdown_hint = None;
        self.mention_source_cache = None;
        if let Some(cache) = self.word_count_cache.get_mut().as_mut() {
            cache.valid = false;
        }
    }

    pub(super) fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Apply an edit that cannot introduce Markdown syntax triggers unless
    /// `may_add_markdown` is true. This lets ordinary one-character edits keep
    /// a known plain-text hint instead of rescanning every row at the next
    /// continuous-view redraw. Bulk or unknown edits should use `lines_mut` or
    /// `replace_lines`, which conservatively invalidate the hint.
    pub(super) fn edit_lines<R>(
        &mut self,
        may_add_markdown: bool,
        edit: impl FnOnce(&mut Vec<String>) -> R,
    ) -> R {
        let previous_hint = self.markdown_hint;
        let result = edit(&mut self.lines);
        self.invalidate_text_caches();
        self.markdown_hint = match (previous_hint, may_add_markdown) {
            (Some(true), _) | (Some(false), true) => Some(true),
            (Some(false), false) => Some(false),
            _ => None,
        };
        result
    }

    fn may_contain_rendered_markdown(&mut self) -> bool {
        if let Some(hint) = self.markdown_hint {
            return hint;
        }
        let hint = self
            .lines
            .iter()
            .any(|line| line.bytes().any(rendered_markdown_trigger));
        self.markdown_hint = Some(hint);
        hint
    }

    pub(super) fn lines_mut(&mut self) -> &mut Vec<String> {
        self.invalidate_text_caches();
        &mut self.lines
    }

    pub(super) fn replace_lines(&mut self, lines: Vec<String>) {
        self.invalidate_text_caches();
        self.lines = lines;
        self.loaded = true;
    }

    pub(super) fn word_count(&self, policy: story_core::WordCountPolicy) -> u32 {
        let mut saved = self.word_count_cache.borrow_mut();
        let cache = saved.get_or_insert_with(|| BufferWordCounts {
            policy,
            lines: Vec::new(),
            total: 0,
            valid: false,
            #[cfg(test)]
            counted_lines: 0,
        });
        if cache.valid && cache.policy == policy {
            return cache.total.min(u64::from(u32::MAX)) as u32;
        }
        let mut prefix = 0;
        let mut suffix = 0;
        if cache.policy == policy {
            while prefix < self.lines.len()
                && prefix < cache.lines.len()
                && self.lines[prefix] == cache.lines[prefix].0
            {
                prefix += 1;
            }
            while suffix < self.lines.len() - prefix
                && suffix < cache.lines.len() - prefix
                && self.lines[self.lines.len() - suffix - 1]
                    == cache.lines[cache.lines.len() - suffix - 1].0
            {
                suffix += 1;
            }
        }
        let end = cache.lines.len() - suffix;
        let removed = cache.lines[prefix..end]
            .iter()
            .map(|(_, words)| u64::from(*words))
            .sum::<u64>();
        let replacement = self.lines[prefix..self.lines.len() - suffix]
            .iter()
            .map(|line| {
                (
                    line.clone(),
                    story_core::count_words_with_policy(line, policy),
                )
            })
            .collect::<Vec<_>>();
        let added = replacement
            .iter()
            .map(|(_, words)| u64::from(*words))
            .sum::<u64>();
        #[cfg(test)]
        {
            cache.counted_lines += replacement.len();
        }
        cache.lines.splice(prefix..end, replacement);
        cache.total = cache.total.saturating_sub(removed).saturating_add(added);
        cache.policy = policy;
        cache.valid = true;
        cache.total.min(u64::from(u32::MAX)) as u32
    }

    pub(super) fn render_data(
        &mut self,
        render_markdown: bool,
    ) -> (Arc<str>, Option<Arc<story_document::RenderedProjection>>) {
        if self.render_cache.is_none() {
            self.render_cache = Some(BufferRenderCache {
                source: Arc::from(self.lines.join("\n")),
                projection: None,
            });
        }
        let cache = self
            .render_cache
            .as_mut()
            .expect("render cache was initialized");
        if render_markdown && cache.projection.is_none() {
            cache.projection = Some(Arc::new(
                story_document::SemanticDocument::parse(cache.source.to_string())
                    .editable_projection(),
            ));
        }
        let projection = render_markdown
            .then_some(cache.projection.as_ref())
            .flatten()
            .filter(|projection| projection.mode == story_document::ProjectionMode::Rendered)
            .cloned();
        (Arc::clone(&cache.source), projection)
    }
}

pub(super) fn rendered_markdown_trigger(byte: u8) -> bool {
    matches!(
        byte,
        b'*' | b'_'
            | b'~'
            | b'`'
            | b'['
            | b']'
            | b'('
            | b')'
            | b'!'
            | b'<'
            | b'>'
            | b'#'
            | b'|'
            | b'\\'
            | b'-'
            | b'+'
    )
}

impl std::ops::Deref for DocumentBuffer {
    type Target = Vec<String>;

    fn deref(&self) -> &Self::Target {
        &self.lines
    }
}

impl std::ops::DerefMut for DocumentBuffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.invalidate_text_caches();
        &mut self.lines
    }
}

impl DocumentBuffers {
    pub(super) fn transient_recovery(&self) -> Vec<RecoveryBuffer> {
        let mut recovery = self
            .documents
            .iter()
            .filter(|(id, _)| {
                id.starts_with("scratch-buffer:") || id.starts_with("assembly-draft:")
            })
            .map(|(id, buffer)| RecoveryBuffer {
                id: id.clone(),
                lines: buffer.lines.clone(),
                dirty: buffer.dirty,
                saved_hash: buffer.saved_hash.clone(),
                named_path: buffer.named_path.clone(),
            })
            .collect::<Vec<_>>();
        for (id, buffer) in &self.documents {
            if buffer.dirty && (id.starts_with("scene:") || id.starts_with("content-unit:")) {
                recovery.push(RecoveryBuffer {
                    id: format!(
                        "scratch-buffer:recovered-manuscript:{id}:{}",
                        uuid::Uuid::new_v4()
                    ),
                    lines: buffer.lines.clone(),
                    dirty: true,
                    saved_hash: String::new(),
                    named_path: None,
                });
            }
        }
        recovery
    }

    pub(super) fn restore_transient_recovery(&mut self, buffers: Vec<RecoveryBuffer>) {
        for saved in buffers {
            if !saved.id.starts_with("scratch-buffer:") && !saved.id.starts_with("assembly-draft:")
            {
                continue;
            }
            let buffer = self.documents.entry(saved.id).or_default();
            buffer.replace_lines(saved.lines);
            buffer.dirty = saved.dirty;
            buffer.saved_hash = saved.saved_hash;
            buffer.named_path = saved.named_path;
        }
    }

    pub(super) fn resource_statistics(&self) -> (usize, usize, usize) {
        let bytes = self
            .documents
            .values()
            .map(|buffer| buffer.lines.iter().map(String::capacity).sum::<usize>())
            .sum();
        let cached = self
            .documents
            .values()
            .filter_map(|buffer| buffer.render_cache.as_ref())
            .map(|cache| cache.source.len())
            .sum::<usize>()
            + self
                .documents
                .values()
                .map(|buffer| {
                    buffer
                        .word_count_cache
                        .borrow()
                        .as_ref()
                        .map_or(0, |cache| {
                            cache
                                .lines
                                .iter()
                                .map(|(line, _)| line.capacity())
                                .sum::<usize>()
                        })
                })
                .sum::<usize>()
            + self
                .documents
                .values()
                .filter_map(|buffer| buffer.mention_source_cache.as_ref())
                .map(|cache| {
                    cache.text.len()
                        + std::mem::size_of_val(cache.crlf_starts.as_ref())
                        + cache.hash.capacity()
                })
                .sum::<usize>();
        (self.documents.len(), bytes, cached)
    }

    pub(super) fn cache_statistics(&self) -> (usize, u64, u64) {
        (
            self.documents
                .values()
                .filter(|buffer| buffer.render_cache.is_some())
                .count(),
            self.source_cache_hits,
            self.source_cache_misses,
        )
    }

    #[cfg(test)]
    pub(super) fn active_id(&self) -> &str {
        &self.active_id
    }

    pub(super) fn ensure_buffer(&mut self, id: impl Into<String>) {
        let id = id.into();
        let buffer = self.documents.entry(id.clone()).or_default();
        if id.starts_with("scratch-buffer:") {
            buffer.loaded = true;
        }
    }

    pub(super) fn create_scratch_buffer(&mut self) -> String {
        // Scratch is one shared author document. Panes may reference it
        // independently, but opening Scratch or replacing a closed document
        // must never manufacture another buffer or erase its current text.
        // Older sessions can still contain UUID-keyed scratch recovery
        // buffers; leave those untouched so their unsaved text remains
        // available while new scratch requests converge on this identity.
        if let Some(id) = self.documents.iter().find_map(|(id, buffer)| {
            (id.starts_with("scratch-buffer:singleton") && buffer.named_path.is_none())
                .then(|| id.clone())
        }) {
            return id;
        }
        let mut suffix = 1usize;
        let id = loop {
            let id = if suffix == 1 {
                "scratch-buffer:singleton".to_owned()
            } else {
                format!("scratch-buffer:singleton:{suffix}")
            };
            if !self.documents.contains_key(&id) {
                break id;
            }
            suffix += 1;
        };
        self.seed_loaded_buffer(id.clone(), vec![String::new()]);
        id
    }

    pub(super) fn clear_scratch_buffer(&mut self, id: &str) -> bool {
        let Some(buffer) = self.documents.get_mut(id) else {
            return false;
        };
        if !id.starts_with("scratch-buffer:") || buffer.named_path.is_some() {
            return false;
        }
        buffer.replace_lines(vec![String::new()]);
        buffer.saved_hash.clear();
        buffer.dirty = false;
        buffer.named_path = None;
        buffer.undo_stack.clear();
        buffer.redo_stack.clear();
        true
    }

    #[cfg(test)]
    pub(super) fn activate(&mut self, id: impl Into<String>) {
        let id = id.into();
        self.active_id = id.clone();
        self.ensure_buffer(id);
    }

    pub(super) fn seed_loaded_buffer(&mut self, id: impl Into<String>, lines: Vec<String>) {
        let id = id.into();
        let buffer = self.documents.entry(id).or_default();
        buffer.replace_lines(lines);
        buffer.saved_hash.clear();
        buffer.dirty = false;
        buffer.undo_stack.clear();
        buffer.redo_stack.clear();
    }

    pub(super) fn restore_legacy_scratch_buffer(&mut self, id: &str, text: &str) {
        self.seed_loaded_buffer(id, text.split('\n').map(str::to_owned).collect());
        self.documents
            .get_mut(id)
            .expect("restored scratch buffer must be registered")
            .dirty = !text.is_empty();
    }

    #[cfg(test)]
    pub(super) fn replace_active(&mut self, lines: Vec<String>) {
        let buffer = self
            .documents
            .get_mut(&self.active_id)
            .expect("active document buffer must be registered");
        buffer.replace_lines(lines);
    }

    pub(super) fn get_buffer(&self, id: &str) -> Option<&DocumentBuffer> {
        self.documents.get(id).filter(|buffer| buffer.loaded)
    }

    pub(super) fn get_buffer_mut(&mut self, id: &str) -> Option<&mut DocumentBuffer> {
        self.documents.get_mut(id).filter(|buffer| buffer.loaded)
    }

    pub(super) fn loaded_buffer_ids(&self) -> Vec<String> {
        self.documents
            .iter()
            .filter(|(_, buffer)| buffer.loaded)
            .map(|(id, _)| id.clone())
            .collect()
    }

    pub(super) fn manuscript_revisions(&self) -> impl Iterator<Item = (&str, u64)> {
        self.documents
            .iter()
            .filter(|(id, buffer)| {
                buffer.loaded && (id.starts_with("scene:") || id.starts_with("content-unit:"))
            })
            .map(|(id, buffer)| (id.as_str(), buffer.revision))
    }

    pub(super) fn render_data(
        &mut self,
        id: &str,
        render_markdown: bool,
    ) -> Option<(Arc<str>, Option<Arc<story_document::RenderedProjection>>)> {
        self.get_buffer(id)?;
        if self
            .documents
            .get(id)
            .is_some_and(|buffer| buffer.render_cache.is_some())
        {
            self.source_cache_hits = self.source_cache_hits.saturating_add(1);
        } else {
            self.source_cache_misses = self.source_cache_misses.saturating_add(1);
        }
        self.render_cache_order.retain(|cached_id| cached_id != id);
        self.render_cache_order.push_back(id.to_owned());
        while self.render_cache_order.len() > 4 {
            if let Some(evicted_id) = self.render_cache_order.pop_front()
                && let Some(buffer) = self.documents.get_mut(&evicted_id)
            {
                buffer.render_cache = None;
                buffer.mention_source_cache = None;
            }
        }
        self.get_buffer_mut(id)
            .map(|buffer| buffer.render_data(render_markdown))
    }

    pub(super) fn may_contain_rendered_markdown(&mut self, id: &str) -> Option<bool> {
        self.get_buffer_mut(id)
            .map(DocumentBuffer::may_contain_rendered_markdown)
    }

    #[cfg(test)]
    pub(super) fn has_rendered_projection(&self, id: &str) -> bool {
        self.documents
            .get(id)
            .and_then(|buffer| buffer.render_cache.as_ref())
            .is_some_and(|cache| cache.projection.is_some())
    }

    pub(super) fn remove_buffer(&mut self, id: &str) -> Option<DocumentBuffer> {
        #[cfg(test)]
        if self.active_id == id {
            return None;
        }
        self.render_cache_order.retain(|cached_id| cached_id != id);
        self.documents.remove(id)
    }

    #[cfg(test)]
    pub(super) fn dirty_manuscript_buffers(&self) -> Vec<(String, Vec<String>, String)> {
        self.documents
            .iter()
            .filter(|(id, buffer)| {
                buffer.dirty && (id.starts_with("scene:") || id.starts_with("content-unit:"))
            })
            .map(|(id, buffer)| (id.clone(), buffer.lines.clone(), buffer.saved_hash.clone()))
            .collect()
    }

    pub(super) fn dirty_buffer_ids(&self) -> Vec<String> {
        self.documents
            .iter()
            .filter(|(_, buffer)| buffer.dirty)
            .map(|(id, _)| id.clone())
            .collect()
    }

    pub(super) fn dirty_unattached_buffer_count(&self) -> usize {
        self.documents
            .iter()
            .filter(|(id, buffer)| {
                buffer.dirty
                    && !id.starts_with("scene:")
                    && !id.starts_with("content-unit:")
                    && !id.starts_with("assembly-draft:")
                    && !id.starts_with("scratch-buffer:")
            })
            .count()
    }

    pub(super) fn dirty_scratch_buffer_count(&self) -> usize {
        self.documents
            .iter()
            .filter(|(id, buffer)| buffer.dirty && id.starts_with("scratch-buffer:"))
            .count()
    }

    pub(super) fn has_dirty_manuscript_buffers(&self) -> bool {
        self.documents.iter().any(|(id, buffer)| {
            buffer.dirty && (id.starts_with("scene:") || id.starts_with("content-unit:"))
        })
    }

    pub(super) fn has_dirty_project_buffers(&self) -> bool {
        self.documents.iter().any(|(id, buffer)| {
            buffer.dirty
                && (id.starts_with("scene:")
                    || id.starts_with("content-unit:")
                    || id.starts_with("assembly-draft:"))
        })
    }

    pub(super) fn has_dirty_buffers(&self) -> bool {
        self.documents.values().any(|buffer| buffer.dirty)
    }

    pub(super) fn mark_saved(&mut self, id: &str, hash: String) {
        if let Some(buffer) = self.documents.get_mut(id) {
            buffer.saved_hash = hash;
            buffer.dirty = false;
        }
    }
}

#[cfg(test)]
impl std::ops::Deref for DocumentBuffers {
    type Target = DocumentBuffer;

    fn deref(&self) -> &Self::Target {
        self.documents
            .get(&self.active_id)
            .expect("active document buffer must be registered")
    }
}

#[cfg(test)]
impl std::ops::DerefMut for DocumentBuffers {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.documents
            .get_mut(&self.active_id)
            .expect("active document buffer must be registered")
    }
}

#[cfg(test)]
impl<T, const N: usize> PartialEq<[T; N]> for DocumentBuffers
where
    String: PartialEq<T>,
{
    fn eq(&self, other: &[T; N]) -> bool {
        self.lines_eq(other.as_slice())
    }
}

#[cfg(test)]
impl<T> PartialEq<Vec<T>> for DocumentBuffers
where
    String: PartialEq<T>,
{
    fn eq(&self, other: &Vec<T>) -> bool {
        self.lines_eq(other.as_slice())
    }
}

#[cfg(test)]
impl DocumentBuffers {
    fn lines_eq<T>(&self, other: &[T]) -> bool
    where
        String: PartialEq<T>,
    {
        let lines = &self
            .documents
            .get(&self.active_id)
            .expect("active document buffer must be registered")
            .lines;
        lines.len() == other.len() && lines.iter().zip(other).all(|(line, other)| line == other)
    }
}

#[cfg(test)]
mod word_count_tests {
    use super::*;

    #[test]
    fn word_counts_reuse_unchanged_lines_and_follow_policy_and_line_edits() {
        let mut buffer = DocumentBuffer::default();
        buffer.replace_lines(vec!["北京 café don't 12,345".into(); 1000]);
        let policy = story_core::WordCountPolicy::UnicodeWords;
        assert_eq!(
            buffer.word_count(policy),
            story_core::count_words_with_policy(&buffer.join("\n"), policy)
        );
        assert_eq!(
            buffer
                .word_count_cache
                .borrow()
                .as_ref()
                .unwrap()
                .counted_lines,
            1000
        );
        buffer.lines_mut()[500].push_str(" another word");
        let expected = story_core::count_words_with_policy(&buffer.join("\n"), policy);
        assert_eq!(buffer.word_count(policy), expected);
        assert_eq!(buffer.word_count(policy), expected);
        assert_eq!(
            buffer
                .word_count_cache
                .borrow()
                .as_ref()
                .unwrap()
                .counted_lines,
            1001
        );
        buffer.lines_mut().insert(100, "Added words\r".into());
        assert_eq!(
            buffer.word_count(policy),
            story_core::count_words_with_policy(&buffer.join("\n"), policy)
        );
        buffer.lines_mut().drain(400..405);
        assert_eq!(
            buffer.word_count(policy),
            story_core::count_words_with_policy(&buffer.join("\n"), policy)
        );
        let script_policy = story_core::WordCountPolicy::UnspacedScriptGraphemes;
        assert_eq!(
            buffer.word_count(script_policy),
            story_core::count_words_with_policy(&buffer.join("\n"), script_policy)
        );
        buffer.replace_lines(vec!["\r".into(), "".into(), "café 北京".into(), "".into()]);
        for policy in [policy, script_policy] {
            assert_eq!(
                buffer.word_count(policy),
                story_core::count_words_with_policy(&buffer.join("\n"), policy)
            );
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub(super) enum OutlinerColumn {
    Inclusion,
    Status,
    ActualWords,
    PlannedWords,
    Synopsis,
    PovCharacter,
    Characters,
    Plotlines,
    Locations,
    StoryTime,
    StoryDuration,
    DeadlineRemaining,
    CustomMetadata,
    CustomMetadataField(story_core::FieldId),
}

/// Presentation-only scene ordering for Outliner and Scene Cards. This never
/// changes the canonical manuscript positions stored by the project.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub(super) enum ScenePresentationSort {
    #[default]
    ManuscriptOrder,
    Title,
    Status,
    ActualWords,
    PlannedWords,
    Synopsis,
    PovCharacter,
    CustomMetadata(story_core::FieldId),
}

impl ScenePresentationSort {
    pub(super) const ALL: [Self; 7] = [
        Self::ManuscriptOrder,
        Self::Title,
        Self::Status,
        Self::ActualWords,
        Self::PlannedWords,
        Self::Synopsis,
        Self::PovCharacter,
    ];

    pub(super) fn label(self) -> String {
        match self {
            Self::ManuscriptOrder => "Manuscript order".into(),
            Self::Title => "Scene title (A–Z)".into(),
            Self::Status => "Status".into(),
            Self::ActualWords => "Actual words".into(),
            Self::PlannedWords => "Planned words".into(),
            Self::Synopsis => "Synopsis".into(),
            Self::PovCharacter => "POV character".into(),
            Self::CustomMetadata(_) => "Custom metadata".into(),
        }
    }
}

impl OutlinerColumn {
    pub(super) const ALL: [Self; 13] = [
        Self::Inclusion,
        Self::Status,
        Self::ActualWords,
        Self::PlannedWords,
        Self::Synopsis,
        Self::PovCharacter,
        Self::Characters,
        Self::Plotlines,
        Self::Locations,
        Self::StoryTime,
        Self::StoryDuration,
        Self::DeadlineRemaining,
        Self::CustomMetadata,
    ];

    pub(super) fn label(self) -> String {
        match self {
            Self::Inclusion => "Inclusion (always visible)".into(),
            Self::Status => "Status".into(),
            Self::ActualWords => "Actual words".into(),
            Self::PlannedWords => "Planned words".into(),
            Self::Synopsis => "Synopsis".into(),
            Self::PovCharacter => "POV character".into(),
            Self::Characters => "Characters".into(),
            Self::Plotlines => "Plotlines".into(),
            Self::Locations => "Locations".into(),
            Self::StoryTime => "Story time".into(),
            Self::StoryDuration => "Scene duration".into(),
            Self::DeadlineRemaining => "Deadline remaining".into(),
            Self::CustomMetadata => "Custom metadata".into(),
            Self::CustomMetadataField(_) => "Custom field".into(),
        }
    }

    pub(super) fn default_columns() -> Vec<Self> {
        vec![Self::Inclusion, Self::Status, Self::ActualWords]
    }

    pub(super) fn planning_preset() -> Vec<Self> {
        vec![
            Self::Inclusion,
            Self::Status,
            Self::ActualWords,
            Self::PlannedWords,
            Self::Synopsis,
            Self::PovCharacter,
            Self::Characters,
            Self::Plotlines,
            Self::Locations,
        ]
    }

    pub(super) fn progress_preset() -> Vec<Self> {
        vec![
            Self::Inclusion,
            Self::Status,
            Self::ActualWords,
            Self::PlannedWords,
        ]
    }
}

#[derive(Clone, Debug)]
pub(super) struct PaneState {
    pub(super) pane_id: u64,
    /// Formatting explicitly enabled for text typed at this pane's caret.
    /// This is view state, independent of the shared document buffer.
    pub(super) insertion_format: InlineFormatState,
    pub(super) workspace: Workspace,
    pub(super) display: EditorDisplay,
    pub(super) collapsed_outline_nodes: BTreeSet<NodeId>,
    /// Expansion state for Scene rows that own nested outline items.
    pub(super) collapsed_outline_scenes: BTreeSet<SceneId>,
    /// Expansion state for the selectable Book root belongs to this Outline
    /// pane just like expansion state for Sections and Chapters.
    pub(super) outline_book_collapsed: bool,
    pub(super) selected_card_chapter: Option<(NodeId, bool)>,
    pub(super) selected_scenes: BTreeSet<SceneId>,
    /// Structural multi-selection is pane-local and keyed by stable node ID.
    pub(super) selected_structural_nodes: BTreeSet<NodeId>,
    pub(super) removed_scenes_list: bool,
    pub(super) removed_scenes_return: Option<RemovedScenesReturn>,
    pub(super) removed_content_units_list: bool,
    pub(super) removed_structural_nodes_list: bool,
    pub(super) outline_root: Option<NodeId>,
    pub(super) scene_search_ids: Option<Vec<SceneId>>,
    pub(super) selected: usize,
    /// Expanded report branches in this pane's hierarchical Analysis browser.
    pub(super) analytics_expanded_categories: BTreeSet<String>,
    /// Keyboard focus between the Analysis tree and its result list.
    pub(super) analytics_results_focused: bool,
    /// Result identity currently selected in this pane's Analysis browser.
    /// The report is rebuilt while drawing; retaining the row identity keeps
    /// Enter routed to the result the author actually saw selected.
    pub(super) analytics_selected_result: Option<String>,
    /// A report-builder result belongs to the pane that requested it.
    pub(super) custom_analytics_report: Option<CustomAnalyticsReport>,
    /// Optional text captured when opening Linguistic Analysis from a
    /// manuscript selection. This is a report snapshot, not another editable
    /// document buffer; it remains local to the pane and is intentionally not
    /// persisted as duplicate manuscript text in the session file.
    pub(super) analytics_selection_snapshot: Option<AnalyticsSelectionSnapshot>,
    /// Focus within the Outline pane's Selected Outline Item form. This is
    /// pane-local because Outline panes retain independent selections.
    pub(super) outline_detail_focused: bool,
    pub(super) outline_detail_field: usize,
    /// Character cast presentation is view state: grouping/filter expansion in
    /// one Characters pane must not change another pane's cast navigation.
    pub(super) character_group_by: String,
    pub(super) character_collapsed_groups: BTreeSet<String>,
    pub(super) character_search_query: String,
    /// Stable identity to restore when a temporary cast search is cleared.
    pub(super) character_search_restore_id: Option<String>,
    pub(super) outliner_columns: Vec<OutlinerColumn>,
    pub(super) outliner_column_widths: Vec<(OutlinerColumn, u16)>,
    pub(super) scene_presentation_sort: ScenePresentationSort,
    pub(super) outline_filter_query: Option<story_core::QueryId>,
    pub(super) selection_key: Option<String>,
    pub(super) source_key: String,
    /// A transient continuous-editor projection over these shared manuscript
    /// buffers. The source buffers remain authoritative and independently
    /// undoable; this context stores only their stable order and labels.
    pub(super) continuous_edit: Option<ContinuousEditPane>,
    pub(super) scene_id: Option<SceneId>,
    pub(super) title: String,
    pub(super) content: String,
    /// Last rendered manuscript viewport and hit-test rectangle for this pane.
    pub(super) editor_viewport_width: usize,
    pub(super) editor_viewport_height: usize,
    pub(super) editor_screen_area: ratatui::layout::Rect,
    /// Vertical position within this pane's buffer or view.
    pub(super) scroll: usize,
    pub(super) follow_context: bool,
    pub(super) shared_scene: bool,
    /// Text cursor in this pane; never part of a document undo snapshot.
    pub(super) cursor: (usize, usize),
    /// Selection in a read-only/reference text view.
    pub(super) selection_anchor: Option<usize>,
    pub(super) text_selection_anchor: Option<(usize, usize)>,
    pub(super) proofreading: Option<ProofreadingReview>,
    /// Transient source highlight for the selected grammar finding. It is
    /// separate from the author's pane-local text selection and cursor.
    pub(super) proofreading_highlight: Option<ProofreadingHighlight>,
    pub(super) spelling: Option<SpellCheckReview>,
    pub(super) unicode: Option<UnicodeReview>,
    pub(super) thesaurus: Option<ThesaurusReview>,
    /// Selection in editable manuscript text, owned by this pane.
    pub(super) editor_selection: Option<(usize, usize)>,
    /// Editor presentation state belongs to this pane, even when another pane
    /// shows the same document buffer.
    pub(super) narrowed_passage: Option<(usize, usize)>,
    pub(super) extra_cursors: Vec<(usize, usize)>,
    pub(super) ownership: PaneOwnership,
    /// Reference-library document and navigation state belong to this pane,
    /// not to the application-wide focused-view facade.
    pub(super) reading_document: Option<story_core::ReadingId>,
    pub(super) reading_offset: u64,
    pub(super) reading_focus: bool,
    pub(super) reading_selection_start: Option<u64>,
    pub(super) reading_removed_list: bool,
    /// Planning-board identity and viewport belong to this pane, just like
    /// outline selection and editor scroll state.
    pub(super) planning_board_id: Option<story_core::PlanningBoardId>,
    pub(super) planning_board_view: Option<crate::PlanningBoardView>,
    pub(super) planning_board_area: Option<ratatui::layout::Rect>,
    pub(super) planning_drag: Option<crate::PlanningBoardDrag>,
    pub(super) planning_connector_source: Option<story_core::PlanningBoardItemId>,
    /// Search and query results are transient view context, not application-
    /// global state; separate Search panes retain independent result sets.
    pub(super) search_hits: Vec<story_storage::ProjectSearchHit>,
    pub(super) search_locations: Vec<(story_core::SceneId, usize, usize, u64)>,
    pub(super) search_result_rows: Vec<String>,
    pub(super) search_location_index: usize,
    pub(super) query_view: Option<story_core::QueryId>,
    /// Snapshot/revision review cursor and proposal review rows are local to
    /// the pane displaying those review results.
    pub(super) revision_diff: Option<story_core::SnapshotId>,
    pub(super) revision_scene: Option<story_core::SceneId>,
    pub(super) revision_index: usize,
    pub(super) revision_hunk: usize,
    pub(super) last_compile_diagnostic: Option<usize>,
    pub(super) proposal_review_active: bool,
    pub(super) proposal_review_rows: Vec<String>,
    pub(super) proposal_review_index: usize,
    /// Workspace and manuscript location navigation histories follow their
    /// pane rather than whichever pane happened to be focused last.
    pub(super) history: Vec<crate::Workspace>,
    pub(super) history_index: usize,
    pub(super) location_history: Vec<crate::EditorBookmark>,
    pub(super) forward_location_history: Vec<crate::EditorBookmark>,
    /// Series browsing and reference views retain their own selection context
    /// when another pane is focused.
    pub(super) selected_series_root: Option<PathBuf>,
    pub(super) series_reference_view: bool,
    pub(super) series_removed_books_view: bool,
    pub(super) series_references: Vec<crate::SeriesReferenceRow>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct ProofreadingHighlight {
    pub(super) start_byte: usize,
    pub(super) end_byte: usize,
    pub(super) buffer_revision: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct AnalyticsSelectionSnapshot {
    pub(super) source_label: String,
    pub(super) language: String,
    pub(super) text: String,
    pub(super) source_span: Option<AnalyticsSelectionSourceSpan>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct AnalyticsSelectionSourceSpan {
    pub(super) source_key: String,
    pub(super) start_byte: usize,
    pub(super) end_byte: usize,
    pub(super) buffer_revision: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct CustomAnalyticsReport {
    pub(super) definition: story_analysis::report_builder::ReportDefinition,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct ContinuousEditPane {
    /// `Some` for a structural container view; `None` for a selected-scene
    /// collection that has no single canonical structural parent.
    pub(super) root: Option<NodeId>,
    pub(super) sources: Vec<ContinuousEditSource>,
    #[serde(default)]
    pub(super) selection_anchor: Option<ContinuousSelectionAnchor>,
    /// Find results belong to this ordered multi-document view, rather than
    /// the globally focused scene. Offsets are local to each stable buffer.
    #[serde(default)]
    pub(super) find_matches: Vec<ContinuousFindMatch>,
    #[serde(default)]
    pub(super) find_index: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct ContinuousFindMatch {
    pub(super) source_key: String,
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) fingerprint: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct ContinuousSelectionAnchor {
    pub(super) source_key: String,
    pub(super) byte_offset: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct ContinuousEditSource {
    /// `scene:<uuid>` or `content-unit:<uuid>` shared-buffer identity.
    pub(super) key: String,
    pub(super) title: String,
}

/// Pane ownership controls lifecycle only. Every pane is otherwise an equal,
/// independent buffer and interaction context.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum PaneOwnership {
    Author,
    ApplicationTemporary {
        activity_id: String,
        /// Author pane that initiated this temporary activity. Lifecycle
        /// cleanup uses this relationship; focus changes do not.
        #[serde(default)]
        origin_pane_id: Option<u64>,
    },
}

impl PaneState {
    pub(super) fn new(pane_id: u64) -> Self {
        Self {
            pane_id,
            insertion_format: InlineFormatState::default(),
            workspace: Workspace::Editor,
            display: EditorDisplay::default(),
            collapsed_outline_nodes: BTreeSet::new(),
            collapsed_outline_scenes: BTreeSet::new(),
            outline_book_collapsed: false,
            selected_card_chapter: None,
            selected_scenes: BTreeSet::new(),
            selected_structural_nodes: BTreeSet::new(),
            removed_scenes_list: false,
            removed_scenes_return: None,
            removed_content_units_list: false,
            removed_structural_nodes_list: false,
            outline_root: None,
            scene_search_ids: None,
            selected: 0,
            analytics_expanded_categories: BTreeSet::new(),
            analytics_results_focused: false,
            analytics_selected_result: None,
            custom_analytics_report: None,
            analytics_selection_snapshot: None,
            outline_detail_focused: false,
            outline_detail_field: 0,
            character_group_by: "role".into(),
            character_collapsed_groups: BTreeSet::new(),
            character_search_query: String::new(),
            character_search_restore_id: None,
            outliner_columns: OutlinerColumn::default_columns(),
            outliner_column_widths: Vec::new(),
            scene_presentation_sort: ScenePresentationSort::default(),
            outline_filter_query: None,
            selection_key: None,
            source_key: "manuscript-editor".into(),
            continuous_edit: None,
            scene_id: None,
            title: "Manuscript".into(),
            content: String::new(),
            editor_viewport_width: 78,
            editor_viewport_height: 18,
            editor_screen_area: ratatui::layout::Rect::default(),
            scroll: 0,
            follow_context: false,
            shared_scene: false,
            cursor: (0, 0),
            selection_anchor: None,
            text_selection_anchor: None,
            proofreading: None,
            proofreading_highlight: None,
            spelling: None,
            unicode: None,
            thesaurus: None,
            editor_selection: None,
            narrowed_passage: None,
            extra_cursors: Vec::new(),
            ownership: PaneOwnership::Author,
            reading_document: None,
            reading_offset: 0,
            reading_focus: false,
            reading_selection_start: None,
            reading_removed_list: false,
            planning_board_id: None,
            planning_board_view: None,
            planning_board_area: None,
            planning_drag: None,
            planning_connector_source: None,
            search_hits: Vec::new(),
            search_locations: Vec::new(),
            search_result_rows: Vec::new(),
            search_location_index: 0,
            query_view: None,
            revision_diff: None,
            revision_scene: None,
            revision_index: 0,
            revision_hunk: 0,
            last_compile_diagnostic: None,
            proposal_review_active: false,
            proposal_review_rows: Vec::new(),
            proposal_review_index: 0,
            history: vec![crate::Workspace::Editor],
            history_index: 0,
            location_history: Vec::new(),
            forward_location_history: Vec::new(),
            selected_series_root: None,
            series_reference_view: false,
            series_removed_books_view: false,
            series_references: Vec::new(),
        }
    }

    pub(super) fn id(&self) -> u64 {
        self.pane_id
    }

    #[cfg(test)]
    pub(super) fn with_identity(mut self, pane_id: u64) -> Self {
        self.pane_id = pane_id;
        self
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub(super) struct InlineFormatState {
    #[serde(default)]
    pub(super) armed: bool,
    #[serde(default)]
    pub(super) bold: bool,
    #[serde(default)]
    pub(super) italic: bool,
    #[serde(default)]
    pub(super) underline: bool,
    #[serde(default)]
    pub(super) strikethrough: bool,
}

impl InlineFormatState {
    pub(super) fn is_empty(self) -> bool {
        !self.bold && !self.italic && !self.underline && !self.strikethrough
    }

    pub(super) fn delimiters(self) -> (String, String) {
        let mut opening = String::new();
        let mut closing = String::new();
        let mut close_parts = Vec::new();
        if self.bold {
            opening.push_str("<strong>");
            close_parts.push("</strong>");
        }
        if self.italic {
            opening.push_str("<em>");
            close_parts.push("</em>");
        }
        if self.underline {
            opening.push_str("<u>");
            close_parts.push("</u>");
        }
        if self.strikethrough {
            opening.push_str("<del>");
            close_parts.push("</del>");
        }
        for part in close_parts.into_iter().rev() {
            closing.push_str(part);
        }
        (opening, closing)
    }
}

/// Panes are stored homogeneously and addressed by stable identity. Collection
/// order remains only for deterministic presentation and legacy call sites;
/// no pane has a privileged lifecycle position.
#[derive(Clone, Debug)]
pub(super) struct PaneStates {
    panes: Vec<PaneState>,
    focused_id: u64,
    next_id: u64,
    discard_next_key_after_focus_repair: bool,
    /// Stable target for actions that switch from the manuscript to another pane.
    pub(super) preferred_other_pane_id: Option<u64>,
    maximized_scroll_positions: Option<BTreeMap<u64, usize>>,
    preserve_scroll_after_layout_restore: bool,
}

impl Default for PaneStates {
    fn default() -> Self {
        Self {
            panes: vec![PaneState::new(1)],
            focused_id: 1,
            next_id: 2,
            discard_next_key_after_focus_repair: false,
            preferred_other_pane_id: None,
            maximized_scroll_positions: None,
            preserve_scroll_after_layout_restore: false,
        }
    }
}

impl PaneStates {
    /// Read-only registered pane view. Collection insertion, removal and
    /// replacement stay inside this registry so callers cannot bypass its
    /// focus and identity bookkeeping.
    pub(super) fn panes(&self) -> &[PaneState] {
        &self.panes
    }

    /// Mutable pane view for pane-local state updates. This deliberately
    /// exposes a slice rather than the registry vector: callers cannot alter
    /// collection membership or ordering through this view.
    pub(super) fn panes_mut(&mut self) -> &mut [PaneState] {
        &mut self.panes
    }

    #[cfg(test)]
    pub(super) fn swap_order(&mut self, left: usize, right: usize) {
        self.panes.swap(left, right);
    }

    pub(super) fn capture_maximized_scroll_positions(&mut self) {
        self.maximized_scroll_positions = Some(
            self.panes
                .iter()
                .map(|pane| (pane.pane_id, pane.scroll))
                .collect(),
        );
    }

    pub(super) fn restore_maximized_scroll_positions(&mut self) {
        if let Some(scroll_positions) = self.maximized_scroll_positions.take() {
            for (pane_id, scroll) in scroll_positions {
                if let Some(pane) = self.get_mut(pane_id) {
                    pane.scroll = scroll;
                }
            }
            self.preserve_scroll_after_layout_restore = true;
        }
    }

    pub(super) fn take_preserve_scroll_after_layout_restore(&mut self) -> bool {
        std::mem::take(&mut self.preserve_scroll_after_layout_restore)
    }

    /// The focused identity is kept private so callers cannot create a stale
    /// focus reference. All focus changes must pass through `focus`, which
    /// accepts only identities currently registered in this collection.
    pub(super) fn focused_id(&self) -> u64 {
        self.focused_id
    }

    pub(super) fn focus(&mut self, pane_id: u64) -> Result<(), UnknownPaneIdentity> {
        if self.get(pane_id).is_none() {
            return Err(UnknownPaneIdentity(pane_id));
        }
        self.focused_id = pane_id;
        self.discard_next_key_after_focus_repair = false;
        Ok(())
    }

    pub(super) fn has_valid_focus(&self) -> bool {
        !self.panes.is_empty() && self.get(self.focused_id).is_some()
    }

    #[cfg(test)]
    pub(super) fn set_invalid_focus_for_test(&mut self, pane_id: u64) {
        self.focused_id = pane_id;
    }

    /// Repair stale runtime focus at application boundaries. Normal focus and
    /// lifecycle operations preserve this invariant; this guard also protects
    /// dispatch and rendering from malformed restored or legacy state.
    pub(super) fn repair_focus(&mut self) -> Option<u64> {
        if self.has_valid_focus() {
            return None;
        }
        let replacement = self.panes.first()?.pane_id;
        self.focused_id = replacement;
        self.discard_next_key_after_focus_repair = true;
        self.preferred_other_pane_id = self
            .panes
            .iter()
            .map(|pane| pane.pane_id)
            .find(|id| *id != replacement);
        Some(replacement)
    }

    /// A renderer or lifecycle guard may have repaired focus before the input
    /// dispatcher sees the stale identity. Discard one subsequent key unless
    /// the author explicitly focuses a pane, so that a key intended for the
    /// vanished pane cannot edit the recovery fallback.
    pub(super) fn take_repaired_focus_key_guard(&mut self) -> bool {
        std::mem::take(&mut self.discard_next_key_after_focus_repair)
    }

    /// Replace a restored pane set without ever exposing a focused identity
    /// that is absent from the replacement registry. The caller may apply a
    /// validated session focus later; until then, the prior focus is retained
    /// only if it exists in the new set, otherwise the first pane is focused.
    pub(super) fn replace_all(&mut self, panes: Vec<PaneState>) -> Result<(), &'static str> {
        if panes.is_empty() {
            return Err("restored workspace must contain a registered pane");
        }
        let mut ids = BTreeSet::new();
        if panes.iter().any(|pane| !ids.insert(pane.pane_id)) {
            return Err("restored workspace contains duplicate pane identities");
        }

        let focused_id = if ids.contains(&self.focused_id) {
            self.focused_id
        } else {
            panes[0].pane_id
        };
        let preferred_other_pane_id = self
            .preferred_other_pane_id
            .filter(|id| *id != focused_id && ids.contains(id))
            .or_else(|| {
                panes
                    .iter()
                    .map(|pane| pane.pane_id)
                    .find(|id| *id != focused_id)
            });
        let next_id = panes
            .iter()
            .map(|pane| pane.pane_id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);

        self.panes = panes;
        self.focused_id = focused_id;
        self.discard_next_key_after_focus_repair = false;
        self.preferred_other_pane_id = preferred_other_pane_id;
        self.next_id = self.next_id.max(next_id);
        debug_assert!(self.has_valid_focus());
        Ok(())
    }

    pub(super) fn allocate_id(&mut self) -> Result<u64, pane_layout::LayoutError> {
        let after_existing = self
            .panes
            .iter()
            .map(|pane| pane.pane_id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(pane_layout::LayoutError::PaneIdExhausted)?;
        let id = self.next_id.max(after_existing);
        self.next_id = id
            .checked_add(1)
            .ok_or(pane_layout::LayoutError::PaneIdExhausted)?;
        Ok(id)
    }

    pub(super) fn next_id(&self) -> u64 {
        self.next_id
    }

    pub(super) fn restore_allocation_state(&mut self, next_id: Option<u64>) {
        self.next_id = self.next_id.max(next_id.unwrap_or(1)).max(
            self.panes
                .iter()
                .map(|pane| pane.pane_id)
                .max()
                .unwrap_or(0)
                .saturating_add(1),
        );
    }

    pub(super) fn for_workspace(workspace: Workspace) -> Self {
        let mut panes = Self::default();
        panes.panes[0].workspace = workspace;
        panes
    }

    pub(super) fn get(&self, pane_id: u64) -> Option<&PaneState> {
        self.panes.iter().find(|pane| pane.pane_id == pane_id)
    }

    pub(super) fn get_mut(&mut self, pane_id: u64) -> Option<&mut PaneState> {
        self.panes.iter_mut().find(|pane| pane.pane_id == pane_id)
    }

    /// Reassign an identity only for restore/legacy-ID normalization paths.
    /// Registry references and allocation state move with the pane atomically.
    pub(super) fn reassign_identity(
        &mut self,
        current_id: u64,
        replacement_id: u64,
    ) -> Result<(), PaneIdentityError> {
        if current_id == replacement_id {
            return Ok(());
        }
        if self.get(current_id).is_none() {
            return Err(PaneIdentityError::UnknownCurrent(current_id));
        }
        if self.get(replacement_id).is_some() {
            return Err(PaneIdentityError::ReplacementAlreadyRegistered(
                replacement_id,
            ));
        }
        self.get_mut(current_id)
            .expect("registered pane was validated")
            .pane_id = replacement_id;
        if self.focused_id == current_id {
            self.focused_id = replacement_id;
        }
        if self.preferred_other_pane_id == Some(current_id) {
            self.preferred_other_pane_id = Some(replacement_id);
        }
        if let Some(scroll_positions) = self.maximized_scroll_positions.as_mut()
            && let Some(scroll) = scroll_positions.remove(&current_id)
        {
            scroll_positions.insert(replacement_id, scroll);
        }
        self.next_id = self.next_id.max(replacement_id.saturating_add(1));
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn focused_is_root(&self) -> bool {
        self.panes
            .first()
            .is_some_and(|pane| pane.pane_id == self.focused_id)
    }

    /// Validate runtime layouts, whose leaves are stable registered pane
    /// identities. A saved workspace may leave registered author panes dormant
    /// until another layout is selected; maximised restore trees must contain
    /// every pane in their active tree. Legacy ID translation belongs only at
    /// session restore.
    pub(super) fn layouts_reference_registered_panes(
        &self,
        active: &Option<pane_layout::PaneLayout>,
        restore: &Option<pane_layout::PaneLayout>,
    ) -> bool {
        let available = self
            .panes
            .iter()
            .map(|pane| pane.pane_id)
            .collect::<Vec<_>>();
        let available_ids = available.iter().copied().collect::<BTreeSet<_>>();
        let valid_layout =
            |layout: &pane_layout::PaneLayout| layout.is_valid_subset_of_panes(&available);
        let Some(active) = active.as_ref() else {
            return available_ids.is_empty() && restore.is_none();
        };
        if !valid_layout(active) {
            return false;
        }
        let active_ids = active.panes().into_iter().collect::<BTreeSet<_>>();
        match restore.as_ref() {
            Some(restore) => {
                valid_layout(restore)
                    && active_ids.is_subset(&restore.panes().into_iter().collect())
            }
            None => true,
        }
    }

    #[cfg(test)]
    pub(super) fn additional(&self) -> &[PaneState] {
        self.panes.get(1..).unwrap_or_default()
    }

    #[cfg(test)]
    pub(super) fn focused_additional_index(&self) -> usize {
        let root_id = self.panes.first().map_or(1, |pane| pane.pane_id);
        let target = if self.focused_id != root_id {
            self.focused_id
        } else {
            self.preferred_other_pane_id
                .or_else(|| self.additional().first().map(|pane| pane.pane_id))
                .unwrap_or(0)
        };
        self.additional()
            .iter()
            .position(|pane| pane.pane_id == target)
            .unwrap_or(0)
    }

    pub(super) fn push(&mut self, pane: PaneState) {
        self.next_id = self.next_id.max(pane.pane_id.saturating_add(1));
        self.panes.push(pane);
    }

    pub(super) fn remove_id(&mut self, pane_id: u64) -> Option<PaneState> {
        let index = self.panes.iter().position(|pane| pane.pane_id == pane_id)?;
        // PaneStates always has a focused pane. Refuse to remove the final
        // registered view; callers that want an empty workspace must first
        // replace it with the default Outline pane.
        if self.panes.len() <= 1 {
            return None;
        }
        if self.focused_id == pane_id {
            let replacement = self
                .preferred_other_pane_id
                .filter(|candidate| *candidate != pane_id && self.get(*candidate).is_some())
                .or_else(|| {
                    (1..self.panes.len())
                        .map(|offset| self.panes[(index + offset) % self.panes.len()].pane_id)
                        .find(|candidate| *candidate != pane_id)
                })?;
            self.focused_id = replacement;
        }
        if self.preferred_other_pane_id == Some(pane_id) {
            self.preferred_other_pane_id = self
                .panes
                .iter()
                .find(|pane| pane.pane_id != pane_id && pane.pane_id != self.focused_id)
                .map(|pane| pane.pane_id);
        }
        let removed = self.panes.remove(index);
        debug_assert!(
            self.has_valid_focus(),
            "pane removal must retain valid focus"
        );
        Some(removed)
    }
}

#[cfg(test)]
mod tests {
    use super::{DocumentBuffers, PaneState, PaneStates};
    use crate::pane_layout;
    use std::sync::Arc;

    #[test]
    fn pane_constructor_uses_the_registered_identity_without_a_primary_alias() {
        let pane = PaneState::new(19);
        assert_eq!(pane.pane_id, 19);
        assert_eq!(pane.source_key, "manuscript-editor");
        assert_eq!(pane.ownership, super::PaneOwnership::Author);
    }

    #[test]
    fn registered_identity_reassignment_moves_registry_references_atomically() {
        let mut panes = PaneStates::default();
        panes.focused_id = 1;
        panes.preferred_other_pane_id = Some(1);
        panes.maximized_scroll_positions = Some(std::collections::BTreeMap::from([(1, 12)]));

        panes.reassign_identity(1, 17).unwrap();

        assert!(panes.get(1).is_none());
        assert_eq!(panes.get(17).unwrap().id(), 17);
        assert_eq!(panes.focused_id(), 17);
        assert_eq!(panes.preferred_other_pane_id, Some(17));
        assert_eq!(panes.maximized_scroll_positions, Some([(17, 12)].into()));
        assert_eq!(panes.allocate_id().unwrap(), 18);
    }

    #[test]
    fn registered_identity_reassignment_rejects_unknown_or_duplicate_ids_without_changes() {
        let mut panes = PaneStates::default();
        panes.push(PaneState::new(2));
        panes.focus(1).unwrap();

        assert_eq!(
            panes.reassign_identity(99, 17),
            Err(super::PaneIdentityError::UnknownCurrent(99))
        );
        assert_eq!(
            panes.reassign_identity(1, 2),
            Err(super::PaneIdentityError::ReplacementAlreadyRegistered(2))
        );
        assert_eq!(
            panes.panes().iter().map(PaneState::id).collect::<Vec<_>>(),
            [1, 2]
        );
        assert_eq!(panes.focused_id(), 1);
    }

    #[test]
    fn document_contents_and_history_stay_with_stable_buffer_identity() {
        let mut buffers = DocumentBuffers::default();
        buffers.activate("scene:first");
        buffers.replace_active(vec!["First draft".into()]);
        buffers.saved_hash = "first-hash".into();
        buffers.dirty = true;
        buffers.undo_stack.push(crate::EditorSnapshot {
            lines: vec!["Before edit".into()],
            group_id: None,
            group_size: None,
        });

        buffers.activate("scene:second");
        buffers.replace_active(vec!["Second draft".into()]);
        buffers.saved_hash = "second-hash".into();

        let first = buffers.get_buffer("scene:first").unwrap();
        assert_eq!(first.as_slice(), &["First draft"]);
        assert_eq!(first.saved_hash, "first-hash");
        assert!(first.dirty);
        assert_eq!(first.undo_stack[0].lines, ["Before edit"]);

        let second = buffers.get_buffer("scene:second").unwrap();
        assert_eq!(second.as_slice(), &["Second draft"]);
        assert_eq!(second.saved_hash, "second-hash");
        assert!(!second.dirty);
    }

    #[test]
    fn scratch_buffers_are_initialized_as_loaded_document_buffers() {
        let mut buffers = DocumentBuffers::default();
        buffers.activate("scratch-buffer:author-pane");
        assert!(buffers.get_buffer("scratch-buffer:author-pane").is_some());
    }

    #[test]
    fn restored_scratch_text_is_seeded_into_its_document_buffer() {
        let mut buffers = DocumentBuffers::default();
        buffers.seed_loaded_buffer(
            "scratch-buffer:restored-pane",
            vec!["Recovered notes".into()],
        );
        buffers.activate("scratch-buffer:restored-pane");
        assert_eq!(buffers.join("\n"), "Recovered notes");
        assert_eq!(
            buffers
                .get_buffer("scratch-buffer:restored-pane")
                .unwrap()
                .join("\n"),
            "Recovered notes"
        );
    }

    #[test]
    fn continuous_render_markdown_hint_is_cached_and_invalidated_by_edits() {
        let mut buffers = DocumentBuffers::default();
        let id = "scene:formatting-hint";
        buffers.seed_loaded_buffer(id, vec!["Plain prose, with punctuation.".into()]);
        assert_eq!(buffers.may_contain_rendered_markdown(id), Some(false));
        let (_, projection) = buffers.render_data(id, false).unwrap();
        assert!(projection.is_none());
        assert!(!buffers.has_rendered_projection(id));

        buffers
            .get_buffer_mut(id)
            .unwrap()
            .replace_lines(vec!["This **bold** passage is formatted.".into()]);
        assert_eq!(buffers.may_contain_rendered_markdown(id), Some(true));
        let (_, projection) = buffers.render_data(id, true).unwrap();
        assert_eq!(projection.unwrap().text, "This bold passage is formatted.");
    }

    #[test]
    fn ordinary_line_edits_preserve_plain_hint_and_markdown_triggers_enable_projection() {
        let mut buffers = DocumentBuffers::default();
        let id = "scene:incremental-markdown-hint";
        buffers.seed_loaded_buffer(id, vec!["Plain prose".into(); 10_000]);
        assert_eq!(buffers.may_contain_rendered_markdown(id), Some(false));

        for suffix in [" a", "b", "c"] {
            buffers
                .get_buffer_mut(id)
                .unwrap()
                .edit_lines(false, |lines| lines[9_999].push_str(suffix));
            assert_eq!(buffers.may_contain_rendered_markdown(id), Some(false));
        }

        buffers
            .get_buffer_mut(id)
            .unwrap()
            .edit_lines(true, |lines| lines[9_999].push_str(" **bold**"));
        assert_eq!(buffers.may_contain_rendered_markdown(id), Some(true));
        let (_, projection) = buffers.render_data(id, true).unwrap();
        assert_eq!(
            projection.unwrap().text.lines().last(),
            Some("Plain prose abc bold")
        );
    }

    #[test]
    fn document_render_data_is_cached_until_the_buffer_text_changes() {
        let mut buffers = DocumentBuffers::from(vec!["A **bold** line.".into()]);
        let (source, projection) = buffers.render_data("manuscript-editor", true).unwrap();
        let (cached_source, cached_projection) =
            buffers.render_data("manuscript-editor", true).unwrap();
        assert!(Arc::ptr_eq(&source, &cached_source));
        assert!(Arc::ptr_eq(
            &projection.unwrap(),
            &cached_projection.unwrap()
        ));

        buffers.lines_mut()[0].push_str(" Updated.");
        let (updated_source, updated_projection) =
            buffers.render_data("manuscript-editor", true).unwrap();
        assert_eq!(&*updated_source, "A **bold** line. Updated.");
        assert!(updated_projection.unwrap().text.contains("Updated."));
    }

    #[test]
    fn document_render_cache_is_bounded_to_recent_buffers() {
        let mut buffers = DocumentBuffers::default();
        let mut first_source = None;
        for index in 0..5 {
            let id = format!("scratch-buffer:{index}");
            buffers.seed_loaded_buffer(&id, vec![format!("Buffer {index}")]);
            let (source, _) = buffers.render_data(&id, false).unwrap();
            if index == 0 {
                buffers.get_buffer_mut(&id).unwrap().mention_source_cache =
                    Some(super::MentionSourceCache {
                        hash: "hash".into(),
                        text: "saved\r\ntext".into(),
                        crlf_starts: vec![5].into(),
                    });
                let original = buffers.get_buffer(&id).unwrap();
                let cloned = original.clone();
                assert!(Arc::ptr_eq(
                    &original.mention_source_cache.as_ref().unwrap().text,
                    &cloned.mention_source_cache.as_ref().unwrap().text
                ));
                assert!(buffers.resource_statistics().2 >= "saved\r\ntext".len());
                first_source = Some(source);
            }
        }

        assert!(
            buffers
                .get_buffer("scratch-buffer:0")
                .unwrap()
                .mention_source_cache
                .is_none()
        );
        let (reloaded_source, _) = buffers.render_data("scratch-buffer:0", false).unwrap();
        assert!(!Arc::ptr_eq(
            &first_source.expect("first source was recorded"),
            &reloaded_source
        ));
    }

    #[test]
    fn focused_peer_index_uses_registered_root_identity() {
        let mut panes = PaneStates::default();
        panes.panes[0].pane_id = 17;
        panes.focused_id = 17;
        let first_peer = PaneState::new(23);
        let selected_peer = PaneState::new(31);
        panes.push(first_peer);
        panes.push(selected_peer);
        panes.preferred_other_pane_id = Some(31);

        assert_eq!(panes.focused_additional_index(), 1);
        panes.focused_id = 23;
        assert_eq!(panes.focused_additional_index(), 0);
    }

    #[test]
    fn runtime_layout_leaf_is_the_registered_pane_identity() {
        let mut panes = PaneStates::default();
        panes.panes[0].pane_id = 17;
        panes.panes[0].title = "Outline".into();

        assert_eq!(
            panes.get(17).map(|pane| pane.title.as_str()),
            Some("Outline")
        );
        let mut layout = Some(pane_layout::PaneLayout::default());
        layout.as_mut().unwrap().remap_panes(&[(1, 17)]).unwrap();
        let restore = None;
        assert!(panes.layouts_reference_registered_panes(&layout, &restore));
        assert_eq!(layout.unwrap().panes(), vec![17]);
    }

    #[test]
    fn runtime_layouts_reference_registered_panes_and_restore_the_active_tree() {
        let mut panes = PaneStates::default();
        panes.push(PaneState::new(2));
        let active_saved_layout = Some(pane_layout::PaneLayout::default());
        assert!(panes.layouts_reference_registered_panes(&active_saved_layout, &None));

        let mut full = pane_layout::PaneLayout::default();
        full.split(
            1,
            pane_layout::Orientation::Vertical,
            5_000,
            pane_layout::PaneRect {
                x: 0,
                y: 0,
                width: 100,
                height: 30,
            },
            0,
            0,
        )
        .unwrap();
        assert!(panes.layouts_reference_registered_panes(&Some(full.clone()), &None));

        let mut maximized = full.clone();
        maximized.only_focused(1).unwrap();
        assert!(
            panes.layouts_reference_registered_panes(&Some(maximized.clone()), &Some(full.clone()))
        );

        let invalid_restore = pane_layout::PaneLayout::single(99).unwrap();
        assert!(
            !panes.layouts_reference_registered_panes(
                &Some(maximized.clone()),
                &Some(invalid_restore)
            )
        );
        assert!(!panes.layouts_reference_registered_panes(
            &Some(pane_layout::PaneLayout::single(1).unwrap()),
            &Some(pane_layout::PaneLayout::single(2).unwrap())
        ));
        assert!(!panes.layouts_reference_registered_panes(&None, &Some(maximized)));
    }

    #[test]
    fn allocated_pane_identity_is_unique_among_registered_panes() {
        let mut panes = PaneStates::default();
        panes.panes[0].pane_id = 17;
        panes.focused_id = 17;

        assert_eq!(panes.allocate_id().unwrap(), 18);
        panes.restore_allocation_state(Some(4));
        assert_eq!(panes.allocate_id().unwrap(), 19);

        let restored = PaneState::new(34);
        panes.push(restored);
        assert_eq!(panes.allocate_id().unwrap(), 35);
    }

    #[test]
    fn runtime_layout_rejects_unregistered_pane_without_mutating_the_tree() {
        let panes = PaneStates::default();
        let mut layout = Some(pane_layout::PaneLayout::default());
        layout.as_mut().unwrap().remap_panes(&[(1, 99)]).unwrap();
        let before = layout.clone();
        let restore = None;

        assert!(!panes.layouts_reference_registered_panes(&layout, &restore));
        assert_eq!(layout, before);
    }

    #[test]
    fn removing_first_registered_pane_uses_same_lifecycle_as_every_other_pane() {
        let mut panes = PaneStates::default();
        let mut second = PaneState::new(2);
        second.title = "Outline".into();
        panes.push(second);

        let removed = panes.remove_id(1).expect("first pane must be removed");
        assert_eq!(removed.pane_id, 1);
        assert!(panes.get(1).is_none());
        assert_eq!(panes.panes.len(), 1);
        assert_eq!(panes.get(2).unwrap().title, "Outline");
        assert_eq!(panes.focused_id(), 2);
        assert!(panes.has_valid_focus());
    }

    #[test]
    fn focusing_an_unregistered_identity_is_rejected_without_changing_focus() {
        let mut panes = PaneStates::default();
        let mut second = PaneState::new(2);
        second.title = "Reference".into();
        panes.push(second);

        assert_eq!(panes.focus(99).unwrap_err().0, 99);
        assert_eq!(panes.focused_id(), 1);
        assert!(panes.has_valid_focus());
    }

    #[test]
    fn stale_focus_is_repaired_to_a_registered_pane_before_dispatch() {
        let mut panes = PaneStates::default();
        panes.push(PaneState::new(7));
        panes.focused_id = 99;

        assert_eq!(panes.repair_focus(), Some(1));
        assert!(panes.has_valid_focus());
        assert_eq!(panes.focused_id(), 1);
        assert_eq!(panes.preferred_other_pane_id, Some(7));
        assert!(panes.take_repaired_focus_key_guard());
        assert!(!panes.take_repaired_focus_key_guard());
        assert_eq!(panes.repair_focus(), None);

        panes.set_invalid_focus_for_test(99);
        assert_eq!(panes.repair_focus(), Some(1));
        panes.focus(7).unwrap();
        assert!(panes.has_valid_focus());
        assert!(!panes.take_repaired_focus_key_guard());
    }

    #[test]
    fn removing_focused_pane_selects_a_registered_survivor() {
        let mut panes = PaneStates::default();
        panes.push(PaneState::new(2));
        panes.push(PaneState::new(3));
        panes.focus(2).unwrap();

        let removed = panes.remove_id(2).expect("focused pane must be removable");

        assert_eq!(removed.pane_id, 2);
        assert_ne!(panes.focused_id(), 2);
        assert!(panes.has_valid_focus());
        assert!(panes.get(panes.focused_id()).is_some());
    }

    #[test]
    fn removing_the_final_registered_pane_is_rejected() {
        let mut panes = PaneStates::default();

        assert!(panes.remove_id(1).is_none());
        assert_eq!(panes.focused_id(), 1);
        assert!(panes.has_valid_focus());
    }

    #[test]
    fn replacing_registry_keeps_focus_valid_and_rejects_invalid_sets_atomically() {
        let mut panes = PaneStates::default();
        panes.push(PaneState::new(2));
        panes.focus(2).unwrap();

        panes
            .replace_all(vec![PaneState::new(3), PaneState::new(4)])
            .unwrap();
        assert_eq!(panes.focused_id(), 3);
        assert_eq!(panes.preferred_other_pane_id, Some(4));
        assert!(panes.has_valid_focus());

        let before = panes
            .panes
            .iter()
            .map(|pane| pane.pane_id)
            .collect::<Vec<_>>();
        assert!(panes.replace_all(Vec::new()).is_err());
        assert!(
            panes
                .replace_all(vec![PaneState::new(8), PaneState::new(8)])
                .is_err()
        );
        assert_eq!(
            panes
                .panes
                .iter()
                .map(|pane| pane.pane_id)
                .collect::<Vec<_>>(),
            before
        );
        assert_eq!(panes.focused_id(), 3);
        assert!(panes.has_valid_focus());
    }
}
