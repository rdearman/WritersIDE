//! Series workspace interactions and author-facing management workflows.

use crate::{
    AppState, FileBrowserPurpose, PendingCrossReferencePassage, SeriesActionForm, SeriesFormKind,
    SeriesReferenceRow, Workspace, diagnostics, editor_position_byte, parse_story_time_input,
    selected_scene_for_workspace,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs;
use std::path::PathBuf;
use story_app::WriterApp;
use unicode_segmentation::UnicodeSegmentation;

pub(super) fn current_series_books(
    app: &WriterApp,
) -> Result<Vec<(story_series::SeriesBook, PathBuf)>, Box<dyn std::error::Error>> {
    let (series, _) = story_series::SeriesStore::open_for_book(app.project_root())?;
    series_books_at(series.root())
}

pub(super) fn series_books_at(
    root: &std::path::Path,
) -> Result<Vec<(story_series::SeriesBook, PathBuf)>, Box<dyn std::error::Error>> {
    let series = story_series::SeriesStore::open(root)?;
    let root = series.root().to_owned();
    series
        .list_books()?
        .into_iter()
        .map(|book| {
            let path = root.join(&book.relative_path);
            Ok((book, path))
        })
        .collect()
}

pub(super) fn validate_series_folder_name(name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let path = std::path::Path::new(name);
    if name.is_empty()
        || path.components().count() != 1
        || !path
            .components()
            .all(|component| matches!(component, std::path::Component::Normal(_)))
    {
        return Err("book folder must be a single normal path name".into());
    }
    Ok(())
}

impl AppState {
    pub(super) fn open_series_book(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.writing_challenge.is_active() {
            return Err("finish or quit the active writing challenge before changing books".into());
        }
        let books = self.series_books()?;
        let (book, path) = books
            .get(self.selected)
            .cloned()
            .ok_or("no series book selected")?;
        if book.project_id == self.app.get_project()?.id {
            self.message = format!("{} is already open", book.title);
            return Ok(());
        }

        self.save_all_before_transition("Opening another series book")?;
        self.request_open_project(path)
    }

    pub(super) fn create_series_book(
        &mut self,
        folder_name: &str,
        title: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.writing_challenge.is_active() {
            return Err(
                "finish or quit the active writing challenge before creating a book".into(),
            );
        }
        let series_root = self.series_root()?;
        validate_series_folder_name(folder_name)?;
        let destination = series_root.join(folder_name);
        if destination.exists() {
            return Err("book folder already exists in this series".into());
        }
        self.save_all_before_transition("Creating and opening another book")?;
        let mut series = story_series::SeriesStore::open(&series_root)?;
        let app = WriterApp::create_project(&destination, title)?;
        let project_id = app.get_project()?.id;
        drop(app);
        match series.add_book(project_id, &destination, title, None) {
            Ok(_) => self.request_open_project(destination),
            Err(error) => {
                if series.book_for_project(project_id)?.is_none() {
                    let _ = fs::remove_dir_all(&destination);
                }
                Err(error.into())
            }
        }
    }

    pub(super) fn list_series_references(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let root = self.series_root()?;
        let series = story_series::SeriesStore::open(&root)?;
        let mut references = Vec::new();
        for book in series.list_books()? {
            let book_root = root.join(&book.relative_path);
            if !book_root.is_dir() {
                continue;
            }
            let app = WriterApp::open_project(&book_root)?;
            for document in app.list_reading_documents()? {
                references.push(SeriesReferenceRow {
                    book_title: book.title.clone(),
                    document_title: document.title,
                    source_key: format!("series-reference:{}:{}", book.id, document.id),
                    content: document.extracted_text,
                });
            }
        }
        self.series_references = references;
        self.series_reference_view = true;
        self.scrivener_import_state.clear();
        self.selected = 0;
        self.workspace = Workspace::Series;
        self.message = format!(
            "{} read-only references across series books · Enter opens the selected reference · series-open returns to books",
            self.series_references.len()
        );
        Ok(())
    }

    pub(super) fn series_root(&self) -> Result<PathBuf, Box<dyn std::error::Error>> {
        if let Some(root) = self.selected_series_root.as_ref() {
            story_series::SeriesStore::open(root)?;
            return Ok(root.clone());
        }
        let (series, _) = story_series::SeriesStore::open_for_book(self.app.project_root())?;
        Ok(series.root().to_owned())
    }
    pub(super) fn series_books(
        &self,
    ) -> Result<Vec<(story_series::SeriesBook, PathBuf)>, Box<dyn std::error::Error>> {
        if let Some(root) = self.selected_series_root.as_deref() {
            return series_books_at(root);
        }
        current_series_books(&self.app)
    }
    pub(super) fn start_series_form(
        &mut self,
        command_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if command_id == "file.new-project" {
            return self.start_file_browser(FileBrowserPurpose::NewProject);
        }
        if command_id == "series.import-scrivener" {
            if self.selected_series_root.is_none() {
                self.project_action_dialogs
                    .set_series_form(SeriesActionForm {
                        kind: SeriesFormKind::CreateSeriesThenImport,
                        values: Vec::new(),
                        input: String::new(),
                        entity_choices: Vec::new(),
                        selected_entities: Vec::new(),
                        source_passage: None,
                        event_choices: Vec::new(),
                        selected_event: None,
                        selected_choice: 0,
                    });
                self.menu_state.close();
                self.message = "Create a series, then choose the Scrivener source · Enter continues · Esc cancels".into();
                return Ok(());
            }
            return self.start_file_browser(FileBrowserPurpose::ImportScrivenerSeries);
        }
        let kind = match command_id {
            "series.create" => SeriesFormKind::CreateSeries,
            "series.select" => SeriesFormKind::SelectSeries,
            "series.add-current" => SeriesFormKind::AddCurrentBook,
            "series.new-book" => SeriesFormKind::NewBook,
            "link.create" => SeriesFormKind::CreateStoryLink,
            "xref.create" => SeriesFormKind::CreateCrossReference,
            "link.delete" => SeriesFormKind::DeleteStoryLink,
            "chronology.story-start" => SeriesFormKind::SetStoryStart,
            "chronology.deadline" => SeriesFormKind::SetStoryDeadline,
            "chronology.active-deadline" => SeriesFormKind::SetActiveStoryDeadline,
            "writing.goal-create" => SeriesFormKind::CreateWritingGoal,
            "event.create-timed" => SeriesFormKind::CreateTimedStoryEvent,
            "event.edit-time" => SeriesFormKind::EditStoryEventChronology,
            _ => return Err("unknown Series form action".into()),
        };
        if !matches!(
            kind,
            SeriesFormKind::CreateSeries
                | SeriesFormKind::SelectSeries
                | SeriesFormKind::CreateStoryLink
                | SeriesFormKind::CreateCrossReference
                | SeriesFormKind::DeleteStoryLink
                | SeriesFormKind::SetStoryStart
                | SeriesFormKind::SetStoryDeadline
                | SeriesFormKind::SetActiveStoryDeadline
                | SeriesFormKind::CreateWritingGoal
                | SeriesFormKind::CreateTimedStoryEvent
                | SeriesFormKind::EditStoryEventChronology
        ) {
            self.series_root()?;
        }
        let cross_reference_source = if kind == SeriesFormKind::CreateCrossReference {
            Some(
                self.focused_scene_id()
                    .or_else(|| selected_scene_for_workspace(self))
                    .ok_or("open or select a manuscript Scene first")?,
            )
        } else {
            None
        };
        let source_passage = if let Some(scene_id) = cross_reference_source {
            self.selection_bounds().and_then(|(start, end)| {
                let buffer_id = self.focused_registered_buffer_identity()?.to_owned();
                let buffer = self.editor.get_buffer(&buffer_id)?;
                let source = buffer.lines().join("\n");
                let start_byte = editor_position_byte(buffer.lines(), start.0, start.1);
                let end_byte = editor_position_byte(buffer.lines(), end.0, end.1);
                let quote = source.get(start_byte..end_byte)?;
                if quote.trim().is_empty() {
                    return None;
                }
                let prefix = source[..start_byte]
                    .graphemes(true)
                    .rev()
                    .take(3)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                let suffix = source[end_byte..].graphemes(true).take(3).collect();
                Some(PendingCrossReferencePassage {
                    scene_id,
                    buffer_id,
                    buffer_revision: buffer.revision,
                    start_byte: start_byte as u64,
                    end_byte: end_byte as u64,
                    quote: quote.to_owned(),
                    prefix,
                    suffix,
                })
            })
        } else {
            None
        };
        self.project_action_dialogs
            .set_series_form(SeriesActionForm {
                kind,
                values: Vec::new(),
                input: String::new(),
                entity_choices: if kind == SeriesFormKind::CreateCrossReference {
                    story_link_scene_choices(
                        &self.app,
                        cross_reference_source.expect("cross-reference source was resolved"),
                    )?
                } else if matches!(
                    kind,
                    SeriesFormKind::CreateStoryLink | SeriesFormKind::DeleteStoryLink
                ) {
                    story_link_entity_choices(&self.app)?
                } else {
                    Vec::new()
                },
                selected_entities: if kind == SeriesFormKind::CreateCrossReference {
                    vec![story_core::EntityRef::Scene(
                        cross_reference_source.expect("cross-reference source was resolved"),
                    )]
                } else {
                    Vec::new()
                },
                source_passage,
                event_choices: if kind == SeriesFormKind::EditStoryEventChronology {
                    self.app
                        .list_events()?
                        .into_iter()
                        .map(|event| (event.title, event.id))
                        .collect()
                } else {
                    Vec::new()
                },
                selected_event: None,
                selected_choice: 0,
            });
        self.menu_state.close();
        self.message = if kind == SeriesFormKind::CreateCrossReference {
            "Choose a target Scene, Chapter, or Section · type to filter · ↑/↓ choose · Enter selects · Esc cancels"
                .into()
        } else if matches!(
            kind,
            SeriesFormKind::CreateStoryLink
                | SeriesFormKind::CreateCrossReference
                | SeriesFormKind::DeleteStoryLink
        ) {
            "Filter existing entities by typing · ↑/↓ choose · Enter selects · Esc cancels".into()
        } else if matches!(
            kind,
            SeriesFormKind::SetStoryStart
                | SeriesFormKind::SetStoryDeadline
                | SeriesFormKind::SetActiveStoryDeadline
        ) {
            "Enter the fictional date/time or deadline name · Enter continues · Esc cancels".into()
        } else if kind == SeriesFormKind::CreateWritingGoal {
            "Enter goal details · dates use YYYY-MM-DD · scope: project or current scene · Esc cancels".into()
        } else if kind == SeriesFormKind::EditStoryEventChronology {
            "Choose the story event · type to filter · ↑/↓ choose · Enter selects · Esc cancels"
                .into()
        } else if kind == SeriesFormKind::CreateTimedStoryEvent {
            "Enter event details · story times accept exact, approximate, bounded, or unknown values"
                .into()
        } else {
            "Enter a value · Enter continues · Esc cancels".into()
        };
        Ok(())
    }
    pub(super) fn handle_series_form_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        diagnostics::handler("modal", "handle_series_form_key");
        let Some(mut form) = self.project_action_dialogs.take_series_form() else {
            return Ok(());
        };
        let entity_picker = matches!(
            form.kind,
            SeriesFormKind::CreateStoryLink
                | SeriesFormKind::CreateCrossReference
                | SeriesFormKind::DeleteStoryLink
        ) && form.selected_entities.len() < 2;
        let event_picker =
            form.kind == SeriesFormKind::EditStoryEventChronology && form.selected_event.is_none();
        match key.code {
            KeyCode::Esc => {
                self.message = "Action cancelled; no project or source was changed".into();
            }
            KeyCode::Enter => {
                if entity_picker {
                    let options = filtered_story_link_choices(&form);
                    if options.is_empty() {
                        self.message = "No matching existing story entities · change the filter or Esc cancels".into();
                        self.project_action_dialogs.set_series_form(form);
                        return Ok(());
                    }
                    let selected = form.selected_choice.min(options.len() - 1);
                    form.selected_entities.push(options[selected].1);
                    form.selected_choice = 0;
                    form.input.clear();
                    self.message = if form.kind == SeriesFormKind::CreateCrossReference {
                        "Destination selected · an exact passage is optional and applies only to Scene targets · then enter a label · Enter saves · Esc cancels".into()
                    } else if form.kind == SeriesFormKind::EditStoryEventChronology {
                        "Event selected · enter start, end, and source-time description · Enter saves"
                            .into()
                    } else if form.selected_entities.len() < 2 {
                        "Choose the target entity · type to filter · ↑/↓ choose · Enter selects"
                            .into()
                    } else {
                        "Choose a relationship type · Enter continues · Esc cancels".into()
                    };
                    self.project_action_dialogs.set_series_form(form);
                    return Ok(());
                }
                if event_picker {
                    let options = filtered_story_event_choices(&form);
                    if options.is_empty() {
                        self.message =
                            "No matching story event · change the filter or Esc cancels".into();
                        self.project_action_dialogs.set_series_form(form);
                        return Ok(());
                    }
                    let selected = form.selected_choice.min(options.len() - 1);
                    form.selected_event = Some(options[selected].1);
                    form.selected_choice = 0;
                    form.input.clear();
                    self.message =
                        "Event selected · enter start, end, and source-time description · Enter saves"
                            .into();
                    self.project_action_dialogs.set_series_form(form);
                    return Ok(());
                }
                let optional_label = match form.kind {
                    SeriesFormKind::CreateStoryLink => {
                        form.selected_entities.len() == 2 && form.values.len() == 1
                    }
                    SeriesFormKind::CreateCrossReference => {
                        form.selected_entities.len() == 2 && form.values.len() < 2
                    }
                    _ => false,
                };
                if form.input.trim().is_empty() && !optional_label {
                    self.message = "This field is required".into();
                    self.project_action_dialogs.set_series_form(form);
                    return Ok(());
                }
                form.values.push(form.input.trim().to_owned());
                form.input.clear();
                let complete = if form.kind == SeriesFormKind::CreateCrossReference {
                    form.selected_entities.len().saturating_sub(1) + form.values.len()
                        == form.kind.fields().len()
                } else {
                    form.selected_entities.len()
                        + usize::from(form.selected_event.is_some())
                        + form.values.len()
                        == form.kind.fields().len()
                };
                if complete {
                    if let Err(error) = self.complete_series_form(
                        form.kind,
                        &form.values,
                        &form.selected_entities,
                        form.source_passage.as_ref(),
                        form.selected_event,
                        &form.entity_choices,
                    ) {
                        self.message = format!("Action failed: {error}");
                    }
                } else {
                    self.project_action_dialogs.set_series_form(form);
                }
            }
            KeyCode::Backspace => {
                form.input.pop();
                form.selected_choice = 0;
                self.project_action_dialogs.set_series_form(form);
            }
            KeyCode::Up if entity_picker => {
                let count = filtered_story_link_choices(&form).len();
                if count > 0 {
                    form.selected_choice = form.selected_choice.saturating_sub(1);
                }
                self.project_action_dialogs.set_series_form(form);
            }
            KeyCode::Up if event_picker => {
                let count = filtered_story_event_choices(&form).len();
                if count > 0 {
                    form.selected_choice = form.selected_choice.saturating_sub(1);
                }
                self.project_action_dialogs.set_series_form(form);
            }
            KeyCode::Down if entity_picker => {
                let count = filtered_story_link_choices(&form).len();
                if count > 0 {
                    form.selected_choice = (form.selected_choice + 1).min(count - 1);
                }
                self.project_action_dialogs.set_series_form(form);
            }
            KeyCode::Down if event_picker => {
                let count = filtered_story_event_choices(&form).len();
                if count > 0 {
                    form.selected_choice = (form.selected_choice + 1).min(count - 1);
                }
                self.project_action_dialogs.set_series_form(form);
            }
            KeyCode::Char(character)
                if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT =>
            {
                form.input.push(character);
                form.selected_choice = 0;
                self.project_action_dialogs.set_series_form(form);
            }
            _ => self.project_action_dialogs.set_series_form(form),
        }
        Ok(())
    }
    pub(super) fn complete_series_form(
        &mut self,
        kind: SeriesFormKind,
        values: &[String],
        entities: &[story_core::EntityRef],
        source_passage: Option<&PendingCrossReferencePassage>,
        selected_event: Option<story_core::EventId>,
        entity_choices: &[(String, story_core::EntityRef)],
    ) -> Result<(), Box<dyn std::error::Error>> {
        match kind {
            SeriesFormKind::CreateSeries => {
                let series = story_series::SeriesStore::create(&values[0], &values[1])?;
                self.selected_series_root = Some(series.root().to_owned());
                self.series_reference_view = false;
                self.selected = 0;
                self.switch(Workspace::Series);
                self.message = format!("Created series '{}'", series.title());
            }
            SeriesFormKind::CreateSeriesThenImport => {
                let series = story_series::SeriesStore::create(&values[0], &values[1])?;
                self.selected_series_root = Some(series.root().to_owned());
                self.series_reference_view = false;
                self.selected = 0;
                self.switch(Workspace::Series);
                self.start_file_browser(FileBrowserPurpose::ImportScrivenerSeries)?;
            }
            SeriesFormKind::SelectSeries => {
                let series = story_series::SeriesStore::open(&values[0])?;
                self.selected_series_root = Some(series.root().to_owned());
                self.series_reference_view = false;
                self.selected = 0;
                self.switch(Workspace::Series);
                self.message = format!("Selected series '{}'", series.title());
            }
            SeriesFormKind::AddCurrentBook => {
                let root = self.series_root()?;
                let project_id = self.app.get_project()?.id;
                let mut series = story_series::SeriesStore::open(&root)?;
                let book =
                    series.add_book(project_id, self.app.project_root(), &values[0], None)?;
                self.selected_series_root = Some(root);
                self.series_reference_view = false;
                self.selected = 0;
                self.switch(Workspace::Series);
                self.message = format!("Added current project as '{}'", book.title);
            }
            SeriesFormKind::NewBook => self.create_series_book(&values[0], &values[1])?,
            SeriesFormKind::CreateStoryLink => {
                let source = *entities.first().ok_or("choose a source entity")?;
                let target = *entities.get(1).ok_or("choose a target entity")?;
                let kind = parse_terminal_link_kind(&values[0])?;
                self.app.create_story_link(&story_core::StoryLink {
                    id: story_core::LinkId::new(),
                    source,
                    source_anchor: None,
                    target,
                    target_anchor: None,
                    kind,
                    label: values.get(1).cloned().unwrap_or_default(),
                })?;
                let source_name = entity_choices
                    .iter()
                    .find(|(_, candidate)| *candidate == source)
                    .map(|(name, _)| name.as_str())
                    .unwrap_or("selected source");
                let target_name = entity_choices
                    .iter()
                    .find(|(_, candidate)| *candidate == target)
                    .map(|(name, _)| name.as_str())
                    .unwrap_or("selected target");
                self.message = format!(
                    "Created {} relationship: {} → {}",
                    kind.as_str(),
                    source_name,
                    target_name
                );
            }
            SeriesFormKind::CreateCrossReference => {
                let source = *entities.first().ok_or("open a source Scene")?;
                let target = *entities.get(1).ok_or("choose a target item")?;
                if !matches!(source, story_core::EntityRef::Scene(_))
                    || !matches!(
                        target,
                        story_core::EntityRef::Scene(_) | story_core::EntityRef::Structural(_)
                    )
                {
                    return Err("cross-references require a source Scene and a target Scene, Chapter, or Section".into());
                }
                let source_passage_data = if let Some(passage) = source_passage {
                    let buffer = self.editor.get_buffer(&passage.buffer_id).ok_or(
                        "the source manuscript buffer closed; no cross-reference was created",
                    )?;
                    if buffer.revision != passage.buffer_revision
                        || self.focused_scene_id() != Some(passage.scene_id)
                        || passage.scene_id
                            != match source {
                                story_core::EntityRef::Scene(id) => id,
                                _ => unreachable!(),
                            }
                    {
                        return Err("the selected source passage changed while the cross-reference form was open; select it again".into());
                    }
                    self.persist_manuscript_buffer(&passage.buffer_id)?;
                    Some(passage.clone())
                } else {
                    None
                };
                let target_passage = if let Some(quote) =
                    values.first().filter(|quote| !quote.is_empty())
                {
                    let story_core::EntityRef::Scene(target_scene) = target else {
                        return Err(
                            "an exact destination passage can only be used with a Scene target"
                                .into(),
                        );
                    };
                    let target_buffer_id = format!("scene:{target_scene}");
                    let target_text = if self.editor.get_buffer(&target_buffer_id).is_some() {
                        self.persist_manuscript_buffer(&target_buffer_id)?;
                        self.editor
                            .get_buffer(&target_buffer_id)
                            .ok_or("the target manuscript buffer closed before its passage could be anchored")?
                            .lines()
                            .join("\n")
                    } else {
                        self.app.load_scene_text(target_scene)?.0
                    };
                    let mut matches = target_text.match_indices(quote);
                    let Some((start, _)) = matches.next() else {
                        return Err(
                            "the exact target passage was not found in the destination Scene"
                                .into(),
                        );
                    };
                    if matches.next().is_some() {
                        return Err("the target passage occurs more than once; enter a longer distinctive phrase".into());
                    }
                    let end = start + quote.len();
                    let prefix = target_text[..start]
                        .graphemes(true)
                        .rev()
                        .take(3)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect::<String>();
                    let suffix = target_text[end..]
                        .graphemes(true)
                        .take(3)
                        .collect::<String>();
                    Some((target_scene, start, end, quote.clone(), prefix, suffix))
                } else {
                    None
                };
                // Validate both manuscript locations before creating either
                // durable passage anchor. A stale source or ambiguous target
                // must leave the project's link and anchor data untouched.
                let source_anchor = if let Some(passage) = source_passage_data {
                    Some(self.app.create_passage_anchor(
                        passage.scene_id,
                        passage.start_byte,
                        passage.end_byte,
                        &passage.quote,
                        &passage.prefix,
                        &passage.suffix,
                    )?)
                } else {
                    None
                };
                let target_anchor =
                    if let Some((scene, start, end, quote, prefix, suffix)) = target_passage {
                        Some(self.app.create_passage_anchor(
                            scene,
                            start as u64,
                            end as u64,
                            &quote,
                            &prefix,
                            &suffix,
                        )?)
                    } else {
                        None
                    };
                self.app.create_story_link(&story_core::StoryLink {
                    id: story_core::LinkId::new(),
                    source,
                    source_anchor,
                    target,
                    target_anchor,
                    kind: story_core::LinkKind::Navigates,
                    label: values.get(1).cloned().unwrap_or_default(),
                })?;
                let target_name = entity_choices
                    .iter()
                    .find(|(_, candidate)| *candidate == target)
                    .map(|(name, _)| name.as_str())
                    .unwrap_or("selected Scene");
                self.message = format!("Created publication cross-reference to {target_name}");
            }
            SeriesFormKind::DeleteStoryLink => {
                let source = *entities.first().ok_or("choose a source entity")?;
                let target = *entities.get(1).ok_or("choose a target entity")?;
                let kind = parse_terminal_link_kind(&values[0])?;
                let matching = self
                    .app
                    .outgoing_links(source)?
                    .into_iter()
                    .filter(|link| link.target == target && link.kind == kind)
                    .collect::<Vec<_>>();
                let [link] = matching.as_slice() else {
                    return Err(if matching.is_empty() {
                        "no matching story relationship exists".into()
                    } else {
                        "multiple matching links exist; inspect them by link ID in the CLI".into()
                    });
                };
                self.app.delete_story_link(link.id)?;
                self.message = format!("Removed {} relationship", kind.as_str());
            }
            SeriesFormKind::SetStoryStart => {
                let fields = values[0].split_whitespace().collect::<Vec<_>>();
                if fields.len() != 2 {
                    return Err("use YYYY-MM-DD HH:MM for the fictional start date and time".into());
                }
                let date = fields[0].split('-').collect::<Vec<_>>();
                let clock = fields[1].split(':').collect::<Vec<_>>();
                if date.len() != 3 || clock.len() != 2 {
                    return Err("use YYYY-MM-DD HH:MM for the fictional start date and time".into());
                }
                let origin = story_core::StoryCalendarOrigin::new(
                    date[0].parse()?,
                    date[1].parse()?,
                    date[2].parse()?,
                    clock[0].parse()?,
                    clock[1].parse()?,
                )?;
                self.app.set_story_calendar_origin(origin)?;
                self.message = format!(
                    "Story calendar starts at {}",
                    origin.format_time(story_core::StoryTime::exact(0))
                );
            }
            SeriesFormKind::SetStoryDeadline => {
                let name = values[0].trim();
                let calendar_time = values[1].trim();
                if name.is_empty() {
                    return Err("deadline name cannot be empty".into());
                }
                let preferences = self.app.chronology_preferences()?;
                let origin = preferences
                    .calendar_origin
                    .ok_or("set the story start date/time first")?;
                if origin.parse_time(calendar_time)?.precision != story_core::TimePrecision::Exact {
                    return Err("deadlines require an exact YYYY-MM-DD HH:MM value".into());
                }
                self.app.set_story_deadline(story_app::StoryDeadline {
                    name: name.into(),
                    calendar_time: calendar_time.into(),
                })?;
                self.message = format!("Saved story deadline “{name}” at {calendar_time}");
            }
            SeriesFormKind::SetActiveStoryDeadline => {
                let name = values[0].trim();
                let mut preferences = self.app.chronology_preferences()?;
                if !preferences
                    .deadlines
                    .iter()
                    .any(|deadline| deadline.name == name)
                {
                    return Err(format!("no configured story deadline named {name:?}").into());
                }
                preferences.active_deadline = Some(name.to_owned());
                self.app.set_chronology_preferences(preferences)?;
                self.message = format!("Active story deadline: {name}");
            }
            SeriesFormKind::CreateWritingGoal => {
                let title = values[0].trim();
                let target_words = values[3]
                    .parse::<i64>()
                    .map_err(|_| "target words must be a whole number")?;
                let baseline_words = values[4]
                    .parse::<i64>()
                    .map_err(|_| "baseline words must be a whole number")?;
                if target_words <= 0 || baseline_words < 0 {
                    return Err("target must be positive and baseline cannot be negative".into());
                }
                let success_metric = values[6].trim().to_ascii_lowercase();
                if !matches!(success_metric.as_str(), "raw" | "real") {
                    return Err("success metric must be raw or real".into());
                }
                let scope_scene_id = match values[7].trim().to_ascii_lowercase().as_str() {
                    "project" => None,
                    "current scene" | "scene" => Some(
                        self.focused_scene_id()
                            .or_else(|| self.active_scene())
                            .ok_or("open or select a Scene for a scene-scoped goal")?,
                    ),
                    _ => return Err("scope must be project or current scene".into()),
                };
                let id = self
                    .app
                    .create_writing_goal(&story_storage::NewWritingGoal {
                        title: title.to_owned(),
                        scope_scene_id,
                        start_date: values[1].trim().to_owned(),
                        end_date: values[2].trim().to_owned(),
                        target_words,
                        baseline_words,
                        time_zone: values[5].trim().to_owned(),
                        word_count_policy: "unicode-word-boundaries".into(),
                        success_metric,
                    })?;
                self.message = format!("Created writing goal {title} · {id}");
            }
            SeriesFormKind::CreateTimedStoryEvent => {
                let event = story_core::StoryEvent {
                    id: story_core::EventId::new(),
                    title: values[0].trim().to_owned(),
                    description: String::new(),
                    start: parse_story_time_input(&values[1])?,
                    end: parse_story_time_input(&values[2])?,
                    source_time_text: values[3].trim().to_owned(),
                };
                self.app.add_story_event(&event)?;
                // Event creation is available from Analysis while the author
                // may be working in Timeline, the manuscript, or another
                // pane. Do not steal that workspace just to select the new
                // event: Timeline should refresh from the shared project
                // state, and manuscript focus/buffer identity must remain
                // untouched.
                if self.workspace == Workspace::StoryBible {
                    self.selected = self.app.list_characters()?.len()
                        + self.app.list_locations()?.len()
                        + self.app.list_plotlines()?.len()
                        + self
                            .app
                            .list_events()?
                            .iter()
                            .position(|candidate| candidate.id == event.id)
                            .ok_or("created event was not listed")?;
                }
                self.message = format!("Created timed story event {}", event.id);
            }
            SeriesFormKind::EditStoryEventChronology => {
                let id = selected_event.ok_or("choose a story event")?;
                self.app.update_story_event_time(
                    id,
                    parse_story_time_input(&values[0])?,
                    parse_story_time_input(&values[1])?,
                    values[2].trim(),
                )?;
                self.message = format!("Updated story-time bounds for event {id}");
            }
        }
        Ok(())
    }
}

// Entity and event target choices for series, story-link and cross-reference workflows.

pub(super) fn story_link_entity_choices(
    app: &WriterApp,
) -> Result<Vec<(String, story_core::EntityRef)>, Box<dyn std::error::Error>> {
    let mut choices = Vec::new();
    choices.extend(app.list_scenes(false)?.into_iter().map(|item| {
        (
            format!("Scene · {}", item.scene.title),
            story_core::EntityRef::Scene(item.scene.id),
        )
    }));
    choices.extend(app.list_structural_nodes()?.into_iter().filter_map(|item| {
        let kind = match item.kind.as_str() {
            "section" => "Section",
            "chapter" => "Chapter",
            _ => return None,
        };
        Some((
            format!("{kind} · {}", item.title),
            story_core::EntityRef::Structural(item.id),
        ))
    }));
    choices.extend(app.list_characters()?.into_iter().map(|item| {
        (
            format!("Character · {}", item.name),
            story_core::EntityRef::Character(item.id),
        )
    }));
    choices.extend(app.list_plotlines()?.into_iter().map(|item| {
        (
            format!("Plotline · {}", item.name),
            story_core::EntityRef::Plotline(item.id),
        )
    }));
    choices.extend(app.list_research_items()?.into_iter().map(|item| {
        (
            format!("Research · {}", item.title),
            story_core::EntityRef::Research(item.id),
        )
    }));
    choices.extend(app.list_reading_documents()?.into_iter().map(|item| {
        (
            format!("Reference · {}", item.title),
            story_core::EntityRef::Reading(item.id),
        )
    }));
    choices.sort_by_key(|(label, _)| label.to_lowercase());
    Ok(choices)
}

pub(super) fn story_link_scene_choices(
    app: &WriterApp,
    source: story_core::SceneId,
) -> Result<Vec<(String, story_core::EntityRef)>, Box<dyn std::error::Error>> {
    let mut choices = app
        .list_scenes(false)?
        .into_iter()
        .filter(|item| item.scene.id != source)
        .map(|item| {
            (
                format!("Scene · {}", item.scene.title),
                story_core::EntityRef::Scene(item.scene.id),
            )
        })
        .collect::<Vec<_>>();
    choices.extend(app.list_structural_nodes()?.into_iter().filter_map(|item| {
        let kind = match item.kind.as_str() {
            "section" => "Section",
            "chapter" => "Chapter",
            _ => return None,
        };
        Some((
            format!("{kind} · {}", item.title),
            story_core::EntityRef::Structural(item.id),
        ))
    }));
    choices.sort_by_key(|(label, _)| label.to_lowercase());
    Ok(choices)
}

pub(super) fn filtered_story_link_choices(
    form: &SeriesActionForm,
) -> Vec<&(String, story_core::EntityRef)> {
    let filter = form.input.trim().to_lowercase();
    form.entity_choices
        .iter()
        .filter(|(label, _)| filter.is_empty() || label.to_lowercase().contains(&filter))
        .collect()
}

pub(super) fn filtered_story_event_choices(
    form: &SeriesActionForm,
) -> Vec<&(String, story_core::EventId)> {
    let filter = form.input.trim().to_lowercase();
    form.event_choices
        .iter()
        .filter(|(label, _)| filter.is_empty() || label.to_lowercase().contains(&filter))
        .collect()
}

pub(super) fn parse_terminal_link_kind(
    value: &str,
) -> Result<story_core::LinkKind, Box<dyn std::error::Error>> {
    Ok(match value {
        "related" => story_core::LinkKind::Related,
        "cites" => story_core::LinkKind::Cites,
        "transcludes" => story_core::LinkKind::Transcludes,
        "includes" => story_core::LinkKind::Includes,
        "navigates" => story_core::LinkKind::Navigates,
        _ => return Err(format!("unknown link kind: {value}").into()),
    })
}

fn parse_pipe_fields<'a>(
    input: &'a str,
    expected: usize,
    usage: &str,
) -> Result<Vec<&'a str>, Box<dyn std::error::Error>> {
    let values = input.split('|').map(str::trim).collect::<Vec<_>>();
    if values.len() != expected || values.iter().any(|value| value.is_empty()) {
        return Err(usage.into());
    }
    Ok(values)
}

impl AppState {
    pub(super) fn dispatch_legacy_series_command(
        &mut self,
        cmd: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if cmd == "series-open" {
            self.scrivener_import_state.clear();
            self.series_reference_view = false;
            self.series_removed_books_view = false;
            self.selected = 0;
            self.switch(Workspace::Series);
            self.message =
                "Series Books · Enter opens a book · Ctrl+/ opens File and Series actions".into();
            return Ok(true);
        }
        if cmd == "series-remove-selected-book" {
            if self.workspace != Workspace::Series
                || self.series_reference_view
                || self.series_removed_books_view
            {
                return Err("Open the active Series Books list and select a book first".into());
            }
            let (book, _) = self
                .series_books()?
                .get(self.selected)
                .cloned()
                .ok_or("Select a book to remove from the series")?;
            self.selected_series_root = Some(self.series_root()?);
            self.destructive_actions.set_series_book(book.clone());
            self.message = format!(
                "Remove '{}' from this series? Its project and manuscript will be kept.",
                book.title
            );
            return Ok(true);
        }
        if cmd == "series-removed-books" {
            let root = self.series_root()?;
            self.selected_series_root = Some(root);
            self.series_reference_view = false;
            self.series_removed_books_view = true;
            self.scrivener_import_state.clear();
            self.selected = 0;
            self.switch(Workspace::Series);
            self.message = "Removed Books · projects and manuscript files are preserved · Enter restores the selected membership".into();
            return Ok(true);
        }
        if cmd == "series-restore-selected-book" {
            if self.workspace != Workspace::Series || !self.series_removed_books_view {
                return Err("Show Removed Books first".into());
            }
            let root = self.series_root()?;
            let mut series = story_series::SeriesStore::open(&root)?;
            let book = series
                .list_removed_books()?
                .get(self.selected)
                .cloned()
                .ok_or("Select a removed book to restore")?;
            series.restore_book(book.id)?;
            self.series_removed_books_view = false;
            self.selected_series_root = Some(root);
            self.selected = 0;
            self.message = format!(
                "Restored '{}' to the series · original position retained",
                book.title
            );
            return Ok(true);
        }
        if let Some(arguments) = cmd.strip_prefix("series-create ") {
            let fields =
                parse_pipe_fields(arguments, 2, "use series-create <directory> | <title>")?;
            let root = PathBuf::from(fields[0]);
            let series = story_series::SeriesStore::create(&root, fields[1])?;
            self.selected_series_root = Some(series.root().to_owned());
            self.series_reference_view = false;
            self.scrivener_import_state.clear();
            self.selected = 0;
            self.switch(Workspace::Series);
            self.message = format!(
                "Created series '{}' · import books or create Book 3 from the Series menu",
                series.title()
            );
            return Ok(true);
        }
        if let Some(root) = cmd.strip_prefix("series-select ") {
            let root = PathBuf::from(root.trim());
            let series = story_series::SeriesStore::open(&root)?;
            self.selected_series_root = Some(series.root().to_owned());
            self.series_reference_view = false;
            self.scrivener_import_state.clear();
            self.selected = 0;
            self.switch(Workspace::Series);
            self.message = format!("Selected series '{}' · Enter opens a book", series.title());
            return Ok(true);
        }
        if let Some(title) = cmd.strip_prefix("series-add-current ") {
            let root = self.series_root()?;
            let project_id = self.app.get_project()?.id;
            let mut series = story_series::SeriesStore::open(&root)?;
            let book = series.add_book(project_id, self.app.project_root(), title.trim(), None)?;
            self.selected_series_root = Some(root);
            self.series_reference_view = false;
            self.scrivener_import_state.clear();
            self.selected = 0;
            self.switch(Workspace::Series);
            self.message = format!("Added current project as '{}'", book.title);
            return Ok(true);
        }
        if let Some(arguments) = cmd.strip_prefix("series-import ") {
            let fields = parse_pipe_fields(
                arguments,
                3,
                "use series-import <.scriv path> | <book folder> | <book title>",
            )?;
            self.start_scrivener_import(
                PathBuf::from(fields[0]),
                fields[1].to_owned(),
                fields[2].to_owned(),
            )?;
            return Ok(true);
        }
        if let Some(arguments) = cmd.strip_prefix("series-new-book ") {
            let fields = parse_pipe_fields(
                arguments,
                2,
                "use series-new-book <book folder> | <book title>",
            )?;
            self.create_series_book(fields[0], fields[1])?;
            return Ok(true);
        }
        if cmd == "series-references" {
            self.list_series_references()?;
            return Ok(true);
        }
        Ok(false)
    }
}
