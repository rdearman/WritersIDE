-- Extend the existing mixed outline order so a Scene can own structural
-- items or other Scenes. Each child retains its single position; the new
-- parent reference is mutually exclusive with the existing structural
-- parent reference.
ALTER TABLE structural_node ADD COLUMN parent_scene_id TEXT REFERENCES scene(id);
ALTER TABLE scene_placement ADD COLUMN parent_scene_id TEXT REFERENCES scene(id);

CREATE UNIQUE INDEX structural_node_scene_parent_order
  ON structural_node(parent_scene_id,position)
  WHERE parent_scene_id IS NOT NULL AND archived=0;
CREATE UNIQUE INDEX scene_placement_scene_parent_order
  ON scene_placement(parent_scene_id,position)
  WHERE parent_scene_id IS NOT NULL;

DROP TRIGGER IF EXISTS placement_document_parent_insert;
DROP TRIGGER IF EXISTS placement_document_parent_update;
CREATE TRIGGER placement_document_parent_insert
BEFORE INSERT ON scene_placement
BEGIN
  SELECT CASE WHEN NEW.chapter_id IS NOT NULL AND NEW.parent_scene_id IS NOT NULL
    THEN RAISE(ABORT,'outline item may have only one parent') END;
  SELECT CASE WHEN NEW.chapter_id IS NOT NULL AND NOT EXISTS(
      SELECT 1 FROM structural_node WHERE id=NEW.chapter_id AND archived=0
    ) THEN RAISE(ABORT,'scene destination must be an active outline item') END;
  SELECT CASE WHEN NEW.parent_scene_id IS NOT NULL AND NOT EXISTS(
      SELECT 1 FROM scene WHERE id=NEW.parent_scene_id AND archived=0
    ) THEN RAISE(ABORT,'scene destination must be an active Scene') END;
  SELECT CASE WHEN NEW.parent_scene_id=NEW.scene_id
    THEN RAISE(ABORT,'a Scene cannot contain itself') END;
END;
CREATE TRIGGER placement_document_parent_update
BEFORE UPDATE OF chapter_id,parent_scene_id ON scene_placement
BEGIN
  SELECT CASE WHEN NEW.chapter_id IS NOT NULL AND NEW.parent_scene_id IS NOT NULL
    THEN RAISE(ABORT,'outline item may have only one parent') END;
  SELECT CASE WHEN NEW.chapter_id IS NOT NULL AND NOT EXISTS(
      SELECT 1 FROM structural_node WHERE id=NEW.chapter_id AND archived=0
    ) THEN RAISE(ABORT,'scene destination must be an active outline item') END;
  SELECT CASE WHEN NEW.parent_scene_id IS NOT NULL AND NOT EXISTS(
      SELECT 1 FROM scene WHERE id=NEW.parent_scene_id AND archived=0
    ) THEN RAISE(ABORT,'scene destination must be an active Scene') END;
  SELECT CASE WHEN NEW.parent_scene_id=NEW.scene_id
    THEN RAISE(ABORT,'a Scene cannot contain itself') END;
END;

DROP TRIGGER IF EXISTS structural_parent_kind_insert;
DROP TRIGGER IF EXISTS structural_parent_kind_update;
CREATE TRIGGER structural_parent_scene_insert
BEFORE INSERT ON structural_node
BEGIN
  SELECT CASE WHEN NEW.parent_id IS NOT NULL AND NEW.parent_scene_id IS NOT NULL
    THEN RAISE(ABORT,'outline item may have only one parent') END;
  SELECT CASE WHEN NEW.parent_scene_id IS NOT NULL AND NOT EXISTS(
      SELECT 1 FROM scene WHERE id=NEW.parent_scene_id AND archived=0
    ) THEN RAISE(ABORT,'outline destination must be an active Scene') END;
END;
CREATE TRIGGER structural_parent_scene_update
BEFORE UPDATE OF parent_id,parent_scene_id ON structural_node
BEGIN
  SELECT CASE WHEN NEW.parent_id IS NOT NULL AND NEW.parent_scene_id IS NOT NULL
    THEN RAISE(ABORT,'outline item may have only one parent') END;
  SELECT CASE WHEN NEW.parent_scene_id IS NOT NULL AND NOT EXISTS(
      SELECT 1 FROM scene WHERE id=NEW.parent_scene_id AND archived=0
    ) THEN RAISE(ABORT,'outline destination must be an active Scene') END;
END;
CREATE TRIGGER structural_parent_cycle_insert
BEFORE INSERT ON structural_node
WHEN NEW.parent_id IS NOT NULL OR NEW.parent_scene_id IS NOT NULL
BEGIN
  SELECT CASE WHEN EXISTS(
    WITH RECURSIVE ancestors(kind,id) AS (
      SELECT 'node',NEW.parent_id WHERE NEW.parent_id IS NOT NULL
      UNION SELECT 'scene',NEW.parent_scene_id WHERE NEW.parent_scene_id IS NOT NULL
      UNION SELECT 'node',node.parent_id FROM structural_node node
        JOIN ancestors a ON a.kind='node' AND a.id=node.id WHERE node.parent_id IS NOT NULL
      UNION SELECT 'scene',node.parent_scene_id FROM structural_node node
        JOIN ancestors a ON a.kind='node' AND a.id=node.id WHERE node.parent_scene_id IS NOT NULL
      UNION SELECT 'node',placement.chapter_id FROM scene_placement placement
        JOIN ancestors a ON a.kind='scene' AND a.id=placement.scene_id
        WHERE placement.chapter_id IS NOT NULL
      UNION SELECT 'scene',placement.parent_scene_id FROM scene_placement placement
        JOIN ancestors a ON a.kind='scene' AND a.id=placement.scene_id
        WHERE placement.parent_scene_id IS NOT NULL
    ) SELECT 1 FROM ancestors WHERE kind='node' AND id=NEW.id
  ) THEN RAISE(ABORT,'outline placement would create a cycle') END;
END;
CREATE TRIGGER structural_parent_cycle_update
BEFORE UPDATE OF parent_id,parent_scene_id ON structural_node
WHEN NEW.parent_id IS NOT NULL OR NEW.parent_scene_id IS NOT NULL
BEGIN
  SELECT CASE WHEN EXISTS(
    WITH RECURSIVE ancestors(kind,id) AS (
      SELECT 'node',NEW.parent_id WHERE NEW.parent_id IS NOT NULL
      UNION SELECT 'scene',NEW.parent_scene_id WHERE NEW.parent_scene_id IS NOT NULL
      UNION SELECT 'node',node.parent_id FROM structural_node node
        JOIN ancestors a ON a.kind='node' AND a.id=node.id WHERE node.parent_id IS NOT NULL
      UNION SELECT 'scene',node.parent_scene_id FROM structural_node node
        JOIN ancestors a ON a.kind='node' AND a.id=node.id WHERE node.parent_scene_id IS NOT NULL
      UNION SELECT 'node',placement.chapter_id FROM scene_placement placement
        JOIN ancestors a ON a.kind='scene' AND a.id=placement.scene_id
        WHERE placement.chapter_id IS NOT NULL
      UNION SELECT 'scene',placement.parent_scene_id FROM scene_placement placement
        JOIN ancestors a ON a.kind='scene' AND a.id=placement.scene_id
        WHERE placement.parent_scene_id IS NOT NULL
    ) SELECT 1 FROM ancestors WHERE kind='node' AND id=NEW.id
  ) THEN RAISE(ABORT,'outline placement would create a cycle') END;
END;

DROP TRIGGER IF EXISTS scene_placement_active_order_insert;
DROP TRIGGER IF EXISTS scene_placement_active_order_update;
CREATE TRIGGER scene_placement_active_order_insert
BEFORE INSERT ON scene_placement
WHEN (SELECT archived FROM scene WHERE id=NEW.scene_id)=0
BEGIN
  SELECT CASE WHEN EXISTS(
    SELECT 1 FROM scene_placement other JOIN scene s ON s.id=other.scene_id
    WHERE s.archived=0 AND other.scene_id<>NEW.scene_id
      AND other.position=NEW.position
      AND ((other.chapter_id=NEW.chapter_id AND other.parent_scene_id IS NULL
            AND NEW.parent_scene_id IS NULL)
        OR (other.parent_scene_id=NEW.parent_scene_id AND other.chapter_id IS NULL
            AND NEW.chapter_id IS NULL))
  ) THEN RAISE(ABORT,'active scenes must have unique sibling positions') END;
  SELECT CASE WHEN EXISTS(
    SELECT 1 FROM structural_node node
    WHERE node.archived=0 AND node.position=NEW.position
      AND ((node.parent_id=NEW.chapter_id AND node.parent_scene_id IS NULL
            AND NEW.parent_scene_id IS NULL)
        OR (node.parent_scene_id=NEW.parent_scene_id AND node.parent_id IS NULL
            AND NEW.chapter_id IS NULL))
  ) THEN RAISE(ABORT,'active outline items must have unique sibling positions') END;
END;
CREATE TRIGGER scene_placement_active_order_update
BEFORE UPDATE OF chapter_id,parent_scene_id,position ON scene_placement
WHEN (SELECT archived FROM scene WHERE id=NEW.scene_id)=0
BEGIN
  SELECT CASE WHEN EXISTS(
    SELECT 1 FROM scene_placement other JOIN scene s ON s.id=other.scene_id
    WHERE s.archived=0 AND other.scene_id<>NEW.scene_id
      AND other.position=NEW.position
      AND ((other.chapter_id=NEW.chapter_id AND other.parent_scene_id IS NULL
            AND NEW.parent_scene_id IS NULL)
        OR (other.parent_scene_id=NEW.parent_scene_id AND other.chapter_id IS NULL
            AND NEW.chapter_id IS NULL))
  ) THEN RAISE(ABORT,'active scenes must have unique sibling positions') END;
  SELECT CASE WHEN EXISTS(
    SELECT 1 FROM structural_node node
    WHERE node.archived=0 AND node.position=NEW.position
      AND ((node.parent_id=NEW.chapter_id AND node.parent_scene_id IS NULL
            AND NEW.parent_scene_id IS NULL)
        OR (node.parent_scene_id=NEW.parent_scene_id AND node.parent_id IS NULL
            AND NEW.chapter_id IS NULL))
  ) THEN RAISE(ABORT,'active outline items must have unique sibling positions') END;
END;
CREATE TRIGGER scene_parent_cycle_insert
BEFORE INSERT ON scene_placement
WHEN NEW.parent_scene_id IS NOT NULL OR NEW.chapter_id IS NOT NULL
BEGIN
  SELECT CASE WHEN EXISTS(
    WITH RECURSIVE ancestors(kind,id) AS (
      SELECT 'node',NEW.chapter_id WHERE NEW.chapter_id IS NOT NULL
      UNION SELECT 'scene',NEW.parent_scene_id WHERE NEW.parent_scene_id IS NOT NULL
      UNION SELECT 'node',node.parent_id FROM structural_node node
        JOIN ancestors a ON a.kind='node' AND a.id=node.id WHERE node.parent_id IS NOT NULL
      UNION SELECT 'scene',node.parent_scene_id FROM structural_node node
        JOIN ancestors a ON a.kind='node' AND a.id=node.id WHERE node.parent_scene_id IS NOT NULL
      UNION SELECT 'node',placement.chapter_id FROM scene_placement placement
        JOIN ancestors a ON a.kind='scene' AND a.id=placement.scene_id
        WHERE placement.chapter_id IS NOT NULL
      UNION SELECT 'scene',placement.parent_scene_id FROM scene_placement placement
        JOIN ancestors a ON a.kind='scene' AND a.id=placement.scene_id
        WHERE placement.parent_scene_id IS NOT NULL
    ) SELECT 1 FROM ancestors WHERE kind='scene' AND id=NEW.scene_id
  ) THEN RAISE(ABORT,'outline placement would create a cycle') END;
END;
CREATE TRIGGER scene_parent_cycle_update
BEFORE UPDATE OF chapter_id,parent_scene_id ON scene_placement
WHEN NEW.parent_scene_id IS NOT NULL OR NEW.chapter_id IS NOT NULL
BEGIN
  SELECT CASE WHEN EXISTS(
    WITH RECURSIVE ancestors(kind,id) AS (
      SELECT 'node',NEW.chapter_id WHERE NEW.chapter_id IS NOT NULL
      UNION SELECT 'scene',NEW.parent_scene_id WHERE NEW.parent_scene_id IS NOT NULL
      UNION SELECT 'node',node.parent_id FROM structural_node node
        JOIN ancestors a ON a.kind='node' AND a.id=node.id WHERE node.parent_id IS NOT NULL
      UNION SELECT 'scene',node.parent_scene_id FROM structural_node node
        JOIN ancestors a ON a.kind='node' AND a.id=node.id WHERE node.parent_scene_id IS NOT NULL
      UNION SELECT 'node',placement.chapter_id FROM scene_placement placement
        JOIN ancestors a ON a.kind='scene' AND a.id=placement.scene_id
        WHERE placement.chapter_id IS NOT NULL
      UNION SELECT 'scene',placement.parent_scene_id FROM scene_placement placement
        JOIN ancestors a ON a.kind='scene' AND a.id=placement.scene_id
        WHERE placement.parent_scene_id IS NOT NULL
    ) SELECT 1 FROM ancestors WHERE kind='scene' AND id=NEW.scene_id
  ) THEN RAISE(ABORT,'outline placement would create a cycle') END;
END;

DROP TRIGGER IF EXISTS structural_outline_active_order_insert;
DROP TRIGGER IF EXISTS structural_outline_active_order_update;
CREATE TRIGGER structural_outline_active_order_insert
BEFORE INSERT ON structural_node
WHEN NEW.archived=0
BEGIN
  SELECT CASE WHEN EXISTS(
    SELECT 1 FROM scene_placement p JOIN scene s ON s.id=p.scene_id
    WHERE s.archived=0 AND p.position=NEW.position
      AND ((p.chapter_id=NEW.parent_id AND p.parent_scene_id IS NULL
            AND NEW.parent_scene_id IS NULL)
        OR (p.parent_scene_id=NEW.parent_scene_id AND p.chapter_id IS NULL
            AND NEW.parent_id IS NULL))
  ) THEN RAISE(ABORT,'active outline items must have unique sibling positions') END;
END;
CREATE TRIGGER structural_outline_active_order_update
BEFORE UPDATE OF parent_id,parent_scene_id,position,archived ON structural_node
WHEN NEW.archived=0
BEGIN
  SELECT CASE WHEN EXISTS(
    SELECT 1 FROM scene_placement p JOIN scene s ON s.id=p.scene_id
    WHERE s.archived=0 AND p.position=NEW.position
      AND ((p.chapter_id=NEW.parent_id AND p.parent_scene_id IS NULL
            AND NEW.parent_scene_id IS NULL)
        OR (p.parent_scene_id=NEW.parent_scene_id AND p.chapter_id IS NULL
            AND NEW.parent_id IS NULL))
  ) THEN RAISE(ABORT,'active outline items must have unique sibling positions') END;
END;

DROP TRIGGER IF EXISTS scene_placement_restore_order;
CREATE TRIGGER scene_placement_restore_order
BEFORE UPDATE OF archived ON scene
WHEN OLD.archived=1 AND NEW.archived=0
BEGIN
  SELECT CASE WHEN EXISTS(
    SELECT 1 FROM scene_placement p WHERE p.scene_id=NEW.id AND (
      EXISTS(SELECT 1 FROM scene_placement other JOIN scene s ON s.id=other.scene_id
        WHERE s.archived=0 AND other.scene_id<>NEW.id AND other.position=p.position
          AND ((other.chapter_id=p.chapter_id AND other.parent_scene_id IS NULL
                AND p.parent_scene_id IS NULL)
            OR (other.parent_scene_id=p.parent_scene_id AND other.chapter_id IS NULL
                AND p.chapter_id IS NULL)))
      OR EXISTS(SELECT 1 FROM structural_node n
        WHERE n.archived=0 AND n.position=p.position
          AND ((n.parent_id=p.chapter_id AND n.parent_scene_id IS NULL
                AND p.parent_scene_id IS NULL)
            OR (n.parent_scene_id=p.parent_scene_id AND n.parent_id IS NULL
                AND p.chapter_id IS NULL)))
    )
  ) THEN RAISE(ABORT,'restore the scene after resolving its occupied outline position') END;
END;

DROP TRIGGER IF EXISTS structural_node_archive_requires_empty;
CREATE TRIGGER structural_node_archive_requires_empty
BEFORE UPDATE OF archived ON structural_node
WHEN OLD.archived=0 AND NEW.archived=1
BEGIN
  SELECT CASE WHEN EXISTS(
    WITH RECURSIVE descendants(kind,id) AS (
      SELECT 'node',OLD.id
      UNION
      SELECT 'node',child.id FROM structural_node child JOIN descendants d
        ON (d.kind='node' AND child.parent_id=d.id)
        OR (d.kind='scene' AND child.parent_scene_id=d.id)
        WHERE child.archived=0
      UNION
      SELECT 'scene',placement.scene_id FROM scene_placement placement
        JOIN scene parent ON parent.id=placement.scene_id
        JOIN descendants d ON (d.kind='node' AND placement.chapter_id=d.id)
          OR (d.kind='scene' AND placement.parent_scene_id=d.id)
        WHERE parent.archived=0
    ) SELECT 1 FROM descendants WHERE NOT(kind='node' AND id=OLD.id)
  ) OR EXISTS(SELECT 1 FROM content_unit unit WHERE unit.parent_node_id=OLD.id AND unit.archived=0)
  THEN RAISE(ABORT,'move or remove dependent content before removing this outline item') END;
END;

CREATE TRIGGER scene_archive_requires_empty
BEFORE UPDATE OF archived ON scene
WHEN OLD.archived=0 AND NEW.archived=1
BEGIN
  SELECT CASE WHEN EXISTS(
    SELECT 1 FROM structural_node child WHERE child.parent_scene_id=OLD.id AND child.archived=0
    UNION ALL
    SELECT 1 FROM scene_placement child JOIN scene ON scene.id=child.scene_id
      WHERE child.parent_scene_id=OLD.id AND scene.archived=0
  ) THEN RAISE(ABORT,'move or remove child outline items before removing this Scene') END;
END;

DROP TRIGGER IF EXISTS node_delete_protect;
CREATE TRIGGER node_delete_protect
BEFORE DELETE ON structural_node
WHEN EXISTS(SELECT 1 FROM scene_placement WHERE chapter_id=OLD.id)
  OR EXISTS(SELECT 1 FROM structural_node WHERE parent_id=OLD.id)
BEGIN
  SELECT RAISE(ABORT,'outline item has dependents');
END;

DROP TRIGGER IF EXISTS scene_restore_requires_active_chapter;
CREATE TRIGGER scene_restore_requires_active_chapter
BEFORE UPDATE OF archived ON scene
WHEN OLD.archived=1 AND NEW.archived=0 AND EXISTS(
  SELECT 1 FROM scene_placement p
  LEFT JOIN structural_node n ON n.id=p.chapter_id
  LEFT JOIN scene parent ON parent.id=p.parent_scene_id
  WHERE p.scene_id=OLD.id AND ((n.id IS NOT NULL AND n.archived=1)
    OR (parent.id IS NOT NULL AND parent.archived=1))
)
BEGIN
  SELECT RAISE(ABORT,'restore the parent outline item before restoring this Scene');
END;
