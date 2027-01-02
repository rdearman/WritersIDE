//! Character records, dossier metadata snapshots, and directional relationships.

use super::{
    Character, CharacterCustomMetadataSnapshot, CharacterId, CharacterRelationship,
    CharacterSummary, ObservedTransaction, PlotlineId, ProjectStore, Result, StorageError,
    insert_custom_field_owner_defaults, load_character, load_character_custom_metadata, now,
};
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use std::collections::BTreeSet;
use uuid::Uuid;

impl ProjectStore {
    pub fn add_character(&mut self, id: CharacterId, name: &str) -> Result<()> {
        let name = name.trim();
        if name.is_empty() {
            return Err(StorageError::Invalid(
                "character name cannot be empty".into(),
            ));
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO character(id,name,preferred_name) VALUES(?1,?2,?2)",
            params![id.to_string(), name],
        )?;
        insert_custom_field_owner_defaults(&tx, &id.to_string(), "character")?;
        tx.commit()?;
        Ok(())
    }
    /// Insert a complete validated Character record through one storage
    /// transaction. This is an application-service building block for
    /// externally proposed character creation; callers never receive SQL or
    /// a database handle.
    pub fn add_character_record(&mut self, character: &Character) -> Result<()> {
        self.add_character_records(std::slice::from_ref(character))
    }

    /// Insert a bounded caller-provided group of complete Character records
    /// atomically. A duplicate ID or invalid member leaves the whole group
    /// unapplied. Callers must still validate project identity and author
    /// consent in the application layer.
    pub fn add_character_records(&mut self, characters: &[Character]) -> Result<()> {
        if characters.is_empty() || characters.len() > 100 {
            return Err(StorageError::Invalid(
                "a Character batch must contain between 1 and 100 records".into(),
            ));
        }
        let mut ids = BTreeSet::new();
        for character in characters {
            if !ids.insert(character.id) {
                return Err(StorageError::Invalid(
                    "Character batch contains a duplicate identity".into(),
                ));
            }
            Self::validate_character_record(character)?;
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        for character in characters {
            let mut aliases = character
                .aliases
                .iter()
                .map(|alias| alias.trim().to_owned())
                .collect::<Vec<_>>();
            aliases.sort_by_key(|alias| alias.to_lowercase());
            tx.execute(
                "INSERT INTO character(id,name,preferred_name,description,background,goals,motivations,secrets,internal_conflict,external_conflict,status,role,public_mask,vulnerability,moral_boundary,notes,primary_plotline_id) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)",
                params![
                    character.id.to_string(), character.full_name.trim(),
                    character.preferred_name.trim(), character.description,
                    character.background, character.goals, character.motivations,
                    character.secrets, character.internal_conflict,
                    character.external_conflict, character.status, character.role,
                    character.public_mask, character.vulnerability,
                    character.moral_boundary, character.notes,
                    character.primary_plotline_id.map(|id| id.to_string()),
                ],
            )?;
            insert_custom_field_owner_defaults(&tx, &character.id.to_string(), "character")?;
            for alias in aliases {
                tx.execute(
                    "INSERT INTO character_alias(character_id,alias) VALUES(?1,?2)",
                    params![character.id.to_string(), alias],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn validate_character_record(character: &Character) -> Result<()> {
        if character.full_name.trim().is_empty() {
            return Err(StorageError::Invalid(
                "character full name cannot be empty".into(),
            ));
        }
        if character.preferred_name.trim().is_empty() {
            return Err(StorageError::Invalid(
                "character preferred name cannot be empty".into(),
            ));
        }
        if !matches!(character.role.as_str(), "major" | "supporting" | "walk_on") {
            return Err(StorageError::Invalid(
                "character role must be major, supporting, or walk_on".into(),
            ));
        }
        let aliases = character
            .aliases
            .iter()
            .map(|alias| alias.trim().to_owned())
            .collect::<Vec<_>>();
        if aliases.iter().any(String::is_empty) {
            return Err(StorageError::Invalid(
                "character aliases cannot be empty".into(),
            ));
        }
        let mut unique = BTreeSet::new();
        if aliases
            .iter()
            .any(|alias| !unique.insert(alias.to_lowercase()))
        {
            return Err(StorageError::Invalid(
                "character aliases must be unique ignoring case".into(),
            ));
        }
        Ok(())
    }
    pub fn get_character(&self, id: CharacterId) -> Result<Character> {
        load_character(&self.conn, id)
    }
    pub fn character_custom_metadata_snapshot(
        &self,
        id: CharacterId,
    ) -> Result<CharacterCustomMetadataSnapshot> {
        load_character_custom_metadata(&self.conn, id)
    }
    pub fn update_character(&mut self, character: &Character) -> Result<()> {
        if character.full_name.trim().is_empty() {
            return Err(StorageError::Invalid(
                "character full name cannot be empty".into(),
            ));
        }
        if character.preferred_name.trim().is_empty() {
            return Err(StorageError::Invalid(
                "character preferred name cannot be empty".into(),
            ));
        }
        let mut aliases = character
            .aliases
            .iter()
            .map(|alias| alias.trim().to_owned())
            .collect::<Vec<_>>();
        if aliases.iter().any(String::is_empty) {
            return Err(StorageError::Invalid(
                "character aliases cannot be empty".into(),
            ));
        }
        let mut unique = std::collections::BTreeSet::new();
        if aliases
            .iter()
            .any(|alias| !unique.insert(alias.to_lowercase()))
        {
            return Err(StorageError::Invalid(
                "character aliases must be unique ignoring case".into(),
            ));
        }
        aliases.sort_by_key(|alias| alias.to_lowercase());
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let updated = tx.execute(
            "UPDATE character SET name=?2,preferred_name=?3,description=?4,background=?5,goals=?6,motivations=?7,secrets=?8,internal_conflict=?9,external_conflict=?10,status=?11,role=?12,public_mask=?13,vulnerability=?14,moral_boundary=?15,notes=?16,primary_plotline_id=?17 WHERE id=?1",
            params![character.id.to_string(), character.full_name.trim(), character.preferred_name.trim(), character.description, character.background, character.goals, character.motivations, character.secrets, character.internal_conflict, character.external_conflict, character.status, character.role, character.public_mask, character.vulnerability, character.moral_boundary, character.notes, character.primary_plotline_id.map(|id| id.to_string())],
        )?;
        if updated == 0 {
            return Err(StorageError::NotFound(format!(
                "character {}",
                character.id
            )));
        }
        tx.execute(
            "DELETE FROM character_alias WHERE character_id=?1",
            [character.id.to_string()],
        )?;
        for alias in aliases {
            tx.execute(
                "INSERT INTO character_alias(character_id,alias) VALUES(?1,?2)",
                params![character.id.to_string(), alias],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
    pub fn character_relationships(&self, id: CharacterId) -> Result<Vec<CharacterRelationship>> {
        let mut query = self.conn.prepare(
            "SELECT source_character_id,target_character_id,public_relationship,private_attitude,hidden_agenda,leverage,trust,notes FROM character_relationship WHERE source_character_id=?1 OR target_character_id=?1 ORDER BY source_character_id,target_character_id",
        )?;
        query
            .query_map([id.to_string()], |row| {
                let parse_id = |index| -> rusqlite::Result<CharacterId> {
                    let value: String = row.get(index)?;
                    Uuid::parse_str(&value).map(CharacterId).map_err(|error| {
                        rusqlite::Error::FromSqlConversionFailure(
                            index,
                            rusqlite::types::Type::Text,
                            Box::new(error),
                        )
                    })
                };
                Ok(CharacterRelationship {
                    source_character_id: parse_id(0)?,
                    target_character_id: parse_id(1)?,
                    public_relationship: row.get(2)?,
                    private_attitude: row.get(3)?,
                    hidden_agenda: row.get(4)?,
                    leverage: row.get(5)?,
                    trust: row.get(6)?,
                    notes: row.get(7)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }
    pub fn set_character_relationship(&mut self, value: &CharacterRelationship) -> Result<()> {
        if value.source_character_id == value.target_character_id {
            return Err(StorageError::Invalid(
                "a character cannot have a relationship with themself".into(),
            ));
        }
        if value
            .trust
            .is_some_and(|trust| !(-100..=100).contains(&trust))
        {
            return Err(StorageError::Invalid(
                "relationship trust must be between -100 and 100".into(),
            ));
        }
        self.conn.execute(
            "INSERT INTO character_relationship(source_character_id,target_character_id,public_relationship,private_attitude,hidden_agenda,leverage,trust,notes,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9) ON CONFLICT(source_character_id,target_character_id) DO UPDATE SET public_relationship=excluded.public_relationship,private_attitude=excluded.private_attitude,hidden_agenda=excluded.hidden_agenda,leverage=excluded.leverage,trust=excluded.trust,notes=excluded.notes,updated_at=excluded.updated_at",
            params![value.source_character_id.to_string(), value.target_character_id.to_string(), value.public_relationship, value.private_attitude, value.hidden_agenda, value.leverage, value.trust, value.notes, now()],
        )?;
        Ok(())
    }
    /// Read one sparse directed relationship edge without allocating a dense
    /// Character matrix. Missing edges remain absent rather than being
    /// synthesized as reciprocal or blank records.
    pub fn character_relationship_record(
        &self,
        source: CharacterId,
        target: CharacterId,
    ) -> Result<Option<CharacterRelationship>> {
        self.conn
            .query_row(
                "SELECT public_relationship,private_attitude,hidden_agenda,leverage,trust,notes FROM character_relationship WHERE source_character_id=?1 AND target_character_id=?2",
                params![source.to_string(), target.to_string()],
                |row| {
                    Ok(CharacterRelationship {
                        source_character_id: source,
                        target_character_id: target,
                        public_relationship: row.get(0)?,
                        private_attitude: row.get(1)?,
                        hidden_agenda: row.get(2)?,
                        leverage: row.get(3)?,
                        trust: row.get(4)?,
                        notes: row.get(5)?,
                    })
                },
            )
            .optional()
            .map_err(StorageError::from)
    }

    /// Apply a bounded set of edge replacements in one transaction. Every
    /// current edge must match its captured `before` value before any update;
    /// an invalid, stale or conflicting member rolls the whole set back.
    pub fn apply_character_relationship_changes_if_unchanged(
        &mut self,
        changes: &[(Option<CharacterRelationship>, Option<CharacterRelationship>)],
    ) -> Result<()> {
        if changes.is_empty() || changes.len() > 100 {
            return Err(StorageError::Invalid(
                "a guarded relationship batch must contain between 1 and 100 edges".into(),
            ));
        }
        let mut pairs = BTreeSet::new();
        for (before, after) in changes {
            let edge = after.as_ref().or(before.as_ref()).ok_or_else(|| {
                StorageError::Invalid("a relationship change cannot be empty on both sides".into())
            })?;
            let pair = (edge.source_character_id, edge.target_character_id);
            if pair.0 == pair.1 || !pairs.insert(pair) {
                return Err(StorageError::Invalid(
                    "relationship batch contains a self-edge or duplicate directed pair".into(),
                ));
            }
            if before.as_ref().is_some_and(|value| {
                value.source_character_id != pair.0 || value.target_character_id != pair.1
            }) || after.as_ref().is_some_and(|value| {
                value.source_character_id != pair.0 || value.target_character_id != pair.1
            }) {
                return Err(StorageError::Invalid(
                    "relationship change sides must target the same directed pair".into(),
                ));
            }
            if after.as_ref().is_some_and(|value| {
                value
                    .trust
                    .is_some_and(|trust| !(-100..=100).contains(&trust))
                    || [
                        &value.public_relationship,
                        &value.private_attitude,
                        &value.hidden_agenda,
                        &value.leverage,
                        &value.notes,
                    ]
                    .iter()
                    .any(|field| field.len() > 64 * 1024 || field.contains('\0'))
            }) {
                return Err(StorageError::Invalid(
                    "relationship fields exceed limits or trust is outside -100..100".into(),
                ));
            }
        }

        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        for (before, after) in changes {
            let edge = after
                .as_ref()
                .or(before.as_ref())
                .expect("validated nonempty edge");
            let current = tx
                .query_row(
                    "SELECT public_relationship,private_attitude,hidden_agenda,leverage,trust,notes FROM character_relationship WHERE source_character_id=?1 AND target_character_id=?2",
                    params![edge.source_character_id.to_string(), edge.target_character_id.to_string()],
                    |row| {
                        Ok(CharacterRelationship {
                            source_character_id: edge.source_character_id,
                            target_character_id: edge.target_character_id,
                            public_relationship: row.get(0)?,
                            private_attitude: row.get(1)?,
                            hidden_agenda: row.get(2)?,
                            leverage: row.get(3)?,
                            trust: row.get(4)?,
                            notes: row.get(5)?,
                        })
                    },
                )
                .optional()?;
            if &current != before {
                return Err(StorageError::Conflict(
                    "a directed Character relationship changed; the complete batch was refused"
                        .into(),
                ));
            }
        }
        for (before, after) in changes {
            let edge = after
                .as_ref()
                .or(before.as_ref())
                .expect("validated nonempty edge");
            if let Some(after) = after {
                tx.execute(
                    "INSERT INTO character_relationship(source_character_id,target_character_id,public_relationship,private_attitude,hidden_agenda,leverage,trust,notes,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9) ON CONFLICT(source_character_id,target_character_id) DO UPDATE SET public_relationship=excluded.public_relationship,private_attitude=excluded.private_attitude,hidden_agenda=excluded.hidden_agenda,leverage=excluded.leverage,trust=excluded.trust,notes=excluded.notes,updated_at=excluded.updated_at",
                    params![after.source_character_id.to_string(), after.target_character_id.to_string(), after.public_relationship, after.private_attitude, after.hidden_agenda, after.leverage, after.trust, after.notes, now()],
                )?;
            } else {
                tx.execute(
                    "DELETE FROM character_relationship WHERE source_character_id=?1 AND target_character_id=?2",
                    params![edge.source_character_id.to_string(), edge.target_character_id.to_string()],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }
    pub fn delete_character_relationship(
        &mut self,
        source: CharacterId,
        target: CharacterId,
    ) -> Result<()> {
        self.conn.execute("DELETE FROM character_relationship WHERE source_character_id=?1 AND target_character_id=?2", params![source.to_string(), target.to_string()])?;
        Ok(())
    }
    pub fn delete_character(&mut self, id: CharacterId) -> Result<()> {
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        // Keep the owning Character row present while alias deletion triggers
        // refresh its search record; the FK cascade runs too late for that
        // trigger to compute non-NULL profile content.
        tx.execute(
            "DELETE FROM character_alias WHERE character_id=?1",
            [id.to_string()],
        )?;
        let changed = tx.execute("DELETE FROM character WHERE id=?1", [id.to_string()])?;
        if changed == 0 {
            return Err(StorageError::NotFound(format!("character {id}")));
        }
        tx.execute(
            "DELETE FROM custom_field_owner_value WHERE owner_kind='character' AND owner_id=?1",
            [id.to_string()],
        )?;
        tx.commit()?;
        Ok(())
    }
    /// Remove an unchanged, unreferenced Character created by an undoable
    /// application operation. The immediate transaction prevents a reference
    /// from appearing between validation and deletion.
    pub fn delete_character_if_unchanged(
        &mut self,
        expected: &Character,
        expected_custom_metadata: &CharacterCustomMetadataSnapshot,
    ) -> Result<()> {
        self.delete_character_records_if_unchanged(&[(
            expected.clone(),
            expected_custom_metadata.clone(),
        )])
    }

    /// Atomically remove an unchanged group of unreferenced Characters. All
    /// records and custom metadata are checked before any row is deleted.
    pub fn delete_character_records_if_unchanged(
        &mut self,
        expected: &[(Character, CharacterCustomMetadataSnapshot)],
    ) -> Result<()> {
        if expected.is_empty() || expected.len() > 100 {
            return Err(StorageError::Invalid(
                "a guarded Character deletion must contain between 1 and 100 records".into(),
            ));
        }
        let mut ids = BTreeSet::new();
        if expected
            .iter()
            .any(|(character, _)| !ids.insert(character.id))
        {
            return Err(StorageError::Invalid(
                "guarded Character deletion contains a duplicate identity".into(),
            ));
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        for (character, custom_metadata) in expected {
            let current = load_character(&tx, character.id)?;
            if &current != character {
                return Err(StorageError::Conflict(
                    "Character changed after creation; undo was refused to preserve those edits"
                        .into(),
                ));
            }
            let references: i64 = tx.query_row(
                "SELECT (SELECT COUNT(*) FROM scene_character WHERE character_id=?1) + (SELECT COUNT(*) FROM character_relationship WHERE source_character_id=?1 OR target_character_id=?1) + (SELECT COUNT(*) FROM story_event_character WHERE character_id=?1) + (SELECT COUNT(*) FROM scene_character_absence WHERE character_id=?1)",
                [character.id.to_string()],
                |row| row.get(0),
            )?;
            if references != 0 {
                return Err(StorageError::Conflict(
                    "Character has acquired narrative associations, relationships, or custom metadata; undo was refused"
                        .into(),
                ));
            }
            if load_character_custom_metadata(&tx, character.id)? != *custom_metadata {
                return Err(StorageError::Conflict(
                    "Character custom metadata changed after creation; undo was refused to preserve those edits"
                        .into(),
                ));
            }
        }
        for (character, _) in expected {
            tx.execute(
                "DELETE FROM character_alias WHERE character_id=?1",
                [character.id.to_string()],
            )?;
            tx.execute(
                "DELETE FROM character WHERE id=?1",
                [character.id.to_string()],
            )?;
            tx.execute(
                "DELETE FROM custom_field_owner_value WHERE owner_kind='character' AND owner_id=?1",
                [character.id.to_string()],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
    pub fn list_characters(&self) -> Result<Vec<CharacterSummary>> {
        let mut q=self.conn.prepare("SELECT c.id,COALESCE(NULLIF(c.preferred_name,''),c.name),COUNT(DISTINCT sc.scene_id),c.role,c.primary_plotline_id FROM character c LEFT JOIN scene_character sc ON sc.character_id=c.id GROUP BY c.id,c.name,c.preferred_name,c.role,c.primary_plotline_id ORDER BY COALESCE(NULLIF(c.preferred_name,''),c.name) COLLATE NOCASE,c.id")?;
        let rows = q.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, u32>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
            ))
        })?;
        rows.map(|row| {
            let (id, name, scene_count, role, plotline) = row?;
            Ok::<CharacterSummary, rusqlite::Error>(CharacterSummary {
                id: CharacterId(Uuid::parse_str(&id).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?),
                name,
                scene_count,
                role,
                primary_plotline_id: plotline
                    .map(|value| Uuid::parse_str(&value).map(PlotlineId))
                    .transpose()
                    .map_err(|error| {
                        rusqlite::Error::FromSqlConversionFailure(
                            4,
                            rusqlite::types::Type::Text,
                            Box::new(error),
                        )
                    })?,
            })
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
    }

    pub fn search_character_ids(&self, query: &str) -> Result<Vec<CharacterId>> {
        let query = query.trim();
        if query.is_empty() {
            return Ok(self
                .list_characters()?
                .into_iter()
                .map(|item| item.id)
                .collect());
        }
        let mut statement = self.conn.prepare(
            "SELECT c.id FROM character c
             WHERE instr(lower(c.name),lower(?1))>0
                OR instr(lower(c.preferred_name),lower(?1))>0
                OR EXISTS(SELECT 1 FROM character_alias a WHERE a.character_id=c.id AND instr(lower(a.alias),lower(?1))>0)
                OR instr(lower(c.description),lower(?1))>0
                OR instr(lower(c.background),lower(?1))>0
                OR instr(lower(c.motivations),lower(?1))>0
                OR instr(lower(c.goals),lower(?1))>0
                OR instr(lower(c.secrets),lower(?1))>0
                OR instr(lower(c.internal_conflict),lower(?1))>0
                OR instr(lower(c.external_conflict),lower(?1))>0
                OR EXISTS(
                    SELECT 1 FROM custom_field_owner_value value
                    JOIN custom_field_definition definition ON definition.id=value.field_id
                    WHERE value.owner_kind='character' AND value.owner_id=c.id
                      AND definition.field_type IN('text','long_text','enum','datetime')
                      AND instr(lower(COALESCE(value.text_value,'')),lower(?1))>0
                )
             ORDER BY COALESCE(NULLIF(c.preferred_name,''),c.name) COLLATE NOCASE,c.id",
        )?;
        let ids = statement
            .query_map([query], |row| row.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        ids.into_iter()
            .map(|id| {
                Uuid::parse_str(&id)
                    .map(CharacterId)
                    .map_err(|error| StorageError::Invalid(error.to_string()))
            })
            .collect()
    }
}
