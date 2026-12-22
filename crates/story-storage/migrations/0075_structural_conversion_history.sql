CREATE TABLE structural_conversion_operation(
  id TEXT PRIMARY KEY,
  root_node_id TEXT NOT NULL,
  source_kind TEXT NOT NULL CHECK(source_kind IN('group','section','chapter')),
  target_kind TEXT NOT NULL CHECK(target_kind IN('group','section','chapter')),
  created_at TEXT NOT NULL,
  undone_at TEXT
);
CREATE TABLE structural_conversion_preserved_scene(
  operation_id TEXT NOT NULL REFERENCES structural_conversion_operation(id) ON DELETE RESTRICT,
  scene_id TEXT NOT NULL,
  PRIMARY KEY(operation_id,scene_id)
);
CREATE TABLE structural_conversion_outline_item(
  operation_id TEXT NOT NULL REFERENCES structural_conversion_operation(id) ON DELETE RESTRICT,
  side TEXT NOT NULL CHECK(side IN('before','after')),
  item_kind TEXT NOT NULL CHECK(item_kind IN('scene','structural')),
  item_id TEXT NOT NULL,
  kind TEXT NOT NULL,
  position INTEGER NOT NULL CHECK(position>=0),
  PRIMARY KEY(operation_id,side,item_kind,item_id)
);

DROP TRIGGER structural_history_order_removal_insert;
DROP TRIGGER structural_history_order_batch_insert;
DROP TRIGGER structural_history_order_reorder_insert;
ALTER TABLE structural_history_order RENAME TO structural_history_order_v74;
CREATE TABLE structural_history_order(
  sequence INTEGER PRIMARY KEY AUTOINCREMENT,
  operation_kind TEXT NOT NULL CHECK(operation_kind IN('removal','batch_creation','reorder','conversion')),
  operation_id TEXT NOT NULL,
  UNIQUE(operation_kind,operation_id)
);
INSERT INTO structural_history_order(sequence,operation_kind,operation_id)
SELECT sequence,operation_kind,operation_id FROM structural_history_order_v74 ORDER BY sequence;
DROP TABLE structural_history_order_v74;

CREATE TRIGGER structural_history_order_removal_insert
AFTER INSERT ON structural_removal
BEGIN
  INSERT INTO structural_history_order(operation_kind,operation_id) VALUES('removal',NEW.id);
END;
CREATE TRIGGER structural_history_order_batch_insert
AFTER INSERT ON structural_batch_creation
BEGIN
  INSERT INTO structural_history_order(operation_kind,operation_id) VALUES('batch_creation',NEW.id);
END;
CREATE TRIGGER structural_history_order_reorder_insert
AFTER INSERT ON structural_reorder_operation
BEGIN
  INSERT INTO structural_history_order(operation_kind,operation_id) VALUES('reorder',NEW.id);
END;
CREATE TRIGGER structural_history_order_conversion_insert
AFTER INSERT ON structural_conversion_operation
BEGIN
  INSERT INTO structural_history_order(operation_kind,operation_id) VALUES('conversion',NEW.id);
END;
