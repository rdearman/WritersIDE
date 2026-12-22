DROP TRIGGER structural_history_order_conversion_insert;

CREATE TABLE structural_conversion_operation_v76(
  id TEXT PRIMARY KEY,
  root_node_id TEXT NOT NULL,
  source_kind TEXT NOT NULL CHECK(source_kind IN('scene','group','section','chapter')),
  target_kind TEXT NOT NULL CHECK(target_kind IN('scene','group','section','chapter')),
  scope_parent_id TEXT,
  source_unplaced_position INTEGER,
  created_at TEXT NOT NULL,
  undone_at TEXT
);
INSERT INTO structural_conversion_operation_v76(id,root_node_id,source_kind,target_kind,created_at,undone_at)
SELECT id,root_node_id,source_kind,target_kind,created_at,undone_at
FROM structural_conversion_operation;

CREATE TABLE structural_conversion_preserved_scene_v76 AS
SELECT operation_id,scene_id FROM structural_conversion_preserved_scene;
CREATE TABLE structural_conversion_outline_item_v76 AS
SELECT operation_id,side,item_kind,item_id,kind,position FROM structural_conversion_outline_item;

DROP TABLE structural_conversion_outline_item;
DROP TABLE structural_conversion_preserved_scene;
DROP TABLE structural_conversion_operation;
ALTER TABLE structural_conversion_operation_v76 RENAME TO structural_conversion_operation;

CREATE TABLE structural_conversion_preserved_scene(
  operation_id TEXT NOT NULL REFERENCES structural_conversion_operation(id) ON DELETE RESTRICT,
  scene_id TEXT NOT NULL,
  PRIMARY KEY(operation_id,scene_id)
);
INSERT INTO structural_conversion_preserved_scene SELECT operation_id,scene_id FROM structural_conversion_preserved_scene_v76;
DROP TABLE structural_conversion_preserved_scene_v76;

CREATE TABLE structural_conversion_outline_item(
  operation_id TEXT NOT NULL REFERENCES structural_conversion_operation(id) ON DELETE RESTRICT,
  side TEXT NOT NULL CHECK(side IN('before','after')),
  item_kind TEXT NOT NULL CHECK(item_kind IN('scene','structural')),
  item_id TEXT NOT NULL,
  kind TEXT NOT NULL,
  position INTEGER NOT NULL CHECK(position>=0),
  PRIMARY KEY(operation_id,side,item_kind,item_id)
);
INSERT INTO structural_conversion_outline_item SELECT operation_id,side,item_kind,item_id,kind,position FROM structural_conversion_outline_item_v76;
DROP TABLE structural_conversion_outline_item_v76;

CREATE TRIGGER structural_history_order_conversion_insert
AFTER INSERT ON structural_conversion_operation
BEGIN
  INSERT INTO structural_history_order(operation_kind,operation_id) VALUES('conversion',NEW.id);
END;
