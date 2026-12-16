-- Archived root nodes retain their old positions for restoration, but those
-- positions must not reserve slots in the active Book outline. Otherwise a
-- new root insertion or subtree duplication can collide with an archived row.
DROP INDEX structural_root_position;
CREATE UNIQUE INDEX structural_root_position
  ON structural_node(position)
  WHERE archived=0 AND parent_id IS NULL AND parent_scene_id IS NULL;
