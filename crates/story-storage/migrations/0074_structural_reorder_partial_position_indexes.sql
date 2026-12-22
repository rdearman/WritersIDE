ALTER TABLE structural_reorder_item RENAME TO structural_reorder_item_v72;
CREATE TABLE structural_reorder_item(
  operation_id TEXT NOT NULL REFERENCES structural_reorder_operation(id) ON DELETE RESTRICT,
  parent_key TEXT NOT NULL,
  item_kind TEXT NOT NULL CHECK(item_kind IN('scene','structural')),
  item_id TEXT NOT NULL,
  before_position INTEGER NOT NULL CHECK(before_position>=0),
  after_position INTEGER NOT NULL CHECK(after_position>=0),
  PRIMARY KEY(operation_id,parent_key,item_kind,item_id)
);
INSERT INTO structural_reorder_item(operation_id,parent_key,item_kind,item_id,before_position,after_position)
SELECT operation_id,parent_key,item_kind,item_id,before_position,after_position
FROM structural_reorder_item_v72;
DROP TABLE structural_reorder_item_v72;
CREATE UNIQUE INDEX structural_reorder_item_before_position
  ON structural_reorder_item(operation_id,parent_key,before_position)
  WHERE before_position < 9223372036854775807;
CREATE UNIQUE INDEX structural_reorder_item_after_position
  ON structural_reorder_item(operation_id,parent_key,after_position)
  WHERE after_position < 9223372036854775807;
