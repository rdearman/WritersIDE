CREATE TABLE archived_custom_field(
  field_id TEXT PRIMARY KEY REFERENCES custom_field_definition(id) ON DELETE CASCADE
);
CREATE TABLE archived_custom_field_scene(
  field_id TEXT NOT NULL REFERENCES archived_custom_field(field_id) ON DELETE CASCADE,
  scene_id TEXT NOT NULL REFERENCES scene(id) ON DELETE CASCADE,
  PRIMARY KEY(field_id, scene_id)
);

DROP TRIGGER project_search_scene_update;
DROP TRIGGER project_search_scene_text_update;
DROP TRIGGER project_search_custom_field_insert;
DROP TRIGGER project_search_custom_field_update;
DROP TRIGGER project_search_custom_field_delete;

CREATE TRIGGER project_search_scene_update AFTER UPDATE OF title,synopsis,purpose,goal,outcome,status ON scene BEGIN
  UPDATE project_search_content SET title=NEW.title,content=NEW.synopsis||' '||NEW.purpose||' '||NEW.goal||' '||NEW.outcome||' '||NEW.status||' '||COALESCE((SELECT content FROM scene_search_content WHERE scene_id=NEW.id),'')||' '||COALESCE((SELECT group_concat(COALESCE(v.text_value,CAST(v.integer_value AS TEXT),v.decimal_value,CAST(v.boolean_value AS TEXT),v.entity_ref),' ') FROM custom_field_value v WHERE v.scene_id=NEW.id AND NOT EXISTS(SELECT 1 FROM archived_custom_field a WHERE a.field_id=v.field_id)),'') WHERE entity_kind='scene' AND entity_id=NEW.id;
END;
CREATE TRIGGER project_search_scene_text_update AFTER UPDATE OF content ON scene_search_content BEGIN
  UPDATE project_search_content SET content=(SELECT synopsis||' '||purpose||' '||goal||' '||outcome||' '||status||' '||NEW.content||' '||COALESCE((SELECT group_concat(COALESCE(v.text_value,CAST(v.integer_value AS TEXT),v.decimal_value,CAST(v.boolean_value AS TEXT),v.entity_ref),' ') FROM custom_field_value v WHERE v.scene_id=NEW.scene_id AND NOT EXISTS(SELECT 1 FROM archived_custom_field a WHERE a.field_id=v.field_id)),'') FROM scene WHERE id=NEW.scene_id) WHERE entity_kind='scene' AND entity_id=NEW.scene_id;
END;
CREATE TRIGGER project_search_custom_field_insert AFTER INSERT ON custom_field_value BEGIN
  UPDATE project_search_content SET content=(SELECT s.synopsis||' '||s.purpose||' '||s.goal||' '||s.outcome||' '||s.status||' '||COALESCE(sc.content,'')||' '||COALESCE((SELECT group_concat(COALESCE(v.text_value,CAST(v.integer_value AS TEXT),v.decimal_value,CAST(v.boolean_value AS TEXT),v.entity_ref),' ') FROM custom_field_value v WHERE v.scene_id=s.id AND NOT EXISTS(SELECT 1 FROM archived_custom_field a WHERE a.field_id=v.field_id)),'') FROM scene s LEFT JOIN scene_search_content sc ON sc.scene_id=s.id WHERE s.id=NEW.scene_id) WHERE entity_kind='scene' AND entity_id=NEW.scene_id;
END;
CREATE TRIGGER project_search_custom_field_update AFTER UPDATE ON custom_field_value BEGIN
  UPDATE project_search_content SET content=(SELECT s.synopsis||' '||s.purpose||' '||s.goal||' '||s.outcome||' '||s.status||' '||COALESCE(sc.content,'')||' '||COALESCE((SELECT group_concat(COALESCE(v.text_value,CAST(v.integer_value AS TEXT),v.decimal_value,CAST(v.boolean_value AS TEXT),v.entity_ref),' ') FROM custom_field_value v WHERE v.scene_id=s.id AND NOT EXISTS(SELECT 1 FROM archived_custom_field a WHERE a.field_id=v.field_id)),'') FROM scene s LEFT JOIN scene_search_content sc ON sc.scene_id=s.id WHERE s.id=project_search_content.entity_id) WHERE entity_kind='scene' AND (entity_id=NEW.scene_id OR entity_id=OLD.scene_id);
END;
CREATE TRIGGER project_search_custom_field_delete AFTER DELETE ON custom_field_value BEGIN
  UPDATE project_search_content SET content=(SELECT s.synopsis||' '||s.purpose||' '||s.goal||' '||s.outcome||' '||s.status||' '||COALESCE(sc.content,'')||' '||COALESCE((SELECT group_concat(COALESCE(v.text_value,CAST(v.integer_value AS TEXT),v.decimal_value,CAST(v.boolean_value AS TEXT),v.entity_ref),' ') FROM custom_field_value v WHERE v.scene_id=s.id AND NOT EXISTS(SELECT 1 FROM archived_custom_field a WHERE a.field_id=v.field_id)),'') FROM scene s LEFT JOIN scene_search_content sc ON sc.scene_id=s.id WHERE s.id=OLD.scene_id) WHERE entity_kind='scene' AND entity_id=OLD.scene_id;
END;
CREATE TRIGGER project_search_custom_field_archive AFTER INSERT ON archived_custom_field BEGIN
  UPDATE project_search_content SET content=(SELECT s.synopsis||' '||s.purpose||' '||s.goal||' '||s.outcome||' '||s.status||' '||COALESCE(sc.content,'')||' '||COALESCE((SELECT group_concat(COALESCE(v.text_value,CAST(v.integer_value AS TEXT),v.decimal_value,CAST(v.boolean_value AS TEXT),v.entity_ref),' ') FROM custom_field_value v WHERE v.scene_id=s.id AND NOT EXISTS(SELECT 1 FROM archived_custom_field a WHERE a.field_id=v.field_id)),'') FROM scene s LEFT JOIN scene_search_content sc ON sc.scene_id=s.id WHERE s.id=project_search_content.entity_id) WHERE entity_kind='scene' AND entity_id IN(SELECT scene_id FROM custom_field_value WHERE field_id=NEW.field_id);
END;
CREATE TRIGGER project_search_custom_field_restore AFTER DELETE ON archived_custom_field BEGIN
  UPDATE project_search_content SET content=(SELECT s.synopsis||' '||s.purpose||' '||s.goal||' '||s.outcome||' '||s.status||' '||COALESCE(sc.content,'')||' '||COALESCE((SELECT group_concat(COALESCE(v.text_value,CAST(v.integer_value AS TEXT),v.decimal_value,CAST(v.boolean_value AS TEXT),v.entity_ref),' ') FROM custom_field_value v WHERE v.scene_id=s.id AND NOT EXISTS(SELECT 1 FROM archived_custom_field a WHERE a.field_id=v.field_id)),'') FROM scene s LEFT JOIN scene_search_content sc ON sc.scene_id=s.id WHERE s.id=project_search_content.entity_id) WHERE entity_kind='scene' AND entity_id IN(SELECT scene_id FROM custom_field_value WHERE field_id=OLD.field_id);
END;
