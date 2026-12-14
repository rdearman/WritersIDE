-- Outline item type describes the item; it no longer limits which structural
-- child types may be placed beneath it. Scene placement already has its own
-- stable identity and remains a separate document record.
DROP TRIGGER IF EXISTS structural_parent_kind_insert;
DROP TRIGGER IF EXISTS structural_parent_kind_update;

DROP TRIGGER IF EXISTS placement_document_parent_insert;
DROP TRIGGER IF EXISTS placement_document_parent_update;
CREATE TRIGGER placement_document_parent_insert
BEFORE INSERT ON scene_placement
WHEN NEW.chapter_id IS NOT NULL
BEGIN
  SELECT CASE
    WHEN NOT EXISTS(
      SELECT 1 FROM structural_node node
      WHERE node.id=NEW.chapter_id AND node.archived=0
    ) THEN RAISE(ABORT,'scene destination must be an active outline item')
  END;
END;
CREATE TRIGGER placement_document_parent_update
BEFORE UPDATE OF chapter_id ON scene_placement
WHEN NEW.chapter_id IS NOT NULL
BEGIN
  SELECT CASE
    WHEN NOT EXISTS(
      SELECT 1 FROM structural_node node
      WHERE node.id=NEW.chapter_id AND node.archived=0
    ) THEN RAISE(ABORT,'scene destination must be an active outline item')
  END;
END;

-- Changing a container's type must not orphan its children or placed scenes.
-- Own prose remains guarded because its content-unit kind is still a semantic
-- SectionBody/ChapterBody identity that the author must resolve explicitly.
DROP TRIGGER IF EXISTS node_kind_protect;
DROP TRIGGER IF EXISTS structural_node_kind_conversion_guard;
CREATE TRIGGER structural_node_kind_conversion_guard
BEFORE UPDATE OF kind ON structural_node
WHEN NEW.kind<>OLD.kind
BEGIN
  SELECT CASE WHEN NEW.kind<>'chapter' AND EXISTS(
    SELECT 1 FROM content_unit WHERE parent_node_id=OLD.id AND kind='chapter_body'
  ) THEN RAISE(ABORT,'move or preserve the chapter prose before converting it') END;
  SELECT CASE WHEN NEW.kind<>'section' AND EXISTS(
    SELECT 1 FROM content_unit WHERE parent_node_id=OLD.id AND kind='section_body'
  ) THEN RAISE(ABORT,'move or preserve the section prose before converting it') END;
END;
