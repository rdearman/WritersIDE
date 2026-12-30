CREATE TABLE outline_group_operation(
  id TEXT PRIMARY KEY,
  operation_type TEXT NOT NULL CHECK(operation_type IN('group','ungroup')),
  group_node_id TEXT NOT NULL,
  parent_key TEXT NOT NULL,
  group_position INTEGER NOT NULL CHECK(group_position>=0),
  created_at TEXT NOT NULL,
  undone_at TEXT
);
CREATE TABLE outline_group_operation_item(
  operation_id TEXT NOT NULL REFERENCES outline_group_operation(id) ON DELETE RESTRICT,
  item_kind TEXT NOT NULL CHECK(item_kind IN('scene','structural')),
  item_id TEXT NOT NULL,
  before_position INTEGER NOT NULL CHECK(before_position>=0),
  selected INTEGER NOT NULL CHECK(selected IN(0,1)),
  group_position INTEGER,
  PRIMARY KEY(operation_id,item_kind,item_id),
  UNIQUE(operation_id,before_position),
  UNIQUE(operation_id,group_position)
);
CREATE TABLE outline_group_operation_member(
  operation_id TEXT NOT NULL REFERENCES outline_group_operation(id) ON DELETE RESTRICT,
  item_kind TEXT NOT NULL CHECK(item_kind IN('scene','structural')),
  item_id TEXT NOT NULL,
  group_position INTEGER NOT NULL CHECK(group_position>=0),
  PRIMARY KEY(operation_id,item_kind,item_id),
  UNIQUE(operation_id,group_position)
);

DROP TRIGGER structural_history_order_removal_insert;
DROP TRIGGER structural_history_order_batch_insert;
DROP TRIGGER structural_history_order_reorder_insert;
DROP TRIGGER structural_history_order_conversion_insert;
ALTER TABLE structural_history_order RENAME TO structural_history_order_v77;
CREATE TABLE structural_history_order(
  sequence INTEGER PRIMARY KEY AUTOINCREMENT,
  operation_kind TEXT NOT NULL CHECK(operation_kind IN('removal','batch_creation','reorder','conversion','group')),
  operation_id TEXT NOT NULL,
  UNIQUE(operation_kind,operation_id)
);
INSERT INTO structural_history_order(sequence,operation_kind,operation_id)
SELECT sequence,operation_kind,operation_id FROM structural_history_order_v77 ORDER BY sequence;
DROP TABLE structural_history_order_v77;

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
