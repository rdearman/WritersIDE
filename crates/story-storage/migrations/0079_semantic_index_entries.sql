CREATE TABLE IF NOT EXISTS semantic_index_entry(
  id TEXT PRIMARY KEY,
  anchor_id TEXT NOT NULL REFERENCES passage_anchor(id) ON DELETE CASCADE,
  term TEXT NOT NULL CHECK(length(trim(term))>0),
  subentry TEXT,
  sort_as TEXT,
  see TEXT,
  see_also TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS semantic_index_entry_term ON semantic_index_entry(term COLLATE NOCASE, subentry COLLATE NOCASE);
CREATE INDEX IF NOT EXISTS semantic_index_entry_anchor ON semantic_index_entry(anchor_id);
