-- Structural items parented by a Scene also have parent_id=NULL. The
-- original root-order index therefore incorrectly treated Scene children as
-- Book-root structural items and rejected equal sibling positions under
-- different Scene parents. Scope the root index to items with neither parent.
DROP INDEX structural_root_position;
CREATE UNIQUE INDEX structural_root_position
  ON structural_node(position)
  WHERE parent_id IS NULL AND parent_scene_id IS NULL;
