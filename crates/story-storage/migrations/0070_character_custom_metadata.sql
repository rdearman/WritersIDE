-- Extend the existing typed owner metadata store to character entities.
-- Rebuild only the two tagged-owner tables; copy every existing definition
-- scope and value unchanged before discarding the old constrained tables.
DROP TRIGGER IF EXISTS custom_field_owner_validate_insert;
DROP TRIGGER IF EXISTS custom_field_owner_validate_update;

ALTER TABLE custom_field_owner_value RENAME TO custom_field_owner_value_v69;
ALTER TABLE custom_field_applicability RENAME TO custom_field_applicability_v69;

CREATE TABLE custom_field_applicability (
  field_id TEXT NOT NULL REFERENCES custom_field_definition(id) ON DELETE CASCADE,
  owner_kind TEXT NOT NULL CHECK(owner_kind IN ('book','section','chapter','scene','character')),
  PRIMARY KEY(field_id, owner_kind)
);

INSERT INTO custom_field_applicability(field_id, owner_kind)
SELECT field_id, owner_kind FROM custom_field_applicability_v69;

CREATE TABLE custom_field_owner_value (
  owner_kind TEXT NOT NULL CHECK(owner_kind IN ('book','section','chapter','scene','character')),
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

INSERT INTO custom_field_owner_value(
  owner_kind,owner_id,field_id,text_value,integer_value,decimal_value,
  boolean_value,entity_ref,entity_refs
)
SELECT owner_kind,owner_id,field_id,text_value,integer_value,decimal_value,
       boolean_value,entity_ref,entity_refs
FROM custom_field_owner_value_v69;

DROP TABLE custom_field_owner_value_v69;
DROP TABLE custom_field_applicability_v69;

CREATE TRIGGER custom_field_owner_validate_insert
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
  SELECT CASE WHEN NEW.owner_kind='character' AND NOT EXISTS(
    SELECT 1 FROM character WHERE id=NEW.owner_id
  ) THEN RAISE(ABORT,'custom metadata Character owner does not exist') END;
END;

CREATE TRIGGER custom_field_owner_validate_update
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
  SELECT CASE WHEN NEW.owner_kind='character' AND NOT EXISTS(
    SELECT 1 FROM character WHERE id=NEW.owner_id
  ) THEN RAISE(ABORT,'custom metadata Character owner does not exist') END;
END;
