//! Ranperen workbook mapping and import use case.

use super::{AppError, RanperenImportResult, Result, WriterApp};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;
use story_core::{
    CharacterId, CustomFieldDefinition, FieldId, ImportRunId, LocationId, NodeId, NodeKind,
    ParticipationRole, PlotlineId, ProvenanceId, STORY_TICKS_PER_DAY, ScenePlotline, SceneStatus,
    SourceItemId, StoryTime, TimePrecision, WordAttributionPolicy,
};

pub(super) fn ranperen_field<'a>(
    item: &'a story_import::InventoryItem,
    names: &[&str],
) -> Option<&'a str> {
    item.fields.iter().find_map(|(field, value)| {
        names
            .iter()
            .any(|name| field.trim().eq_ignore_ascii_case(name))
            .then_some(value.as_str())
            .filter(|value| !value.trim().is_empty())
    })
}

pub(super) fn ranperen_list(value: &str) -> Vec<String> {
    value
        .split(['\n', '\r', ';'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

pub(super) fn ranperen_entity_key(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub(super) fn ranperen_character_mentions(
    value: &str,
    known: &BTreeMap<String, CharacterId>,
) -> Vec<CharacterId> {
    let normalized = ranperen_entity_key(value);
    if let Some(id) = known.get(&normalized) {
        return vec![*id];
    }
    let mut names = known.keys().collect::<Vec<_>>();
    names.sort_by_key(|name| std::cmp::Reverse(name.len()));
    let mut found = Vec::new();
    for name in names {
        for (start, _) in normalized.match_indices(name) {
            let end = start + name.len();
            let before = normalized[..start].chars().next_back();
            let after = normalized[end..].chars().next();
            let separator = |character: char| {
                character.is_whitespace() || matches!(character, ',' | ';' | '/' | '&')
            };
            if before.is_none_or(separator) && after.is_none_or(separator) {
                let id = known[name];
                if !found.contains(&id) {
                    found.push(id);
                }
                break;
            }
        }
    }
    found
}

pub(super) fn ranperen_time_of_day(value: &str) -> Option<i64> {
    let value = value.trim();
    if let Some(duration) = value.strip_prefix("PT") {
        let mut number = String::new();
        let mut seconds = 0_i64;
        for character in duration.chars() {
            if character.is_ascii_digit() || character == '.' {
                number.push(character);
                continue;
            }
            let amount = number.parse::<f64>().ok()?;
            number.clear();
            let scale = match character {
                'H' => 3_600.0,
                'M' => 60.0,
                'S' => 1.0,
                _ => return None,
            };
            seconds = seconds.checked_add((amount * scale).round() as i64)?;
        }
        return (0..86_400).contains(&seconds).then_some(seconds);
    }
    if let Ok(serial) = value.parse::<f64>()
        && (0.0..1.0).contains(&serial)
    {
        return Some((serial * 86_400.0).round() as i64);
    }
    let parts = value.split(':').collect::<Vec<_>>();
    if !(2..=3).contains(&parts.len()) {
        return None;
    }
    let hour = parts[0].parse::<i64>().ok()?;
    let minute = parts[1].parse::<i64>().ok()?;
    let second = parts
        .get(2)
        .and_then(|value| value.split('.').next())
        .unwrap_or("0")
        .parse::<i64>()
        .ok()?;
    if !(0..24).contains(&hour) || !(0..60).contains(&minute) || !(0..60).contains(&second) {
        return None;
    }
    Some(hour * 3_600 + minute * 60 + second)
}

pub(super) fn ranperen_story_time(day: Option<&str>, clock: Option<&str>) -> Option<StoryTime> {
    let day = day?.trim().parse::<i64>().ok()?;
    if day < 0 {
        return None;
    }
    let lower = day.checked_mul(STORY_TICKS_PER_DAY)?;
    if let Some(clock) = clock
        && let Some(seconds) = ranperen_time_of_day(clock)
    {
        return lower.checked_add(seconds).map(StoryTime::exact);
    }
    let upper = lower.checked_add(STORY_TICKS_PER_DAY - 1)?;
    StoryTime::new(
        Some(lower + STORY_TICKS_PER_DAY / 2),
        Some(lower),
        Some(upper),
        TimePrecision::Bounded,
    )
    .ok()
}

impl WriterApp {
    pub fn import_ranperen_workbook(
        &mut self,
        workbook: &story_import::RanperenWorkbook,
    ) -> Result<RanperenImportResult> {
        use story_core::{CustomFieldOwner, CustomFieldOwnerKind, FieldType, FieldValue};
        use story_storage::OutlineParent;

        let inventory = workbook.to_import_inventory();
        inventory
            .validate()
            .map_err(|error| AppError::Domain(error.to_string()))?;
        if !self.list_structural_nodes()?.is_empty()
            || !self.list_scenes(false)?.is_empty()
            || !self.list_characters()?.is_empty()
            || !self.list_plotlines()?.is_empty()
            || !self.list_locations()?.is_empty()
        {
            return Err(AppError::Domain(
                "Ranperen import requires a fresh, empty WIDE project".into(),
            ));
        }
        let source_path = PathBuf::from(&workbook.source_identifier);
        let current = story_import::inspect_ranperen_workbook(&source_path)
            .map_err(|error| AppError::Domain(error.to_string()))?;
        if current.source_fingerprint != workbook.source_fingerprint {
            return Err(AppError::Domain(
                "Ranperen workbook changed after inspection; inspect it again before import".into(),
            ));
        }
        let source_bytes = fs::read(&source_path).map_err(|error| {
            AppError::Domain(format!(
                "read Ranperen source workbook {}: {error}",
                source_path.display()
            ))
        })?;
        if format!("{:x}", Sha256::digest(&source_bytes)) != workbook.source_fingerprint {
            return Err(AppError::Domain(
                "Ranperen workbook changed while it was being copied; inspect it again before import"
                    .into(),
            ));
        }
        let run = ImportRunId::new();
        self.store.record_import_run(
            run,
            "ranperen",
            &workbook.source_identifier,
            &workbook.source_fingerprint,
        )?;

        let mut warnings = inventory.warnings.clone();
        let mut unsupported = workbook.unsupported.clone();
        let mut destinations = BTreeMap::<String, Vec<(String, String, String)>>::new();
        let rows = &inventory.items;
        let arc_rows = rows
            .iter()
            .filter(|item| {
                item.item_type == "story-planning-row"
                    && item
                        .source_sheet
                        .as_deref()
                        .is_some_and(|sheet| sheet.eq_ignore_ascii_case("Arc"))
            })
            .collect::<Vec<_>>();
        let general_rows = rows
            .iter()
            .filter(|item| {
                item.item_type == "spreadsheet-row"
                    && item
                        .source_sheet
                        .as_deref()
                        .is_some_and(|sheet| sheet.eq_ignore_ascii_case("General"))
            })
            .collect::<Vec<_>>();

        let mut plot_names = Vec::<String>::new();
        let mut location_names = Vec::<String>::new();
        let add_unique = |target: &mut Vec<String>, value: &str| {
            for name in ranperen_list(value) {
                let key = ranperen_entity_key(&name);
                if !key.is_empty()
                    && !target
                        .iter()
                        .any(|existing| ranperen_entity_key(existing) == key)
                {
                    target.push(name);
                }
            }
        };
        for item in &arc_rows {
            if let Some(value) =
                ranperen_field(item, &["Plot / Sub-Plot", "Plot/Sub-Plot", "Plotline"])
            {
                add_unique(&mut plot_names, value);
            }
            for field in ["Start", "Finish"] {
                if let Some(value) = ranperen_field(item, &[field]) {
                    add_unique(&mut location_names, value);
                }
            }
        }
        for item in &general_rows {
            if let Some(value) = ranperen_field(
                item,
                &[
                    "Plot or Sub-Plots",
                    "Plot/Sub-Plots",
                    "Plot / Sub-Plots",
                    "Plot or Subplots",
                ],
            ) {
                add_unique(&mut plot_names, value);
            }
            if let Some(value) = ranperen_field(item, &["Settings"]) {
                add_unique(&mut location_names, value);
            }
        }

        let mut plot_ids = BTreeMap::<String, PlotlineId>::new();
        for name in &plot_names {
            let id = self.create_plotline(name)?;
            plot_ids.insert(ranperen_entity_key(name), id);
        }
        let mut location_ids = BTreeMap::<String, LocationId>::new();
        for name in &location_names {
            let id = self.create_location(name)?;
            location_ids.insert(ranperen_entity_key(name), id);
        }

        let character_extra_fields = [
            "Source Plot or Sub-Plots",
            "Source Acts",
            "Source Settings",
            "Source Status",
        ]
        .into_iter()
        .map(|name| {
            let definition = CustomFieldDefinition {
                id: FieldId::new(),
                name: name.into(),
                field_type: FieldType::LongText,
                required: false,
                default_value: None,
                enum_values: Vec::new(),
                reference_kind: None,
            };
            self.define_custom_field_for_owners(&definition, &[CustomFieldOwnerKind::Character])?;
            Ok::<_, AppError>((name, definition.id))
        })
        .collect::<Result<BTreeMap<_, _>>>()?;

        let scene_extra_names = [
            "Source Scene Number",
            "Source Plot Point Count",
            "Source Story Point Count",
            "Source Conflict Type",
            "Source Items",
        ];
        let mut scene_extra_fields = BTreeMap::new();
        for name in scene_extra_names {
            let definition = CustomFieldDefinition {
                id: FieldId::new(),
                name: name.into(),
                field_type: FieldType::LongText,
                required: false,
                default_value: None,
                enum_values: Vec::new(),
                reference_kind: None,
            };
            self.define_custom_field_for_owners(&definition, &[CustomFieldOwnerKind::Scene])?;
            scene_extra_fields.insert(name, definition.id);
        }

        let mut character_ids = BTreeMap::<String, CharacterId>::new();
        for item in &general_rows {
            let Some(name) = ranperen_field(item, &["Full Name", "Name"]) else {
                continue;
            };
            let id = self.create_character(name)?;
            let mut character = self.get_character(id)?;
            character.full_name = name.to_owned();
            character.preferred_name = ranperen_field(item, &["Nickname", "Preferred Name"])
                .unwrap_or(name)
                .to_owned();
            character.aliases = ranperen_field(item, &["Alias", "Aliases"])
                .map(ranperen_list)
                .unwrap_or_default();
            character.goals = ranperen_field(item, &["Goal", "Goals"])
                .unwrap_or_default()
                .to_owned();
            character.description = ranperen_field(item, &["Description", "Physical Description"])
                .unwrap_or_default()
                .to_owned();
            character.status = ranperen_field(item, &["Status"])
                .unwrap_or("imported")
                .to_owned();
            character.primary_plotline_id =
                ranperen_field(item, &["Plot or Sub-Plots", "Plot/Sub-Plots"])
                    .and_then(|value| ranperen_list(value).first().cloned())
                    .and_then(|name| plot_ids.get(&ranperen_entity_key(&name)).copied());
            self.update_character(&character)?;
            for name in std::iter::once(character.full_name.as_str())
                .chain(std::iter::once(character.preferred_name.as_str()))
                .chain(character.aliases.iter().map(String::as_str))
            {
                character_ids.insert(ranperen_entity_key(name), id);
            }
            for (field_name, source_names) in [
                ("Source Plot or Sub-Plots", &["Plot or Sub-Plots"][..]),
                ("Source Acts", &["Acts"][..]),
                ("Source Settings", &["Settings"][..]),
                ("Source Status", &["Status"][..]),
            ] {
                if let Some(value) = ranperen_field(item, source_names) {
                    self.set_custom_field_for_owner(
                        CustomFieldOwner::Character(id),
                        character_extra_fields[field_name],
                        &FieldValue::Text(value.to_owned()),
                    )?;
                }
            }
            destinations
                .entry(item.source_document_id.clone())
                .or_default()
                .push(("character".into(), id.to_string(), "general-profile".into()));
        }

        // A scene may name a participant not repeated in General. Create the
        // minimal named dossier so the relationship is visible and editable.
        for item in &arc_rows {
            for field in ["Major", "Minor", "Off Camera", "POV"] {
                if let Some(value) = ranperen_field(item, &[field]) {
                    let mentions_known =
                        !ranperen_character_mentions(value, &character_ids).is_empty();
                    let explicitly_separated = value.contains(['\n', '\r', ';']);
                    if mentions_known && !explicitly_separated {
                        // A whitespace-joined string can contain several known
                        // full names (for example, "Ada Lovelace Grace Hopper")
                        // and cannot safely be split into an unknown additional
                        // name. Keep matching known names below during scene
                        // association, but do not create a combined duplicate.
                        continue;
                    }
                    for name in ranperen_list(value) {
                        let key = ranperen_entity_key(&name);
                        if !key.is_empty() && !character_ids.contains_key(&key) {
                            let id = self.create_character(&name)?;
                            character_ids.insert(key, id);
                            warnings.push(format!(
                                "scene source row {} field '{field}' names '{name}', which is absent from General; a name-only dossier was created",
                                item.source_row.unwrap_or_default(),
                            ));
                        }
                    }
                }
            }
        }

        let mut sections = 0usize;
        let mut chapters = 0usize;
        let mut scenes = Vec::new();
        let mut root_position = 0u32;
        let mut root_node_position = 0u32;
        let mut chapter_positions = HashMap::<Option<NodeId>, u32>::new();
        let mut section_scene_positions = HashMap::<NodeId, u32>::new();
        let mut chapter_scene_positions = HashMap::<NodeId, u32>::new();
        let mut active_act = None::<String>;
        let mut active_section = None::<NodeId>;
        let mut active_chapter = None::<NodeId>;
        let mut active_chapter_title = None::<String>;
        for item in &arc_rows {
            let act = ranperen_field(item, &["Act"])
                .map(str::trim)
                .filter(|value| !value.is_empty());
            if act != active_act.as_deref() {
                active_section = if let Some(title) = act {
                    let id = self.create_structural_node(
                        None,
                        NodeKind::Section,
                        title,
                        root_node_position,
                    )?;
                    root_node_position = root_node_position.saturating_add(1);
                    sections += 1;
                    Some(id)
                } else {
                    None
                };
                active_act = act.map(str::to_owned);
                active_chapter = None;
                active_chapter_title = None;
            }
            let chapter_title = ranperen_field(item, &["Chapter"])
                .map(str::trim)
                .filter(|value| !value.is_empty());
            if chapter_title != active_chapter_title.as_deref() {
                active_chapter = if let Some(title) = chapter_title {
                    let parent = active_section;
                    let position = chapter_positions.entry(parent).or_default();
                    let chapter_position = *position;
                    *position = position.saturating_add(1);
                    let id = self.create_chapter(parent, title, chapter_position)?;
                    chapters += 1;
                    if parent.is_none() {
                        root_node_position = root_node_position.saturating_add(1);
                    }
                    Some(id)
                } else {
                    None
                };
                active_chapter_title = chapter_title.map(str::to_owned);
            }
            let title = ranperen_field(item, &["Scene Description", "Scene Title", "Title"])
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    format!("Scene {}", ranperen_field(item, &["Scene"]).unwrap_or("?"))
                });
            let parent = active_chapter.or(active_section);
            let position = if let Some(chapter) = active_chapter {
                let value = chapter_scene_positions.entry(chapter).or_default();
                let position = *value;
                *value = value.saturating_add(1);
                position
            } else if let Some(section) = active_section {
                let value = section_scene_positions.entry(section).or_default();
                let position = *value;
                *value = value.saturating_add(1);
                position
            } else {
                let position = root_position;
                root_position = root_position.saturating_add(1);
                position
            };
            let outline_parent = parent
                .map(OutlineParent::Structural)
                .unwrap_or(OutlineParent::Book);
            let scene = self
                .create_scenes_batch_at_outline_parent(Some((outline_parent, position)), &[title])?
                .into_iter()
                .next()
                .ok_or_else(|| AppError::Domain("Ranperen import created no Scene".into()))?;
            scenes.push(scene);

            let mut metadata = self.get_scene_metadata(scene)?;
            metadata.synopsis = ranperen_field(item, &["Scene Description", "Description"])
                .unwrap_or_default()
                .to_owned();
            metadata.purpose = ranperen_field(item, &["Purpose"])
                .unwrap_or_default()
                .to_owned();
            let status = ranperen_field(item, &["Status"])
                .unwrap_or_default()
                .to_ascii_lowercase();
            metadata.status = match status.as_str() {
                "idea" | "planned" => SceneStatus::Idea,
                "outlined" | "outline" => SceneStatus::Outlined,
                "drafting" | "draft" => SceneStatus::Drafting,
                "drafted" | "draft complete" | "draft_complete" => SceneStatus::DraftComplete,
                "revised" | "revising" => SceneStatus::Revising,
                "complete" | "finished" => SceneStatus::Complete,
                _ => SceneStatus::Imported,
            };
            metadata.goal = [
                ranperen_field(item, &["Plot Conflict"]),
                ranperen_field(item, &["Personal Conflict"]),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("\n");
            metadata.outcome = [
                ranperen_field(item, &["Climax"]),
                ranperen_field(item, &["Follow-up", "Follow up"]),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("\n");
            metadata.start_time = ranperen_story_time(
                ranperen_field(item, &["Start Day"]),
                ranperen_field(item, &["Start Time"]),
            )
            .unwrap_or_else(StoryTime::unknown);
            metadata.end_time = ranperen_story_time(
                ranperen_field(item, &["Finish Day", "End Day"]),
                ranperen_field(item, &["Finish Time", "End Time"]),
            )
            .unwrap_or_else(StoryTime::unknown);
            metadata.pov_character = ranperen_field(item, &["POV"])
                .and_then(|name| character_ids.get(&ranperen_entity_key(name)).copied());
            metadata.start_location = ranperen_field(item, &["Start"])
                .and_then(|name| location_ids.get(&ranperen_entity_key(name)).copied());
            metadata.end_location = ranperen_field(item, &["Finish"])
                .and_then(|name| location_ids.get(&ranperen_entity_key(name)).copied());
            self.update_scene_metadata(&metadata)?;

            let mut participant_roles = HashMap::<CharacterId, ParticipationRole>::new();
            for (field, role) in [
                ("Major", ParticipationRole::Major),
                ("Minor", ParticipationRole::Minor),
                ("Off Camera", ParticipationRole::OffCamera),
                ("POV", ParticipationRole::Pov),
            ] {
                if let Some(value) = ranperen_field(item, &[field]) {
                    for id in ranperen_character_mentions(value, &character_ids) {
                        participant_roles.insert(id, role);
                    }
                }
            }
            let participants = participant_roles.into_iter().collect::<Vec<_>>();
            if !participants.is_empty() {
                self.set_scene_characters(scene, &participants)?;
            }
            if let Some(value) =
                ranperen_field(item, &["Plot / Sub-Plot", "Plot/Sub-Plot", "Plotline"])
            {
                let plots = ranperen_list(value)
                    .iter()
                    .filter_map(|name| plot_ids.get(&ranperen_entity_key(name)).copied())
                    .map(|plotline_id| ScenePlotline {
                        plotline_id,
                        role: "source".into(),
                        share_basis_points: None,
                    })
                    .collect::<Vec<_>>();
                if !plots.is_empty() {
                    self.set_scene_plotlines(scene, &plots, WordAttributionPolicy::EqualShare)?;
                }
            }
            for (field_name, source_names) in [
                ("Source Scene Number", &["Scene"][..]),
                ("Source Plot Point Count", &["No. Plot Point (*2)"][..]),
                ("Source Story Point Count", &["No. Story Points (*1)"][..]),
                (
                    "Source Conflict Type",
                    &[
                        "Conflict Type: Internal/External",
                        "Conflict / Conflict Type",
                        "Conflict",
                    ][..],
                ),
                ("Source Items", &["Items"][..]),
            ] {
                if let Some(value) = ranperen_field(item, source_names) {
                    self.set_custom_field_for_owner(
                        CustomFieldOwner::Scene(scene),
                        scene_extra_fields[field_name],
                        &FieldValue::Text(value.to_owned()),
                    )?;
                }
            }
            destinations
                .entry(item.source_document_id.clone())
                .or_default()
                .push(("scene".into(), scene.to_string(), "arc-row".into()));
            if let Some(section) = active_section
                && active_chapter.is_none()
            {
                destinations
                    .entry(item.source_document_id.clone())
                    .or_default()
                    .push((
                        "structural_node".into(),
                        section.to_string(),
                        "act-section".into(),
                    ));
            }
            if let Some(chapter) = active_chapter {
                destinations
                    .entry(item.source_document_id.clone())
                    .or_default()
                    .push((
                        "structural_node".into(),
                        chapter.to_string(),
                        "chapter".into(),
                    ));
            }
        }

        // Retain every inventoried workbook row as a readable Research
        // reference as well as structured source-row provenance. This keeps
        // notes, issue rows and chart data available without pretending that
        // Store a readable row inventory plus an exact copy of the original
        // workbook so embedded charts and workbook-only metadata remain
        // available to the author.
        let text = rows
            .iter()
            .map(|item| {
                let fields = item
                    .fields
                    .iter()
                    .map(|(name, value)| format!("{name}: {value}"))
                    .collect::<Vec<_>>()
                    .join("\n");
                format!(
                    "## {} · row {}\n{}",
                    item.source_sheet.as_deref().unwrap_or("Source"),
                    item.source_row.unwrap_or_default(),
                    fields
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        let media_type = match source_path
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str()
        {
            "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "ods" => "application/vnd.oasis.opendocument.spreadsheet",
            extension => {
                return Err(AppError::Domain(format!(
                    "unsupported Ranperen workbook extension '{extension}'"
                )));
            }
        };
        let extracted_bytes = text.as_bytes().to_vec();
        let reference = story_reading::ReferenceDocument {
            title: format!(
                "Ranperen source workbook · {}",
                source_path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("spreadsheet")
            ),
            media_type: "text/plain".into(),
            sha256: format!("{:x}", Sha256::digest(&extracted_bytes)),
            source_bytes: extracted_bytes,
            extracted_text: text,
            language_code: None,
            original_source: Some(story_reading::OriginalSource {
                media_type: media_type.into(),
                source_bytes,
                sha256: workbook.source_fingerprint.clone(),
            }),
        };
        self.import_reading_document(
            &reference,
            &format!("ranperen:{}", workbook.source_fingerprint),
        )?;

        for item in rows {
            let raw_fields =
                serde_json::to_string(item).map_err(|error| AppError::Domain(error.to_string()))?;
            let fingerprint = format!("{:x}", Sha256::digest(raw_fields.as_bytes()));
            let source_item = SourceItemId::new();
            self.store
                .record_source_item(story_storage::ImportSourceItemRecord {
                    id: source_item,
                    run,
                    source_document_id: &item.source_document_id,
                    source_sheet: item.source_sheet.as_deref(),
                    source_row: item.source_row,
                    fingerprint: &fingerprint,
                    inventory_type: &item.item_type,
                    raw_fields: &raw_fields,
                })?;
            if let Some(mapped) = destinations.get(&item.source_document_id) {
                for (kind, id, field) in mapped {
                    self.store
                        .record_provenance(story_storage::EntityProvenanceRecord {
                            id: ProvenanceId::new(),
                            source_item,
                            destination_type: kind,
                            destination_id: id,
                            source_field: None,
                            destination_field: Some(field),
                            mapping: "ranperen-structural-v1",
                        })?;
                }
            }
        }
        if workbook
            .sheets
            .iter()
            .any(|sheet| sheet.name.eq_ignore_ascii_case("Chart Data"))
        {
            warnings.push("source chart data is retained in import provenance and the readable source reference; WIDE analytics should be regenerated from imported entities".into());
        }
        warnings.sort();
        warnings.dedup();
        unsupported.sort();
        unsupported.dedup();
        let status = if warnings.is_empty() && unsupported.is_empty() {
            "completed"
        } else {
            "incomplete"
        };
        self.store.finish_import_run(
            run,
            status,
            &serde_json::to_string(&warnings)
                .map_err(|error| AppError::Domain(error.to_string()))?,
            &serde_json::to_string(&unsupported)
                .map_err(|error| AppError::Domain(error.to_string()))?,
        )?;
        Ok(RanperenImportResult {
            run_id: run,
            status: status.into(),
            sections,
            chapters,
            scenes,
            characters: character_ids
                .values()
                .copied()
                .collect::<BTreeSet<_>>()
                .len(),
            plotlines: plot_ids.len(),
            locations: location_ids.len(),
            source_rows: rows.len(),
            warnings,
            unsupported,
        })
    }
}
