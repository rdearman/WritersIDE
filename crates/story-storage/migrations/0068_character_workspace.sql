ALTER TABLE character ADD COLUMN role TEXT NOT NULL DEFAULT 'supporting'
  CHECK(role IN ('major','supporting','walk_on'));
ALTER TABLE character ADD COLUMN public_mask TEXT NOT NULL DEFAULT '';
ALTER TABLE character ADD COLUMN vulnerability TEXT NOT NULL DEFAULT '';
ALTER TABLE character ADD COLUMN moral_boundary TEXT NOT NULL DEFAULT '';
ALTER TABLE character ADD COLUMN notes TEXT NOT NULL DEFAULT '';
ALTER TABLE character ADD COLUMN primary_plotline_id TEXT REFERENCES plotline(id) ON DELETE SET NULL;

CREATE TABLE character_relationship (
  source_character_id TEXT NOT NULL REFERENCES character(id) ON DELETE CASCADE,
  target_character_id TEXT NOT NULL REFERENCES character(id) ON DELETE CASCADE,
  public_relationship TEXT NOT NULL DEFAULT '',
  private_attitude TEXT NOT NULL DEFAULT '',
  hidden_agenda TEXT NOT NULL DEFAULT '',
  leverage TEXT NOT NULL DEFAULT '',
  trust INTEGER CHECK(trust IS NULL OR trust BETWEEN -100 AND 100),
  notes TEXT NOT NULL DEFAULT '',
  updated_at TEXT NOT NULL,
  PRIMARY KEY(source_character_id,target_character_id),
  CHECK(source_character_id <> target_character_id)
);
CREATE INDEX character_relationship_target ON character_relationship(target_character_id,source_character_id);

-- A scene converted to a structural Chapter retains its stable identity in
-- both history tables while the scene row is archived. Its manuscript file
-- becomes the Chapter's direct prose document until a reverse conversion.
DROP TRIGGER content_unit_kind_insert;
CREATE TRIGGER content_unit_kind_insert BEFORE INSERT ON content_unit BEGIN
  SELECT CASE WHEN EXISTS(SELECT 1 FROM scene WHERE id=NEW.id AND archived=0)
    THEN RAISE(ABORT,'content unit ID is already used by an active scene') END;
  SELECT CASE WHEN NEW.kind='chapter_body' AND NOT EXISTS(
    SELECT 1 FROM structural_node WHERE id=NEW.parent_node_id AND kind='chapter')
    THEN RAISE(ABORT,'chapter body must belong to a chapter') END;
  SELECT CASE WHEN NEW.kind='section_body' AND NOT EXISTS(
    SELECT 1 FROM structural_node WHERE id=NEW.parent_node_id AND kind='section')
    THEN RAISE(ABORT,'section body must belong to a section') END;
END;
CREATE TRIGGER converted_scene_content_sync
AFTER UPDATE OF relative_path,sha256,byte_length,generation ON content_unit
WHEN EXISTS(SELECT 1 FROM scene WHERE id=NEW.id AND archived=1)
BEGIN
  UPDATE scene_content SET relative_path=NEW.relative_path,sha256=NEW.sha256,
    byte_length=NEW.byte_length,generation=NEW.generation WHERE scene_id=NEW.id;
END;
