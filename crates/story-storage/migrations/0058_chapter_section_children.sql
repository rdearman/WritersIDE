DROP TRIGGER IF EXISTS structural_parent_kind_insert;
DROP TRIGGER IF EXISTS structural_parent_kind_update;

CREATE TRIGGER structural_parent_kind_insert
BEFORE INSERT ON structural_node
WHEN NEW.parent_id IS NOT NULL
BEGIN
  SELECT CASE
    WHEN (SELECT kind FROM structural_node WHERE id=NEW.parent_id)='chapter'
      AND NEW.kind<>'section'
    THEN RAISE(ABORT,'a chapter may contain sections but not chapters')
  END;
END;

CREATE TRIGGER structural_parent_kind_update
BEFORE UPDATE OF parent_id,kind ON structural_node
WHEN NEW.parent_id IS NOT NULL
BEGIN
  SELECT CASE
    WHEN (SELECT kind FROM structural_node WHERE id=NEW.parent_id)='chapter'
      AND NEW.kind<>'section'
    THEN RAISE(ABORT,'a chapter may contain sections but not chapters')
  END;
END;

DROP TRIGGER IF EXISTS structural_node_kind_conversion_guard;
CREATE TRIGGER structural_node_kind_conversion_guard
BEFORE UPDATE OF kind ON structural_node
WHEN NEW.kind<>OLD.kind
BEGIN
  SELECT CASE WHEN NEW.kind='chapter' AND EXISTS(
    SELECT 1 FROM structural_node WHERE parent_id=OLD.id AND kind<>'section'
  ) THEN RAISE(ABORT,'a chapter cannot contain these child document types') END;
  SELECT CASE WHEN NEW.kind<>'chapter' AND EXISTS(
    SELECT 1 FROM scene_placement WHERE chapter_id=OLD.id
  ) THEN RAISE(ABORT,'move or unplace the chapter scenes before converting it') END;
  SELECT CASE WHEN NEW.kind<>'chapter' AND EXISTS(
    SELECT 1 FROM content_unit WHERE parent_node_id=OLD.id AND kind='chapter_body'
  ) THEN RAISE(ABORT,'move or preserve the chapter prose before converting it') END;
  SELECT CASE WHEN NEW.kind<>'section' AND EXISTS(
    SELECT 1 FROM content_unit WHERE parent_node_id=OLD.id AND kind='section_body'
  ) THEN RAISE(ABORT,'move or preserve the section prose before converting it') END;
END;
