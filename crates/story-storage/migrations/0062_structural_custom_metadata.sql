-- Custom field definitions remain shared. Applicability records allow one
-- typed field to be reused by Book, Section, Chapter and Scene owners.
CREATE TABLE IF NOT EXISTS custom_field_applicability (
  field_id TEXT NOT NULL REFERENCES custom_field_definition(id) ON DELETE CASCADE,
  owner_kind TEXT NOT NULL CHECK(owner_kind IN ('book','section','chapter','scene')),
  PRIMARY KEY(field_id, owner_kind)
);
INSERT OR IGNORE INTO custom_field_applicability(field_id, owner_kind)
SELECT id, 'scene' FROM custom_field_definition;

-- Structural owner values use the same field definitions and typed columns as
-- scene values. The owner identity is stable; triggers validate the tagged
-- identity against the authoritative project, outline and scene records.
CREATE TABLE IF NOT EXISTS custom_field_owner_value (
  owner_kind TEXT NOT NULL CHECK(owner_kind IN ('book','section','chapter','scene')),
  owner_id TEXT NOT NULL,
  field_id TEXT NOT NULL REFERENCES custom_field_definition(id) ON DELETE RESTRICT,
  text_value TEXT,
  integer_value INTEGER,
  decimal_value TEXT,
  boolean_value INTEGER CHECK(boolean_value IS NULL OR boolean_value IN (0,1)),
  entity_ref TEXT,
  entity_refs TEXT,
  CHECK ((text_value IS NOT NULL) + (integer_value IS NOT NULL) +
         (decimal_value IS NOT NULL) + (boolean_value IS NOT NULL) +
         (entity_ref IS NOT NULL) + (entity_refs IS NOT NULL) = 1),
  PRIMARY KEY(owner_kind, owner_id, field_id),
  FOREIGN KEY(field_id, owner_kind)
    REFERENCES custom_field_applicability(field_id, owner_kind) ON DELETE CASCADE
);

CREATE TRIGGER IF NOT EXISTS custom_field_owner_validate_insert
BEFORE INSERT ON custom_field_owner_value
BEGIN
  SELECT CASE WHEN NEW.owner_kind='book' AND NOT EXISTS(
    SELECT 1 FROM project WHERE id=NEW.owner_id
  ) THEN RAISE(ABORT,'custom metadata Book owner does not exist') END;
  SELECT CASE WHEN NEW.owner_kind IN ('section','chapter') AND NOT EXISTS(
    SELECT 1 FROM structural_node
    WHERE id=NEW.owner_id AND kind=NEW.owner_kind
  ) THEN RAISE(ABORT,'custom metadata outline owner does not exist or has the wrong type') END;
  SELECT CASE WHEN NEW.owner_kind='scene' AND NOT EXISTS(
    SELECT 1 FROM scene WHERE id=NEW.owner_id
  ) THEN RAISE(ABORT,'custom metadata Scene owner does not exist') END;
END;

CREATE TRIGGER IF NOT EXISTS custom_field_owner_validate_update
BEFORE UPDATE OF owner_kind, owner_id, field_id ON custom_field_owner_value
BEGIN
  SELECT CASE WHEN NEW.owner_kind='book' AND NOT EXISTS(
    SELECT 1 FROM project WHERE id=NEW.owner_id
  ) THEN RAISE(ABORT,'custom metadata Book owner does not exist') END;
  SELECT CASE WHEN NEW.owner_kind IN ('section','chapter') AND NOT EXISTS(
    SELECT 1 FROM structural_node
    WHERE id=NEW.owner_id AND kind=NEW.owner_kind
  ) THEN RAISE(ABORT,'custom metadata outline owner does not exist or has the wrong type') END;
  SELECT CASE WHEN NEW.owner_kind='scene' AND NOT EXISTS(
    SELECT 1 FROM scene WHERE id=NEW.owner_id
  ) THEN RAISE(ABORT,'custom metadata Scene owner does not exist') END;
END;
