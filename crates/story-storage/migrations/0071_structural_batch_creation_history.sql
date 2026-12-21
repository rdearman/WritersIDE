CREATE TABLE IF NOT EXISTS structural_batch_creation(
  id TEXT PRIMARY KEY,
  root_node_id TEXT NOT NULL REFERENCES structural_node(id) ON DELETE RESTRICT,
  created_at TEXT NOT NULL,
  undone_at TEXT
);
CREATE TABLE IF NOT EXISTS structural_batch_creation_node(
  batch_id TEXT NOT NULL REFERENCES structural_batch_creation(id) ON DELETE RESTRICT,
  node_id TEXT NOT NULL REFERENCES structural_node(id) ON DELETE RESTRICT,
  parent_id TEXT REFERENCES structural_node(id) ON DELETE RESTRICT,
  position INTEGER NOT NULL,
  PRIMARY KEY(batch_id,node_id)
);
CREATE TABLE IF NOT EXISTS structural_batch_creation_scene(
  batch_id TEXT NOT NULL REFERENCES structural_batch_creation(id) ON DELETE RESTRICT,
  scene_id TEXT NOT NULL REFERENCES scene(id) ON DELETE RESTRICT,
  chapter_id TEXT NOT NULL REFERENCES structural_node(id) ON DELETE RESTRICT,
  position INTEGER NOT NULL,
  initial_sha256 TEXT NOT NULL,
  PRIMARY KEY(batch_id,scene_id)
);

CREATE TABLE IF NOT EXISTS structural_history_order(
  sequence INTEGER PRIMARY KEY AUTOINCREMENT,
  operation_kind TEXT NOT NULL CHECK(operation_kind IN('removal','batch_creation')),
  operation_id TEXT NOT NULL,
  UNIQUE(operation_kind,operation_id)
);

INSERT OR IGNORE INTO structural_history_order(operation_kind,operation_id)
SELECT 'removal',id FROM structural_removal ORDER BY CAST(created_at AS INTEGER),rowid;

CREATE TRIGGER IF NOT EXISTS structural_history_order_removal_insert
AFTER INSERT ON structural_removal
BEGIN
  INSERT INTO structural_history_order(operation_kind,operation_id)
  VALUES('removal',NEW.id);
END;

CREATE TRIGGER IF NOT EXISTS structural_history_order_batch_insert
AFTER INSERT ON structural_batch_creation
BEGIN
  INSERT INTO structural_history_order(operation_kind,operation_id)
  VALUES('batch_creation',NEW.id);
END;
