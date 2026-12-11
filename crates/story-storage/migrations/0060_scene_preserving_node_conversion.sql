-- Sections and Chapters are both valid scene containers in the approved
-- hierarchy. Remove the original Chapter-only conversion guard and retain a
-- guard only for node types that cannot own scene placements.
DROP TRIGGER IF EXISTS node_kind_protect;
CREATE TRIGGER node_kind_protect
BEFORE UPDATE OF kind ON structural_node
WHEN OLD.kind='chapter'
  AND NEW.kind NOT IN ('chapter','section')
  AND EXISTS(SELECT 1 FROM scene_placement WHERE chapter_id=OLD.id)
BEGIN
  SELECT RAISE(ABORT,'move scenes before converting this item to an incompatible type');
END;

DROP TRIGGER IF EXISTS structural_node_kind_conversion_guard;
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
