CREATE TABLE structural_reorder_operation(
  id TEXT PRIMARY KEY,
  created_at TEXT NOT NULL,
  undone_at TEXT
);
CREATE TABLE structural_reorder_item(
  operation_id TEXT NOT NULL REFERENCES structural_reorder_operation(id) ON DELETE RESTRICT,
  parent_key TEXT NOT NULL,
  item_kind TEXT NOT NULL CHECK(item_kind IN('scene','structural')),
  item_id TEXT NOT NULL,
  before_position INTEGER NOT NULL CHECK(before_position>=0),
  after_position INTEGER NOT NULL CHECK(after_position>=0),
  PRIMARY KEY(operation_id,parent_key,item_kind,item_id),
  UNIQUE(operation_id,parent_key,before_position),
  UNIQUE(operation_id,parent_key,after_position)
);

DROP TRIGGER IF EXISTS structural_history_order_removal_insert;
DROP TRIGGER IF EXISTS structural_history_order_batch_insert;
ALTER TABLE structural_history_order RENAME TO structural_history_order_v71;
CREATE TABLE structural_history_order(
  sequence INTEGER PRIMARY KEY AUTOINCREMENT,
  operation_kind TEXT NOT NULL CHECK(operation_kind IN('removal','batch_creation','reorder')),
  operation_id TEXT NOT NULL,
  UNIQUE(operation_kind,operation_id)
);
INSERT INTO structural_history_order(sequence,operation_kind,operation_id)
SELECT sequence,operation_kind,operation_id FROM structural_history_order_v71 ORDER BY sequence;
DROP TABLE structural_history_order_v71;

CREATE TRIGGER structural_history_order_removal_insert
AFTER INSERT ON structural_removal
BEGIN
  INSERT INTO structural_history_order(operation_kind,operation_id)
  VALUES('removal',NEW.id);
END;
CREATE TRIGGER structural_history_order_batch_insert
AFTER INSERT ON structural_batch_creation
BEGIN
  INSERT INTO structural_history_order(operation_kind,operation_id)
  VALUES('batch_creation',NEW.id);
END;
CREATE TRIGGER structural_history_order_reorder_insert
AFTER INSERT ON structural_reorder_operation
BEGIN
  INSERT INTO structural_history_order(operation_kind,operation_id)
  VALUES('reorder',NEW.id);
END;
