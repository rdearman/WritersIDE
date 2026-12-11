DROP TRIGGER IF EXISTS placement_chapter_insert;
DROP TRIGGER IF EXISTS placement_chapter_update;
DROP TRIGGER IF EXISTS placement_document_parent_insert;
DROP TRIGGER IF EXISTS placement_document_parent_update;

CREATE TRIGGER placement_document_parent_insert
BEFORE INSERT ON scene_placement
BEGIN
  SELECT CASE
    WHEN (SELECT kind FROM structural_node WHERE id=NEW.chapter_id)
      NOT IN ('section','chapter')
    THEN RAISE(ABORT,'scene destination must be a section or chapter')
  END;
END;

CREATE TRIGGER placement_document_parent_update
BEFORE UPDATE OF chapter_id ON scene_placement
BEGIN
  SELECT CASE
    WHEN (SELECT kind FROM structural_node WHERE id=NEW.chapter_id)
      NOT IN ('section','chapter')
    THEN RAISE(ABORT,'scene destination must be a section or chapter')
  END;
END;
