CREATE TABLE IF NOT EXISTS structural_batch_creation_content_unit(
  batch_id TEXT NOT NULL REFERENCES structural_batch_creation(id) ON DELETE RESTRICT,
  content_unit_id TEXT NOT NULL REFERENCES content_unit(id) ON DELETE RESTRICT,
  parent_node_id TEXT REFERENCES structural_node(id) ON DELETE RESTRICT,
  position INTEGER NOT NULL,
  initial_sha256 TEXT NOT NULL,
  PRIMARY KEY(batch_id,content_unit_id)
);
