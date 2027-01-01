use super::*;

pub(crate) fn workspace_items(s: &AppState) -> Vec<String> {
    if s.workspace == Workspace::Series {
        if let Some(wizard) = s.scrivener_import.as_ref() {
            return wizard
                .inventory
                .items
                .iter()
                .map(|item| {
                    let path = scrivener_binder_path(&wizard.inventory.items, item);
                    let decision =
                        wizard.plan.decisions.iter().find(|decision| {
                            decision.source_document_id == item.source_document_id
                        });
                    let mapping = decision.map_or("unmapped", |decision| {
                        if !decision.include_in_import {
                            "excluded"
                        } else {
                            match decision.destination_kind {
                                story_import::ScrivenerDestinationKind::Unmapped => "unmapped",
                                story_import::ScrivenerDestinationKind::Section => "section",
                                story_import::ScrivenerDestinationKind::Chapter => "chapter",
                                story_import::ScrivenerDestinationKind::Scene => "scene",
                                story_import::ScrivenerDestinationKind::FrontMatter => {
                                    "front matter"
                                }
                                story_import::ScrivenerDestinationKind::BackMatter => "back matter",
                                story_import::ScrivenerDestinationKind::Research => "research",
                                story_import::ScrivenerDestinationKind::Skip => "skip",
                            }
                        }
                    });
                    format!(
                        "{} · {} · {} · {} characters",
                        path,
                        item.type_code.as_deref().unwrap_or("unknown type"),
                        mapping,
                        item.content_markdown
                            .as_ref()
                            .map_or(0, |text| text.chars().count())
                    )
                })
                .collect();
        }
        if s.series_reference_view {
            return s
                .series_references
                .iter()
                .map(|reference| {
                    format!(
                        "{} · {} · {} characters · read-only",
                        reference.book_title,
                        reference.document_title,
                        reference.content.chars().count()
                    )
                })
                .collect();
        }
        if s.series_removed_books_view {
            return match s.series_root() {
                Ok(root) => story_series::SeriesStore::open(&root)
                    .and_then(|series| series.list_removed_books())
                    .map(|books| {
                        books
                            .into_iter()
                            .map(|book| {
                                format!(
                                    "{} · removed from series · project retained · original position {}",
                                    book.title,
                                    book.position + 1
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_else(|error| vec![format!("Could not list removed books: {error}")]),
                Err(error) => vec![format!("Could not open series: {error}")],
            };
        }
        let current_project = s.app.get_project().ok().map(|project| project.id);
        return match s.series_books() {
            Ok(books) if books.is_empty() => vec![
                "No books in this series · use Ctrl+/ → Series → Import Scrivener Book or New Book"
                    .into(),
            ],
            Ok(books) => books
                .into_iter()
                .map(|(book, path)| {
                    let current = if Some(book.project_id) == current_project {
                        " · open"
                    } else {
                        ""
                    };
                    format!("{}{} · {}", book.title, current, path.display())
                })
                .collect(),
            Err(_) => vec![
                "No series selected · use Ctrl+/ → Series → Select Series or Create Series".into(),
            ],
        };
    }
    let status_definitions = s.app.list_manuscript_statuses().unwrap_or_default();
    match s.workspace {
        Workspace::Dashboard if s.scenes.is_empty() => vec![
            format!(
                "{} book · project type can be changed from File → Book Type…",
                book_type_label(
                    s.app
                        .get_project()
                        .map_or(story_core::BookType::Fiction, |project| project.book_type)
                )
            ),
            "Start Writing · create a chapter and first scene".into(),
            "Open or Import · bring in an existing manuscript".into(),
            "Guided Tutorial · start or resume in a disposable sample project".into(),
            "Advanced Tools · search registered commands".into(),
            "Offline Help · workflows and shortcuts".into(),
        ],
        Workspace::Dashboard => vec![
            format!(
                "{} book · project type can be changed from File → Book Type…",
                book_type_label(
                    s.app
                        .get_project()
                        .map_or(story_core::BookType::Fiction, |project| project.book_type)
                )
            ),
            format!("{} scenes", s.scenes.len()),
            format!(
                "{} drafted",
                s.scenes
                    .iter()
                    .filter(|x| matches!(x.2, SceneStatus::DraftComplete | SceneStatus::Complete))
                    .count()
            ),
            format!("{} words", s.scenes.iter().map(|x| x.3).sum::<u32>()),
            "Guided Tutorial · start or resume in a disposable sample project".into(),
        ],
        Workspace::Outline => outline_workspace_items(s),
        Workspace::Cards => scene_card_ids(s)
            .into_iter()
            .filter_map(|id| {
                let row = s.app.get_scene(id).ok()?;
                let included = s.app.scene_is_included(id).unwrap_or(true);
                let chapter = row
                    .chapter_id
                    .and_then(|id| {
                        s.app
                            .list_structural_nodes()
                            .ok()?
                            .into_iter()
                            .find(|node| node.id == id)
                    })
                    .map_or_else(|| "Unplaced".to_owned(), |node| node.title);
                if s.removed_scenes_list {
                    return Some(format!(
                        "Removed · {}\n{} · {} · {} words",
                        chapter,
                        row.scene.title,
                        manuscript_status_label(row.scene.status, &status_definitions),
                        row.actual_words
                    ));
                }
                Some(format!(
                    "{} · {}\n{} · {} · {} words",
                    if included { "Included" } else { "Excluded" },
                    chapter,
                    row.scene.title,
                    manuscript_status_label(row.scene.status, &status_definitions),
                    row.actual_words
                ))
            })
            .collect(),
        Workspace::Search => search_workspace_items_for_pane(s, s),
        Workspace::Editor => Vec::new(),
        Workspace::Characters => {
            if s.focused_registered_pane()
                .is_some_and(|pane| pane.source_key.starts_with("workspace:character-scenes:"))
            {
                character_scene_rows(s)
            } else if s
                .focused_registered_pane()
                .is_some_and(|pane| pane.source_key == "workspace:character-matrix")
            {
                character_matrix_rows(s)
            } else {
                character_workspace_rows(s)
            }
        }
        Workspace::CharacterReference => character_reference_text(&s.app, s.focused_scene_id())
            .lines()
            .map(str::to_owned)
            .collect(),
        Workspace::PlotGrid => plot_grid_rows(s),
        Workspace::StoryBible => {
            let mut rows = Vec::new();
            rows.extend(
                s.app
                    .list_characters()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|c| format!("Character · {}", c.name)),
            );
            rows.extend(
                s.app
                    .list_locations()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|location| format!("Location · {}", location.name)),
            );
            rows.extend(
                s.app
                    .list_plotlines()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|p| format!("Plotline · {}", p.name)),
            );
            rows.extend(
                s.app
                    .list_events()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|e| format!("Event · {} · {}", e.title, e.source_time)),
            );
            rows.extend(
                s.app
                    .list_approved_knowledge_claims()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|claim| {
                        format!(
                            "Approved knowledge · {} · {}: {} · evidence [{}:{} · {}]",
                            claim.kind,
                            claim.name,
                            claim.claim,
                            claim.source_kind,
                            claim.source_id,
                            claim.evidence_quote
                        )
                    }),
            );
            rows.extend(
                s.app
                    .list_story_objects()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|object| format!("Object · {}", object.name)),
            );
            rows
        }
        Workspace::Timeline => {
            if !s
                .app
                .chronology_preferences()
                .map(|preferences| preferences.enabled)
                .unwrap_or(false)
            {
                vec!["Chronology is disabled for this book · use `chronology on` to enable".into()]
            } else {
                timeline_workspace_rows_for_state(s, s.selected)
            }
        }
        Workspace::Analytics => analytics_workspace_items(s, s.focused_registered_pane()),
        Workspace::Research if s.proposal_review_active => s.proposal_review_rows.clone(),
        Workspace::Research => s
            .app
            .list_research_items()
            .unwrap_or_default()
            .into_iter()
            .map(|r| {
                format!(
                    "{}   {}   {}",
                    r.title,
                    r.media_type,
                    r.source_path.unwrap_or_default()
                )
            })
            .collect(),
        Workspace::Issues => s
            .app
            .list_issues()
            .unwrap_or_default()
            .into_iter()
            .map(|i| format!("[{}] {}   ({} scenes)", i.status, i.title, i.scene_count))
            .collect(),
        Workspace::Reading => s
            .listed_reading_documents()
            .unwrap_or_default()
            .into_iter()
            .map(|r| format!("{}   {}", r.title, r.media_type))
            .collect(),
        Workspace::Revisions => revision_items(s)
            .into_iter()
            .map(|(scene, snapshot)| {
                let title = s
                    .scenes
                    .iter()
                    .find(|row| row.0 == scene)
                    .map(|row| row.1.as_str())
                    .unwrap_or("Unknown scene");
                // Keep the author-facing history useful at ordinary terminal
                // widths. Stable UUIDs and raw Unix timestamps belong in
                // diagnostics, not ahead of the snapshot label where they can
                // truncate the information the author needs to choose a
                // revision.
                format!("{}  ·  {}", title, snapshot.label)
            })
            .collect(),
        Workspace::Assemblies => s
            .app
            .list_assemblies()
            .unwrap_or_default()
            .into_iter()
            .map(|assembly| {
                let count = s
                    .app
                    .list_assembly_items(assembly.id)
                    .map_or(0, |items| items.len());
                format!("{} · {} content items", assembly.title, count)
            })
            .collect(),
        Workspace::Series => unreachable!("series workspace rows are rendered above"),
        Workspace::PlanningBoards => {
            if let Some(board) = s.planning_board_id {
                s.app
                    .list_planning_board_items(board)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|item| {
                        format!(
                            "{} · {} {} · ({:.1}, {:.1}) · {}",
                            item.id, item.entity_kind, item.entity_id, item.x, item.y, item.note
                        )
                    })
                    .collect()
            } else {
                s.app
                    .list_planning_boards()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|board| format!("{} · {}", board.id, board.title))
                    .collect()
            }
        }
    }
}
