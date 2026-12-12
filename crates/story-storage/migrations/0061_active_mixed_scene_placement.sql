-- Scene placement identity remains the row's presence; a NULL parent is a
-- directly placed Book-level Scene, while no row means unplaced. Archived
-- placements retain their former positions and do not reserve active slots.
DROP TRIGGER IF EXISTS placement_document_parent_insert;
DROP TRIGGER IF EXISTS placement_document_parent_update;
DROP TRIGGER IF EXISTS scene_cannot_place_in_archived_chapter;
DROP TRIGGER IF EXISTS scene_cannot_move_to_archived_chapter;
DROP TRIGGER IF EXISTS scene_restore_requires_active_chapter;
DROP TRIGGER IF EXISTS scene_placement_restore_order;
DROP TRIGGER IF EXISTS structural_outline_active_order_insert;
DROP TRIGGER IF EXISTS structural_outline_active_order_update;
DROP TRIGGER IF EXISTS node_kind_protect;
DROP TRIGGER IF EXISTS node_delete_protect;
DROP TRIGGER IF EXISTS structural_node_kind_conversion_guard;
DROP TRIGGER IF EXISTS structural_node_archive_requires_empty;

CREATE TABLE scene_placement_v61(
  scene_id TEXT PRIMARY KEY REFERENCES scene(id) ON DELETE CASCADE,
  chapter_id TEXT REFERENCES structural_node(id) ON DELETE RESTRICT,
  position INTEGER NOT NULL CHECK(position>=0)
);
INSERT INTO scene_placement_v61(scene_id,chapter_id,position)
SELECT scene_id,chapter_id,position FROM scene_placement;
DROP TABLE scene_placement;
ALTER TABLE scene_placement_v61 RENAME TO scene_placement;
CREATE INDEX scene_placement_parent_order ON scene_placement(chapter_id,position,scene_id);

CREATE TRIGGER placement_document_parent_insert
BEFORE INSERT ON scene_placement
WHEN NEW.chapter_id IS NOT NULL
BEGIN
  SELECT CASE
    WHEN (SELECT kind FROM structural_node WHERE id=NEW.chapter_id)
      NOT IN ('section','chapter')
    THEN RAISE(ABORT,'scene destination must be the Book, a section, or a chapter')
  END;
  SELECT CASE
    WHEN EXISTS(SELECT 1 FROM structural_node node
      WHERE node.id=NEW.chapter_id AND node.archived=1)
    THEN RAISE(ABORT,'cannot place a scene in a removed section or chapter')
  END;
END;

CREATE TRIGGER placement_document_parent_update
BEFORE UPDATE OF chapter_id ON scene_placement
WHEN NEW.chapter_id IS NOT NULL
BEGIN
  SELECT CASE
    WHEN (SELECT kind FROM structural_node WHERE id=NEW.chapter_id)
      NOT IN ('section','chapter')
    THEN RAISE(ABORT,'scene destination must be the Book, a section, or a chapter')
  END;
  SELECT CASE
    WHEN EXISTS(SELECT 1 FROM structural_node node
      WHERE node.id=NEW.chapter_id AND node.archived=1)
    THEN RAISE(ABORT,'cannot place a scene in a removed section or chapter')
  END;
END;

CREATE TRIGGER scene_placement_active_order_insert
BEFORE INSERT ON scene_placement
WHEN (SELECT archived FROM scene WHERE id=NEW.scene_id)=0
BEGIN
  SELECT CASE WHEN EXISTS(
    SELECT 1 FROM scene_placement other
    JOIN scene other_scene ON other_scene.id=other.scene_id
    WHERE other_scene.archived=0
      AND other.scene_id<>NEW.scene_id
      AND other.position=NEW.position
      AND (other.chapter_id=NEW.chapter_id OR
           (other.chapter_id IS NULL AND NEW.chapter_id IS NULL))
  ) THEN RAISE(ABORT,'active scenes must have unique sibling positions') END;
  SELECT CASE WHEN EXISTS(
    SELECT 1 FROM structural_node node
    WHERE node.archived=0 AND node.position=NEW.position
      AND (node.parent_id=NEW.chapter_id OR
           (node.parent_id IS NULL AND NEW.chapter_id IS NULL))
  ) THEN RAISE(ABORT,'active outline items must have unique sibling positions') END;
END;

CREATE TRIGGER scene_placement_active_order_update
BEFORE UPDATE OF chapter_id,position ON scene_placement
WHEN (SELECT archived FROM scene WHERE id=NEW.scene_id)=0
BEGIN
  SELECT CASE WHEN EXISTS(
    SELECT 1 FROM scene_placement other
    JOIN scene other_scene ON other_scene.id=other.scene_id
    WHERE other_scene.archived=0
      AND other.scene_id<>NEW.scene_id
      AND other.position=NEW.position
      AND (other.chapter_id=NEW.chapter_id OR
           (other.chapter_id IS NULL AND NEW.chapter_id IS NULL))
  ) THEN RAISE(ABORT,'active scenes must have unique sibling positions') END;
  SELECT CASE WHEN EXISTS(
    SELECT 1 FROM structural_node node
    WHERE node.archived=0 AND node.position=NEW.position
      AND (node.parent_id=NEW.chapter_id OR
           (node.parent_id IS NULL AND NEW.chapter_id IS NULL))
  ) THEN RAISE(ABORT,'active outline items must have unique sibling positions') END;
END;

CREATE TRIGGER scene_placement_restore_order
BEFORE UPDATE OF archived ON scene
WHEN OLD.archived=1 AND NEW.archived=0
BEGIN
  SELECT CASE WHEN EXISTS(
    SELECT 1 FROM scene_placement placement
    WHERE placement.scene_id=NEW.id AND (
      EXISTS(SELECT 1 FROM scene_placement other
        JOIN scene other_scene ON other_scene.id=other.scene_id
        WHERE other_scene.archived=0 AND other.scene_id<>NEW.id
          AND other.position=placement.position
          AND (other.chapter_id=placement.chapter_id OR
               (other.chapter_id IS NULL AND placement.chapter_id IS NULL)))
      OR EXISTS(SELECT 1 FROM structural_node node
        WHERE node.archived=0 AND node.position=placement.position
          AND (node.parent_id=placement.chapter_id OR
               (node.parent_id IS NULL AND placement.chapter_id IS NULL)))
    )
  ) THEN RAISE(ABORT,'restore the scene after resolving its occupied outline position') END;
END;

CREATE TRIGGER structural_node_archive_requires_empty
BEFORE UPDATE OF archived ON structural_node
WHEN OLD.archived=0 AND NEW.archived=1 AND (
  EXISTS(SELECT 1 FROM structural_node child WHERE child.parent_id=OLD.id AND child.archived=0)
  OR EXISTS(SELECT 1 FROM scene_placement placement JOIN scene ON scene.id=placement.scene_id
    WHERE placement.chapter_id=OLD.id AND scene.archived=0)
  OR EXISTS(SELECT 1 FROM content_unit unit WHERE unit.parent_node_id=OLD.id AND unit.archived=0)
)
BEGIN
  SELECT RAISE(ABORT,'move or remove dependent content before removing this section or chapter');
END;

CREATE TRIGGER structural_outline_active_order_insert
BEFORE INSERT ON structural_node
WHEN NEW.archived=0 AND EXISTS(
  SELECT 1 FROM scene_placement placement
  JOIN scene ON scene.id=placement.scene_id
  WHERE scene.archived=0 AND placement.position=NEW.position
    AND (placement.chapter_id=NEW.parent_id OR
         (placement.chapter_id IS NULL AND NEW.parent_id IS NULL))
)
BEGIN
  SELECT RAISE(ABORT,'active outline items must have unique sibling positions');
END;

CREATE TRIGGER structural_outline_active_order_update
BEFORE UPDATE OF parent_id,position,archived ON structural_node
WHEN NEW.archived=0 AND EXISTS(
  SELECT 1 FROM scene_placement placement
  JOIN scene ON scene.id=placement.scene_id
  WHERE scene.archived=0 AND placement.position=NEW.position
    AND (placement.chapter_id=NEW.parent_id OR
         (placement.chapter_id IS NULL AND NEW.parent_id IS NULL))
)
BEGIN
  SELECT RAISE(ABORT,'active outline items must have unique sibling positions');
END;

CREATE TRIGGER node_kind_protect
BEFORE UPDATE OF kind ON structural_node
WHEN OLD.kind='chapter' AND NEW.kind NOT IN ('chapter','section')
  AND EXISTS(SELECT 1 FROM scene_placement WHERE chapter_id=OLD.id)
BEGIN
  SELECT RAISE(ABORT,'move scenes before converting this item to an incompatible type');
END;

CREATE TRIGGER structural_node_kind_conversion_guard
BEFORE UPDATE OF kind ON structural_node
WHEN NEW.kind<>OLD.kind
BEGIN
  SELECT CASE WHEN NEW.kind='chapter' AND EXISTS(
    SELECT 1 FROM structural_node WHERE parent_id=OLD.id AND kind<>'section'
  ) THEN RAISE(ABORT,'a chapter cannot contain these child document types') END;
  SELECT CASE WHEN NEW.kind NOT IN ('chapter','section') AND EXISTS(
    SELECT 1 FROM scene_placement WHERE chapter_id=OLD.id
  ) THEN RAISE(ABORT,'move scenes before converting this item to an incompatible type') END;
  SELECT CASE WHEN NEW.kind<>'chapter' AND EXISTS(
    SELECT 1 FROM content_unit WHERE parent_node_id=OLD.id AND kind='chapter_body'
  ) THEN RAISE(ABORT,'move or preserve the chapter prose before converting it') END;
  SELECT CASE WHEN NEW.kind<>'section' AND EXISTS(
    SELECT 1 FROM content_unit WHERE parent_node_id=OLD.id AND kind='section_body'
  ) THEN RAISE(ABORT,'move or preserve the section prose before converting it') END;
END;

CREATE TRIGGER node_delete_protect
BEFORE DELETE ON structural_node
WHEN EXISTS(SELECT 1 FROM scene_placement WHERE chapter_id=OLD.id)
  OR EXISTS(SELECT 1 FROM structural_node WHERE parent_id=OLD.id)
BEGIN
  SELECT RAISE(ABORT,'outline item has dependents');
END;

CREATE TRIGGER scene_restore_requires_active_chapter
BEFORE UPDATE OF archived ON scene
WHEN OLD.archived=1 AND NEW.archived=0 AND EXISTS(
  SELECT 1 FROM scene_placement placement
  JOIN structural_node node ON node.id=placement.chapter_id
  WHERE placement.scene_id=OLD.id AND node.archived=1
)
BEGIN
  SELECT RAISE(ABORT,'restore the section or chapter before restoring this scene');
END;
