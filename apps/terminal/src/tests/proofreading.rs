use super::*;

#[test]
fn scene_language_command_sets_override_and_restores_inheritance() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Language"), "Language").unwrap();
    app.set_project_language("it-IT").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let chapter_text = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (empty, hash) = app.load_scene_text(scene).unwrap();
    assert!(empty.is_empty());
    app.save_scene_text(scene, Some(&hash), "Dialog: Bonjour")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command(&format!("scene-language {scene} fr-FR"))
        .unwrap();
    assert!(state.message.contains("fr-FR (override)"));
    state
        .execute_legacy_palette_command(&format!("scene-language {scene} inherit"))
        .unwrap();
    assert!(state.message.contains("it-IT (inherited)"));
    let record = state.app.get_scene(scene).unwrap();
    assert_eq!(record.scene.language_code, None);
    assert_eq!(state.app.get_project().unwrap().language_code, "it-IT");
    state
        .execute_legacy_palette_command(&format!("content-language {chapter_text} fr-FR"))
        .unwrap();
    assert!(state.message.contains("fr-FR (override)"));
    state
        .execute_legacy_palette_command(&format!("content-language {chapter_text} inherit"))
        .unwrap();
    assert!(state.message.contains("it-IT (inherited)"));
    state
        .execute_legacy_palette_command(&format!("passage-language {scene} 8 15 fr-FR"))
        .unwrap();
    assert!(state.message.contains("fr-FR"));
    state
        .execute_legacy_palette_command(&format!("passage-languages {scene}"))
        .unwrap();
    assert!(state.message.contains("Bonjour"), "{}", state.message);
    let (text, hash) = state.app.load_scene_text(scene).unwrap();
    assert_eq!(text, "Dialog: Bonjour");
    state
        .app
        .save_scene_text(scene, Some(&hash), "한국어")
        .unwrap();
    state
        .execute_legacy_palette_command(&format!(
            "scene-word-count-policy {scene} script-graphemes"
        ))
        .unwrap();
    assert_eq!(state.app.get_scene(scene).unwrap().actual_words, 3);
    state.open_scene(scene).unwrap();
    assert_eq!(state.count_words_for_project("한국어"), 3);
    state
        .execute_legacy_palette_command(&format!("scene-word-count-policy {scene} inherit"))
        .unwrap();
    assert_eq!(state.app.get_scene(scene).unwrap().actual_words, 1);
    assert_eq!(state.count_words_for_project("한국어"), 1);
}

#[test]
fn spelling_activity_closes_without_replacing_author_panes_and_refuses_a_full_layout() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let executable = root.path().join("mock-aspell");
    fs::write(&executable, "#!/bin/sh\ncat >/dev/null\nprintf 'Baad\\n'\n").unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Baad weather.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 240,
        height: 60,
    });
    let origin = state.focused_pane_id();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let peer = state
        .pane_states
        .panes_mut()
        .iter_mut()
        .find(|pane| pane.pane_id != origin)
        .unwrap();
    peer.source_key = format!("scene:{scene}");
    peer.scene_id = Some(scene);
    peer.cursor = (0, 4);
    peer.editor_selection = Some((0, 2));
    let original_panes = state
        .pane_states
        .panes()
        .iter()
        .map(|pane| {
            (
                pane.pane_id,
                pane.source_key.clone(),
                pane.cursor,
                pane.editor_selection,
            )
        })
        .collect::<Vec<_>>();
    let original_layout = state.pane_layout.clone().unwrap();

    for maximize in [false, true] {
        state
            .start_spelling_review_with_engine(UnicodeInspectionScope::CurrentDocument, &executable)
            .unwrap();
        let review = state.focused_registered_pane().unwrap();
        assert_ne!(review.pane_id, origin);
        assert!(review.spelling.is_some());
        assert_eq!(state.focused_pane_id(), review.pane_id);
        let source = state.pane_states.get(origin).unwrap();
        assert_eq!(source.cursor, original_panes[0].2);
        assert_eq!(source.editor_selection, original_panes[0].3);
        assert_eq!(
            source.proofreading_highlight,
            Some(ProofreadingHighlight {
                start_byte: 0,
                end_byte: 4,
                buffer_revision: state
                    .editor
                    .get_buffer(&format!("scene:{scene}"))
                    .unwrap()
                    .revision,
            })
        );
        assert_eq!(state.selected_scene(), "Spell Check > Opening");
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let screen = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(screen.contains("Spell Check > Opening"), "{screen}");
        assert!(screen.contains("Esc closes"), "{screen}");
        assert!(!screen.contains("No manuscript open"), "{screen}");
        if maximize {
            state
                .execute_legacy_palette_command("window-maximize")
                .unwrap();
        }
        handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
        assert_eq!(state.focused_pane_id(), origin);
        let layout = state.pane_layout.as_ref().unwrap();
        assert_eq!(layout.panes(), original_layout.panes());
        assert_eq!(
            layout.rectangles(
                state.pane_states.focused_id(),
                state.pane_layout_state.bounds(),
                18,
                6
            ),
            original_layout.rectangles(
                state.pane_states.focused_id(),
                state.pane_layout_state.bounds(),
                18,
                6
            )
        );
        for pane in original_layout.panes() {
            assert_eq!(layout.number(pane), original_layout.number(pane));
        }
        assert_eq!(
            state
                .pane_states
                .panes()
                .iter()
                .map(|pane| {
                    (
                        pane.pane_id,
                        pane.source_key.clone(),
                        pane.cursor,
                        pane.editor_selection,
                    )
                })
                .collect::<Vec<_>>(),
            original_panes
        );
        assert_eq!(
            state
                .editor
                .get_buffer(&format!("scene:{scene}"))
                .unwrap()
                .join("\n"),
            "Baad weather."
        );
    }

    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let author_panes = state
        .pane_states
        .panes()
        .iter()
        .map(|pane| (pane.pane_id, pane.source_key.clone()))
        .collect::<Vec<_>>();
    assert_eq!(author_panes.len(), 4);
    let error = state
        .start_spelling_review_with_engine(UnicodeInspectionScope::CurrentDocument, &executable)
        .unwrap_err();
    assert!(
        error.to_string().contains("Could not open Spell Check"),
        "{error}"
    );
    assert_eq!(state.focused_pane_id(), origin);
    assert_eq!(
        state
            .pane_states
            .panes()
            .iter()
            .map(|pane| (pane.pane_id, pane.source_key.clone()))
            .collect::<Vec<_>>(),
        author_panes
    );
    assert!(
        state
            .pane_states
            .panes()
            .iter()
            .all(|pane| pane.spelling.is_none())
    );
}

#[test]
fn spelling_broader_scope_corrects_an_unopened_crlf_scene() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let executable = root.path().join("mock-aspell");
    fs::write(&executable, "#!/bin/sh\ncat >/dev/null\nprintf 'Baad\\n'\n").unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, prose_hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(prose, Some(&prose_hash), "Café\r\nBaad prose")
        .unwrap();
    let (_, hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&hash), "Café\r\nBaad weather")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    assert_eq!(
        state.spelling_source_text(None, Some(prose)).unwrap(),
        "Café\nBaad prose"
    );
    state
        .start_spelling_review_with_engine(UnicodeInspectionScope::EntireManuscript, &executable)
        .unwrap();
    for _ in 0..3 {
        if state
            .focused_registered_pane()
            .unwrap()
            .spelling
            .as_ref()
            .unwrap()
            .scene_id
            == Some(second)
        {
            break;
        }
        state.select_spelling_document(true);
    }
    assert_eq!(
        state
            .focused_registered_pane()
            .unwrap()
            .spelling
            .as_ref()
            .unwrap()
            .scene_id,
        Some(second)
    );
    state.jump_to_selected_spelling_occurrence().unwrap();
    assert!(
        state.message.contains("Highlighted spelling occurrence"),
        "{}",
        state.message
    );
    state.apply_selected_spelling_replacement("Good").unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{second}"))
            .unwrap()
            .join("\n"),
        "Café\nGood weather"
    );
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{second}"))
            .unwrap()
            .dirty
    );
    assert_eq!(
        state.app.load_scene_text(second).unwrap().0,
        "Café\r\nBaad weather"
    );
}

#[test]
fn spelling_review_highlight_is_owned_by_its_second_source_pane() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let executable = root.path().join("mock-aspell");
    fs::write(
            &executable,
            "#!/bin/sh\ntext=$(cat)\ncase \"$*\" in *pipe*) case \"$text\" in *Baad*) echo '& Baad 4 1: bad, bead';; esac;; *) case \"$text\" in *Baad*) echo Baad;; esac;; esac\n",
        )
        .unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Baad weather.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let pane_one = state.focused_pane_id();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let pane_two = state
        .pane_states
        .panes()
        .iter()
        .find(|pane| pane.pane_id != pane_one)
        .unwrap()
        .pane_id;
    assert!(state.focus_manual_pane(pane_two));
    state.open_scene(scene).unwrap();
    state
        .start_spelling_review_with_engine(UnicodeInspectionScope::CurrentDocument, &executable)
        .unwrap();
    let review_id = state.focused_pane_id();
    assert_eq!(state.focused_pane_id(), review_id);
    let source_pane = state.pane_states.get(pane_two).unwrap();
    let highlight = source_pane
        .proofreading_highlight
        .expect("Spell Check stores the source highlight in its originating pane");
    assert_eq!((highlight.start_byte, highlight.end_byte), (0, 4));
    let lines =
        inactive_editor_render_lines(&mut state.editor, &state.editor_preferences, source_pane)
            .unwrap();
    let span = lines[0]
        .spans
        .iter()
        .find(|span| span.content.as_ref() == "Baad")
        .unwrap();
    assert_eq!(span.style.bg, Some(Color::Yellow));
}

#[test]
fn spelling_review_highlight_is_visible_in_the_first_pane_frame() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let executable = root.path().join("mock-aspell");
    fs::write(
            &executable,
            "#!/bin/sh\ntext=$(cat)\ncase \"$*\" in *pipe*) case \"$text\" in *Baad*) echo '& Baad 4 1: bad';; esac;; *) case \"$text\" in *Baad*) echo Baad;; esac;; esac\n",
        )
        .unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let text = (1..=40)
        .map(|line| format!("A correctly spelled line {line}."))
        .chain(std::iter::once("Baad word.".to_owned()))
        .collect::<Vec<_>>()
        .join("\n");
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), &text).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let source_pane_id = state.focused_pane_id();
    state
        .start_spelling_review_with_engine(UnicodeInspectionScope::CurrentDocument, &executable)
        .unwrap();
    assert_ne!(state.focused_pane_id(), source_pane_id);
    state.jump_to_selected_spelling_occurrence().unwrap();

    let backend = ratatui::backend::TestBackend::new(100, 32);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let buffer = terminal.backend().buffer();
    let found = (0..buffer.area.height).any(|y| {
        (0..buffer.area.width.saturating_sub(3)).any(|x| {
            let matches = ["B", "a", "a", "d"]
                .iter()
                .enumerate()
                .all(|(offset, expected)| buffer[(x + offset as u16, y)].symbol() == *expected);
            matches && buffer[(x, y)].bg == Color::Yellow
        })
    });
    assert!(
        found,
        "full pane renderer must paint the first pane's followed finding yellow while Spell Check retains focus"
    );
}

#[test]
fn spelling_navigation_follows_each_finding_and_clears_highlight_on_escape() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let executable = root.path().join("mock-aspell");
    fs::write(
            &executable,
            "#!/bin/sh\ntext=$(cat)\ncase \"$*\" in *pipe*) case \"$text\" in *Baad*) echo '& Baad 4 1: bad, bead';; *Wrng*) echo '& Wrng 4 1: wrong, wring';; esac;; *) case \"$text\" in *Baad*) echo Baad;; esac; case \"$text\" in *Wrng*) echo Wrng;; esac;; esac\n",
        )
        .unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let source = "Baad weather. Wrng night.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let origin = state.focused_pane_id();
    state
        .start_spelling_review_with_engine(UnicodeInspectionScope::CurrentDocument, &executable)
        .unwrap();
    let review_id = state.focused_pane_id();
    assert_ne!(origin, review_id);
    assert_eq!(
        state
            .pane_states
            .get(origin)
            .unwrap()
            .proofreading_highlight
            .map(|range| (range.start_byte, range.end_byte)),
        Some((0, 4))
    );

    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    let second = source.find("Wrng").unwrap();
    let source_pane = state.pane_states.get(origin).unwrap();
    assert_eq!(state.focused_pane_id(), review_id);
    assert_eq!(
        source_pane
            .proofreading_highlight
            .map(|range| (range.start_byte, range.end_byte)),
        Some((second, second + "Wrng".len()))
    );
    let lines =
        inactive_editor_render_lines(&mut state.editor, &state.editor_preferences, source_pane)
            .unwrap();
    let span = lines[0]
        .spans
        .iter()
        .find(|span| span.content.as_ref() == "Wrng")
        .expect("the second finding is rendered in the source pane");
    assert_eq!(span.style.bg, Some(Color::Yellow));

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.message.contains("Activity closed"));
    assert_eq!(state.focused_pane_id(), origin);
    assert!(
        state
            .pane_states
            .get(origin)
            .unwrap()
            .proofreading_highlight
            .is_none(),
        "closing Spell Check removes its transient source highlight; panes: {:?}",
        state
            .pane_states
            .panes()
            .iter()
            .map(|pane| (
                pane.pane_id,
                pane.source_key.clone(),
                pane.proofreading_highlight
            ))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .join("\n"),
        source
    );
}

#[test]
fn spelling_suggestion_dialogue_applies_the_selected_candidate_and_saves() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Baad weather ahead.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let origin_pane_id = state.focused_pane_id();
    state.open_reference_buffer(
        "spellcheck:current".into(),
        Some(scene),
        "Spell Check".into(),
        spelling_review_pane_text(
            "Opening",
            "en-GB",
            &[SpellCheckOccurrence {
                word: "Baad".into(),
                byte_range: 0..4,
                line: 1,
                column: 1,
            }],
        ),
    );
    state.focused_registered_pane_mut().unwrap().spelling = Some(SpellCheckReview {
        document_title: "Opening".into(),
        origin_pane_id,
        highlighted_pane_id: None,
        origin_workspace: Workspace::Editor,
        scene_id: Some(scene),
        content_unit_id: None,
        language: "en-GB".into(),
        spellchecker_executable: "aspell".into(),
        source_text: "Baad weather ahead.".into(),
        occurrences: vec![SpellCheckOccurrence {
            word: "Baad".into(),
            byte_range: 0..4,
            line: 1,
            column: 1,
        }],
        selected: 0,
        selected_action: 0,
        jumped_to_source: false,
        suggestions: vec!["Bad".into(), "Bade".into()],
        selected_suggestion: 0,
        choosing_suggestion: true,
        choosing_scope: false,
        documents: Vec::new(),
        selected_document: 0,
    });
    state.focus_other_pane();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state
            .focused_registered_pane()
            .unwrap()
            .spelling
            .as_ref()
            .unwrap()
            .selected_suggestion,
        1
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .join("\n"),
        "Bade weather ahead."
    );
    let review_pane_id = state.focused_pane_id();
    assert_ne!(review_pane_id, origin_pane_id);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.focused_pane_id(), review_pane_id);
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Bade weather ahead."
    );
    assert_eq!(
        state
            .focused_registered_pane()
            .unwrap()
            .spelling
            .as_ref()
            .unwrap()
            .source_text,
        "Bade weather ahead."
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.focused_pane_id(), origin_pane_id);
    state.save().unwrap();
    drop(state);
    let reopened = WriterApp::open_project(root.path().join("Book")).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Bade weather ahead."
    );
}

#[test]
fn spelling_navigation_preserves_unsaved_source_buffer_and_review_focus() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved manuscript text.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let origin_pane_id = state.focused_pane_id();
    let buffer_id = format!("scene:{scene}");
    let buffer = state.editor.get_buffer_mut(&buffer_id).unwrap();
    buffer.replace_lines(vec!["Baad unsaved text.".into()]);
    buffer.dirty = true;
    state.switch(Workspace::Outline);
    state.open_reference_buffer(
        "spellcheck:current".into(),
        Some(scene),
        "Spell Check".into(),
        "Baad unsaved text.".into(),
    );
    state.focused_registered_pane_mut().unwrap().spelling = Some(SpellCheckReview {
        document_title: "Opening".into(),
        origin_pane_id,
        highlighted_pane_id: None,
        origin_workspace: Workspace::Outline,
        scene_id: Some(scene),
        content_unit_id: None,
        language: "en-GB".into(),
        spellchecker_executable: "aspell".into(),
        source_text: "Baad unsaved text.".into(),
        occurrences: vec![SpellCheckOccurrence {
            word: "Baad".into(),
            byte_range: 0..4,
            line: 1,
            column: 1,
        }],
        selected: 0,
        selected_action: 0,
        jumped_to_source: false,
        suggestions: Vec::new(),
        selected_suggestion: 0,
        choosing_suggestion: false,
        choosing_scope: false,
        documents: Vec::new(),
        selected_document: 0,
    });
    let review_pane_id = state.focused_pane_id();

    state.jump_to_selected_spelling_occurrence().unwrap();

    assert_eq!(state.focused_pane_id(), review_pane_id);
    assert!(state.editor.get_buffer(&buffer_id).unwrap().dirty);
    assert_eq!(
        state.editor.get_buffer(&buffer_id).unwrap().lines(),
        ["Baad unsaved text."]
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Saved manuscript text."
    );
    let author_pane = state
        .pane_states
        .panes()
        .iter()
        .find(|pane| pane.source_key == buffer_id)
        .unwrap();
    assert_eq!(author_pane.editor_selection, None);
    assert_eq!(author_pane.cursor, (0, 0));
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.focused_pane_id(), origin_pane_id);
    assert_eq!(state.workspace, Workspace::Outline);
}

#[test]
fn spelling_source_focus_prefers_origin_when_document_has_multiple_views() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let first = state.focused_pane_id();
    let buffer_id = format!("scene:{scene}");
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    });
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert!(state.focus_manual_pane(2));
    let second = state.focused_pane_id();
    let pane = state.focused_registered_pane_mut().unwrap();
    pane.source_key = buffer_id.clone();
    pane.scene_id = Some(scene);
    assert!(state.focus_manual_pane(first));
    assert!(state.focus_spelling_source_pane(second, &buffer_id));
    assert_eq!(state.focused_pane_id(), second);
}

#[test]
fn spelling_ignore_once_removes_only_the_selected_review_occurrence() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Baad weather. Baad forecast.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let origin_pane_id = state.focused_pane_id();
    let source_text = "Baad weather. Baad forecast.";
    let candidates = BTreeMap::from([("baad".to_owned(), 2)]);
    let occurrences = spelling_occurrences(source_text, &candidates);
    state.open_reference_buffer(
        "spellcheck:current".into(),
        Some(scene),
        "Spell Check".into(),
        spelling_review_pane_text("Opening", "en-GB", &occurrences),
    );
    state.focused_registered_pane_mut().unwrap().spelling = Some(SpellCheckReview {
        document_title: "Opening".into(),
        origin_pane_id,
        highlighted_pane_id: None,
        origin_workspace: Workspace::Editor,
        scene_id: Some(scene),
        content_unit_id: None,
        language: "en-GB".into(),
        spellchecker_executable: "aspell".into(),
        source_text: source_text.into(),
        occurrences,
        selected: 0,
        selected_action: 0,
        jumped_to_source: false,
        suggestions: Vec::new(),
        selected_suggestion: 0,
        choosing_suggestion: false,
        choosing_scope: false,
        documents: Vec::new(),
        selected_document: 0,
    });
    state.focus_other_pane();

    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();

    let pane = state.focused_registered_pane().unwrap();
    let review = pane.spelling.as_ref().unwrap();
    assert_eq!(review.selected_action, 4);
    assert!(pane.content.contains("› Ignore once"));
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines(),
        [source_text]
    );

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    let pane = state.focused_registered_pane().unwrap();
    let review = pane.spelling.as_ref().unwrap();
    assert_eq!(review.occurrences.len(), 1);
    assert_eq!(review.selected, 0);
    assert_eq!(review.occurrences[0].word, "Baad");
    assert!(review.occurrences[0].byte_range.start > 0);
    assert!(pane.content.contains("ignored for this review"));
    assert!(pane.content.contains("Not in dictionary: Baad"));
    assert!(pane.content.contains("Line 1, column 15"));
    assert!(state.message.contains("ignored for this review"));
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Replace"), "{rendered}");
    assert!(rendered.contains("Ignore all"), "{rendered}");
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        source_text,
        "ignoring a result must never change manuscript prose"
    );
    {
        let review = state
            .focused_registered_pane_mut()
            .unwrap()
            .spelling
            .as_mut()
            .unwrap();
        review.documents.push(SpellingDocumentReview {
            document: UnicodeReviewDocument {
                title: "Another scoped document".into(),
                language: "en-GB".into(),
                source_text: "Baad weather.".into(),
                scene_id: None,
                content_unit_id: None,
            },
            occurrences: spelling_occurrences("Baad weather.", &candidates),
        });
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(
        state
            .focused_registered_pane()
            .unwrap()
            .spelling
            .as_ref()
            .unwrap()
            .occurrences
            .is_empty()
    );
    assert!(
        state
            .focused_registered_pane()
            .unwrap()
            .spelling
            .as_ref()
            .unwrap()
            .documents[0]
            .occurrences
            .is_empty()
    );
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, source_text);
}

#[test]
fn spelling_review_keeps_focus_rebases_findings_and_rejects_stale_text() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let source = "This is a spellling mistace. mistace\n";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let origin_pane_id = state.focused_pane_id();
    let occurrences = spelling_occurrences(
        source,
        &BTreeMap::from([("spellling".to_owned(), 1), ("mistace".to_owned(), 2)]),
    );
    state.open_reference_buffer(
        "spellcheck:current".into(),
        Some(scene),
        "Spell Check".into(),
        spelling_review_pane_text("Opening", "en-GB", &occurrences),
    );
    state.focused_registered_pane_mut().unwrap().spelling = Some(SpellCheckReview {
        document_title: "Opening".into(),
        origin_pane_id,
        highlighted_pane_id: None,
        origin_workspace: Workspace::Editor,
        scene_id: Some(scene),
        content_unit_id: None,
        language: "en-GB".into(),
        spellchecker_executable: "aspell".into(),
        source_text: source.into(),
        occurrences,
        selected: 0,
        selected_action: 0,
        jumped_to_source: false,
        suggestions: vec![],
        selected_suggestion: 0,
        choosing_suggestion: false,
        choosing_scope: false,
        documents: Vec::new(),
        selected_document: 0,
    });
    state.focus_other_pane();
    let review_pane_id = state.focused_pane_id();
    let buffer_id = format!("scene:{scene}");
    for key in [KeyCode::Enter, KeyCode::Enter, KeyCode::Down, KeyCode::Up] {
        handle(&mut state, KeyEvent::new(key, KeyModifiers::NONE)).unwrap();
        assert_eq!(state.focused_pane_id(), review_pane_id);
        assert_eq!(
            state.editor.get_buffer(&buffer_id).unwrap().join("\n"),
            source
        );
    }
    let review_pane = state.pane_states.get(review_pane_id).unwrap();
    assert!(review_pane.content.contains("Error 1/3"));
    assert!(review_pane.content.contains("3 remaining"));
    assert!(review_pane.content.contains("Not in dictionary: spellling"));
    assert!(
        review_pane
            .content
            .contains("Context: This is a spellling mistace.")
    );
    assert!(review_pane.content.contains("Line 1, column 11"));
    assert!(review_pane.content.contains("Tab/Shift+Tab choose"));
    assert!(review_pane.content.contains("Enter: › Follow text"));
    assert!(review_pane.content.contains("Replace"));
    assert!(review_pane.content.contains("Ignore once"));
    assert!(review_pane.content.contains("Add to dictionary"));
    assert!(review_pane.content.contains("Change scope"));
    assert!(review_pane.content.contains("↑↓ Next/Prev"));
    assert!(!review_pane.content.contains("C Replace"));
    assert!(!review_pane.content.contains("B Change Scope"));
    assert!(!review_pane.content.contains("mistace · line"));
    let review = state
        .focused_registered_pane_mut()
        .unwrap()
        .spelling
        .as_mut()
        .unwrap();
    review.suggestions = vec!["spelling".into()];
    review.choosing_suggestion = true;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.focused_pane_id(), review_pane_id);
    assert_eq!(
        state.editor.get_buffer(&buffer_id).unwrap().join("\n"),
        "This is a spelling mistace. mistace\n"
    );
    let review = state
        .focused_registered_pane()
        .unwrap()
        .spelling
        .as_ref()
        .unwrap();
    assert_eq!(review.occurrences.len(), 2);
    assert_eq!(
        review
            .source_text
            .get(review.occurrences[0].byte_range.clone()),
        Some("mistace")
    );
    assert!(
        state
            .focused_registered_pane()
            .unwrap()
            .content
            .contains("Not in dictionary: mistace")
    );
    let review = state
        .focused_registered_pane_mut()
        .unwrap()
        .spelling
        .as_mut()
        .unwrap();
    review.suggestions = vec!["mistake".into()];
    review.choosing_suggestion = true;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.editor.get_buffer(&buffer_id).unwrap().join("\n"),
        "This is a spelling mistake. mistace\n"
    );
    state
        .editor
        .get_buffer_mut(&buffer_id)
        .unwrap()
        .replace_lines(vec!["Changed externally".into()]);
    state
        .apply_selected_spelling_replacement("mistake")
        .unwrap();
    assert!(state.message.contains("stale"));
    assert_eq!(state.focused_pane_id(), review_pane_id);
    assert_eq!(
        state.editor.get_buffer(&buffer_id).unwrap().join("\n"),
        "Changed externally"
    );
}

#[test]
fn project_spelling_dictionary_is_language_scoped_and_preserves_entries() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let project_root = app.project_root().to_path_buf();

    assert!(add_word_to_project_spelling_dictionary(&project_root, "en-GB", "Baad").unwrap());
    assert!(!add_word_to_project_spelling_dictionary(&project_root, "en-GB", "baad").unwrap());
    assert!(add_word_to_project_spelling_dictionary(&project_root, "fr-FR", "Baad").unwrap());
    assert_eq!(
        load_project_spelling_dictionary(&project_root, "en-GB").unwrap(),
        BTreeSet::from(["baad".to_owned()])
    );
    assert_eq!(
        fs::read_to_string(project_root.join(".writers-ide/dictionaries/en-GB.txt")).unwrap(),
        "Baad\n"
    );
    assert!(load_project_spelling_dictionary(&project_root, "../../outside").is_err());
    assert!(add_word_to_project_spelling_dictionary(&project_root, "en-GB", "two words").is_err());
}

#[test]
fn terminal_spellcheck_uses_local_wordlist_without_changing_prose() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let project_path = root.path().join("Book");
    let mut project = WriterApp::create_project(&project_path, "Book").unwrap();
    let chapter = project.create_chapter(None, "Chapter", 0).unwrap();
    let scene = project.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = project.load_scene_text(scene).unwrap();
    project
        .save_scene_text(scene, Some(&hash), "Baad word.")
        .unwrap();
    fs::create_dir_all(project_path.join("dictionaries")).unwrap();
    fs::write(project_path.join("dictionaries/en.txt"), "known\n").unwrap();
    let fake_aspell = root.path().join("aspell-mock");
    fs::write(
        &fake_aspell,
        "#!/bin/sh\ncat >/dev/null\nprintf 'Baad\\nKnown\\n'\n",
    )
    .unwrap();
    fs::set_permissions(&fake_aspell, fs::Permissions::from_mode(0o755)).unwrap();
    let mut state = AppState::new(project, default_bindings());

    state
        .execute_legacy_palette_command(&format!(
            "spellcheck en dictionaries/en.txt {}",
            fake_aspell.display()
        ))
        .unwrap();

    assert!(state.message.contains("baad×1"));
    assert!(!state.message.contains("known"));
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Baad word.");
    assert!(
        spellcheck_terminal_project(
            &state.app,
            "en",
            Some("../outside.txt"),
            fake_aspell.to_str().unwrap()
        )
        .is_err()
    );

    let fake_hunspell = root.path().join("hunspell-mock");
    fs::write(
        &fake_hunspell,
        "#!/bin/sh\ncat >/dev/null\nprintf 'Baad\\nKnown\\n'\n",
    )
    .unwrap();
    fs::set_permissions(&fake_hunspell, fs::Permissions::from_mode(0o755)).unwrap();
    let findings = spellcheck_terminal_project_with_engine(
        &state.app,
        "en-GB",
        Some("dictionaries/en.txt"),
        fake_hunspell.to_str().unwrap(),
        story_document::SpellcheckEngine::Hunspell,
    )
    .unwrap();
    assert_eq!(findings[0].candidates.get("baad"), Some(&1));
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Baad word.");
}

#[test]
fn unicode_policy_dialog_saves_language_override_and_applies_explicit_insertion_policy() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let language = app.get_project().unwrap().language_code;
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    state.open_unicode_policy_dialog().unwrap();
    state
        .handle_unicode_policy_dialog_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_unicode_policy_dialog_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_unicode_policy_dialog_key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_unicode_policy_dialog_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    let policy = state.app.unicode_hygiene_policy().unwrap();
    assert_eq!(
        policy.language_overrides.get(&language),
        Some(&story_core::unicode_hygiene::UnicodeInputPolicy::Normalise)
    );
    assert!(state.insert_text_undoably("A\u{00a0}B", "Pasted text"));
    assert_eq!(state.editor.join("\n"), "A B");
    assert!(state.unicode_dialog_state.paste_review().is_none());

    let mut preserve = state.app.unicode_hygiene_policy().unwrap();
    preserve.default = story_core::unicode_hygiene::UnicodeInputPolicy::Preserve;
    preserve.language_overrides.remove(&language);
    state.app.set_unicode_hygiene_policy(&preserve).unwrap();
    assert!(state.insert_text_undoably("C\u{200b}D", "Pasted text"));
    assert_eq!(state.editor.join("\n"), "A BC\u{200b}D");
    assert!(state.unicode_dialog_state.paste_review().is_none());
}

#[test]
fn current_proofreading_scope_covers_every_source_in_the_continuous_view() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Continuous"), "Continuous").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, body_hash) = app.load_content_unit_text(body).unwrap();
    app.save_content_unit_text(body, Some(&body_hash), "Saved chapter finding.")
        .unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, scene_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&scene_hash), "Saved scene finding.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_outline_container(chapter).unwrap();
    let body_key = format!("content-unit:{body}");
    state
        .editor
        .get_buffer_mut(&body_key)
        .unwrap()
        .replace_lines(vec!["Unsaved chapter finding.".into()]);
    state.editor.get_buffer_mut(&body_key).unwrap().dirty = true;

    assert_eq!(
        unicode_scope_label_for_state(&state, UnicodeInspectionScope::CurrentDocument),
        "Current continuous view"
    );
    let documents = state
        .unicode_inspection_documents(UnicodeInspectionScope::CurrentDocument)
        .unwrap();
    assert_eq!(documents.len(), 2);
    assert_eq!(documents[0].content_unit_id, Some(body));
    assert_eq!(documents[0].source_text, "Unsaved chapter finding.");
    assert_eq!(documents[1].scene_id, Some(scene));
    assert_eq!(documents[1].source_text, "Saved scene finding.");
}

#[test]
fn grammar_check_current_continuous_view_includes_and_corrects_container_prose() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Continuous"), "Continuous").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, body_hash) = app.load_content_unit_text(body).unwrap();
    app.save_content_unit_text(body, Some(&body_hash), "They is ready.")
        .unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, scene_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&scene_hash), "Mara waits.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_outline_container(chapter).unwrap();
    state
        .execute_legacy_palette_command("grammar-check")
        .unwrap();
    let review_pane_id = state.focused_pane_id();
    let review = state
        .pane_states
        .get(review_pane_id)
        .unwrap()
        .proofreading
        .as_ref()
        .unwrap();
    assert!(!review.findings.is_empty());
    assert!(
        review
            .findings
            .iter()
            .all(|finding| finding.scene_id.is_none() && finding.content_unit_id == Some(body))
    );
    let target = review
        .findings
        .iter()
        .position(|finding| finding.expected_text == "is" && finding.suggestion.is_some())
        .expect("the chapter-owned grammar finding is actionable");
    state
        .pane_states
        .get_mut(review_pane_id)
        .unwrap()
        .proofreading
        .as_mut()
        .unwrap()
        .selected = target;

    state.accept_selected_proofreading_finding().unwrap();
    assert_eq!(
        state.app.load_content_unit_text(body).unwrap().0,
        "They are ready."
    );
    assert_eq!(
        state
            .pane_states
            .get(review_pane_id)
            .unwrap()
            .proofreading
            .as_ref()
            .unwrap()
            .findings[target]
            .status,
        ProofreadingActionStatus::Accepted
    );
}

#[test]
fn thesaurus_lookup_is_review_menu_discoverable_and_uses_local_locale_fallbacks() {
    let command = command_by_id("analysis.thesaurus").unwrap();
    assert_eq!(command.category, "Review");
    assert!(command.takes_arguments);
    assert_eq!(
        command_palette_invocation("thesaurus colour").unwrap().0.id,
        "analysis.thesaurus"
    );

    let directory = tempfile::tempdir().unwrap();
    let australian = directory.path().join("th_en_AU_v2.dat");
    fs::write(&australian, "ISO8859-1\ncolour|1\n(noun)|hue\n").unwrap();
    let (selected, warning) =
        thesaurus_data_path_from("en-GB", None, &[directory.path().to_path_buf()]).unwrap();
    assert_eq!(selected, australian);
    assert!(warning.unwrap().contains("Australian English"));
    let explicit = directory.path().join("custom.dat");
    fs::write(&explicit, "UTF-8\n1\nword|0\n").unwrap();
    assert_eq!(
        thesaurus_data_path_from("fr-FR", Some(&explicit), &[])
            .unwrap()
            .0,
        explicit
    );
    assert!(thesaurus_data_path_from("fr-FR", None, &[]).is_none());
}

#[test]
fn thesaurus_cursor_word_does_not_jump_across_whitespace() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "café's colour\n")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    state.cursor = (0, 3);
    assert_eq!(state.word_at_cursor().as_deref(), Some("café's"));
    state.cursor = (0, 6);
    assert_eq!(state.word_at_cursor(), None);
    state
        .dispatch_registered_command_id("analysis.thesaurus")
        .unwrap();
    assert!(state.mode.is_some());
    state.cursor = (1, 0);
    assert_eq!(state.word_at_cursor(), None);
}

#[test]
fn thesaurus_cycles_to_an_author_chosen_synonym_before_replacement() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "colour.\n\n")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.open_reference_buffer(
        "thesaurus:colour".into(),
        None,
        "Thesaurus · colour".into(),
        "hue · pigment".into(),
    );
    state.focused_registered_pane_mut().unwrap().thesaurus = Some(ThesaurusReview {
        buffer_id: format!("scene:{scene}"),
        source_text: "colour.\n\n".into(),
        selected_range: Some(0..6),
        selected_word: "colour".into(),
        replacement: Some("hue".into()),
        synonyms: vec!["hue".into(), "pigment".into()],
        selected_synonym: 0,
    });
    state.focus_other_pane();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(']'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.message.contains("replacement 2/2: pigment"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "pigment.\n\n");
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), "colour.\n\n");
    state.redo_edit();
    assert_eq!(state.editor.join("\n"), "pigment.\n\n");
    state.save().unwrap();
    drop(state);
    let reopened = WriterApp::open_project(root.path().join("Book")).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, "pigment.\n\n");
}

#[test]
fn typography_preview_uses_scene_language_and_never_edits_canonical_text() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("French"), "French").unwrap();
    let chapter = app.create_chapter(None, "Chapitre", 0).unwrap();
    let scene = app.create_scene(chapter, "Dialogue", 0).unwrap();
    app.set_scene_language(scene, Some("fr-FR")).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Bonjour ! \"où ?\"")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let before = state.app.load_scene_text(scene).unwrap();
    state
        .execute_legacy_palette_command("typography-preview")
        .unwrap();
    assert!(state.message.contains("narrow no-break space"));
    assert!(state.message.contains("preview only; manuscript unchanged"));
    assert_eq!(state.app.load_scene_text(scene).unwrap(), before);
}

#[test]
fn proofread_scopes_to_a_chapter_and_rejects_non_chapters() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let first_chapter = app.create_chapter(None, "One", 0).unwrap();
    let second_chapter = app.create_chapter(None, "Two", 1).unwrap();
    let first = app.create_scene(first_chapter, "Finding", 0).unwrap();
    let second = app.create_scene(second_chapter, "Elsewhere", 0).unwrap();
    for (scene, text) in [
        (first, "Mara said said hello."),
        (second, "Other said said."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.mode = Some(':');
    state.prompt = format!("proofread chapter:{first_chapter}");
    state.command().unwrap();
    assert!(state.message.contains("Finding"));
    assert!(!state.message.contains("Elsewhere"));
    state.mode = Some(':');
    state.prompt = format!("proofread chapter:{}", first);
    assert!(state.command().is_err());
}

#[test]
fn grammar_check_refuses_dirty_target_scene_when_buffer_facade_differs() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "They are ready.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor.replace_active(vec!["They is ready.".into()]);
    state.editor.dirty = true;
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Scratch".into()]);
    state.editor.activate("scratch-buffer:unrelated");

    let review_menu = MENU_CATEGORIES
        .iter()
        .position(|name| *name == "Review")
        .unwrap();
    state.open_menu_category(review_menu);
    state.menu_state.set_selected(
        state
            .menu_visible_entries()
            .iter()
            .position(|command| command.id == "proofread.grammar-check")
            .unwrap(),
    );
    let error = state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap_err();

    assert!(error.to_string().contains("save the manuscript"));
    assert!(
        state
            .execute_legacy_palette_command("grammar-check")
            .unwrap_err()
            .to_string()
            .contains("save the manuscript")
    );
    assert!(state.grammar_worker.is_none());
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .dirty
    );
}

#[test]
fn review_menu_enter_dispatches_grammar_check_for_an_open_scene() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "They is ready.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let review_menu = MENU_CATEGORIES
        .iter()
        .position(|name| *name == "Review")
        .unwrap();
    state.open_menu_category(review_menu);
    let selected = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "proofread.grammar-check")
        .unwrap();
    state.menu_state.set_selected(selected);
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.grammar_worker.is_some());
    assert!(state.message.contains("Grammar check started"));
}

#[test]
fn grammar_settings_are_visible_editable_and_persisted_per_project() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command("grammar-settings")
        .unwrap();
    assert!(state.settings_dialogs.grammar_provider().is_some());
    state
        .handle_grammar_provider_dialog_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        .unwrap();

    state
        .execute_legacy_palette_command("grammar-settings Agreement off")
        .unwrap();
    state
        .execute_legacy_palette_command("grammar-settings Agreement severity warning")
        .unwrap();
    let rule = story_analysis::harper_rule_names().remove(0);
    state
        .execute_legacy_palette_command(&format!("grammar-settings rule {rule} off"))
        .unwrap();
    state
        .execute_legacy_palette_command("grammar-settings exclude add Acme Corp")
        .unwrap();
    state
        .execute_legacy_palette_command("grammar-settings background on")
        .unwrap();
    state
        .execute_legacy_palette_command("grammar-settings compile on")
        .unwrap();
    let config = state.app.proofreading_config().unwrap();
    let agreement = &config.grammar.categories["Agreement"];
    assert!(!agreement.enabled);
    assert_eq!(agreement.severity, "warning");
    assert_eq!(config.grammar.rule_overrides.get(&rule), Some(&false));
    assert!(config.grammar.excluded_terms.contains("Acme Corp"));
    assert!(config.grammar.background_enabled);
    assert!(config.grammar.compile_enabled);

    state
        .execute_legacy_palette_command("grammar-settings endpoint http://127.0.0.1:8090")
        .unwrap();
    state
        .execute_legacy_palette_command("grammar-settings engine languagetool")
        .unwrap();
    let config = state.app.proofreading_config().unwrap();
    assert_eq!(
        config.grammar.provider,
        story_analysis::GrammarProviderKind::LanguageTool
    );
    assert_eq!(
        config.grammar.language_tool_endpoint,
        "http://127.0.0.1:8090"
    );
    assert!(
        state
            .execute_legacy_palette_command("grammar-settings endpoint https://example.com")
            .is_err()
    );
    state
        .execute_legacy_palette_command("grammar-settings")
        .unwrap();
    assert!(
        state
            .settings_dialogs
            .grammar_provider()
            .is_some_and(|dialog| {
                dialog.provider == story_analysis::GrammarProviderKind::LanguageTool
                    && dialog.endpoint == "http://127.0.0.1:8090"
            })
    );
    state
        .handle_grammar_provider_dialog_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_grammar_provider_dialog_key(KeyEvent::new(
            KeyCode::Char('s'),
            KeyModifiers::CONTROL,
        ))
        .unwrap();
    assert_eq!(
        state.app.proofreading_config().unwrap().grammar.provider,
        story_analysis::GrammarProviderKind::Harper
    );
    state.open_grammar_rules_dialog().unwrap();
    let dialog = state
        .settings_dialogs
        .grammar_provider_mut()
        .unwrap()
        .rules
        .as_mut()
        .unwrap();
    dialog.selected = dialog.names.iter().position(|name| name == &rule).unwrap();
    state
        .handle_grammar_provider_dialog_key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE))
        .unwrap();
    state
        .handle_grammar_provider_dialog_key(KeyEvent::new(
            KeyCode::Char('s'),
            KeyModifiers::CONTROL,
        ))
        .unwrap();
    assert_eq!(
        state
            .app
            .proofreading_config()
            .unwrap()
            .grammar
            .rule_overrides
            .get(&rule),
        Some(&true)
    );
}

#[test]
fn grammar_rule_dialog_adds_language_tool_rule_ids_without_command_syntax() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut config = app.proofreading_config().unwrap();
    config.grammar.provider = story_analysis::GrammarProviderKind::LanguageTool;
    app.save_proofreading_config(&config).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_grammar_rules_dialog().unwrap();
    state
        .handle_grammar_provider_dialog_key(KeyEvent::new(
            KeyCode::Char('n'),
            KeyModifiers::CONTROL,
        ))
        .unwrap();
    for character in "WHITESPACE_RULE".chars() {
        state
            .handle_grammar_provider_dialog_key(KeyEvent::new(
                KeyCode::Char(character),
                KeyModifiers::NONE,
            ))
            .unwrap();
    }
    state
        .handle_grammar_provider_dialog_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_grammar_provider_dialog_key(KeyEvent::new(
            KeyCode::Char('s'),
            KeyModifiers::CONTROL,
        ))
        .unwrap();
    assert_eq!(
        state
            .app
            .proofreading_config()
            .unwrap()
            .grammar
            .rule_overrides
            .get("WHITESPACE_RULE"),
        Some(&true)
    );
}

#[test]
fn background_grammar_check_runs_off_thread_after_a_successful_save() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut config = app.proofreading_config().unwrap();
    config.grammar.background_enabled = true;
    app.save_proofreading_config(&config).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor.replace_active(vec!["They is ready.".into()]);
    state.editor.dirty = true;
    state.save().unwrap();

    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        state.poll_background_grammar().unwrap();
        if !state.pane_states.additional().is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        state.pane_states.additional()[0]
            .content
            .contains("Agreement")
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "They is ready."
    );
}

#[test]
fn superseded_background_grammar_results_are_discarded_by_generation() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, source_hash) = app.load_scene_text(scene).unwrap();
    let source_hash = app
        .save_scene_text(scene, Some(&source_hash), "They is ready.")
        .unwrap();
    let project_root = project_path.canonicalize().unwrap();
    let project_root_text = project_root.to_string_lossy().into_owned();
    let project_scene_key = format!("{project_root_text}:{scene}");
    let generations = Arc::new(Mutex::new(BTreeMap::new()));
    let stale_generation = next_grammar_job_generation(&generations, &project_scene_key).unwrap();
    let current_generation = next_grammar_job_generation(&generations, &project_scene_key).unwrap();
    assert!(!grammar_job_generation_is_current(
        &generations,
        &project_scene_key,
        stale_generation
    ));
    assert!(grammar_job_generation_is_current(
        &generations,
        &project_scene_key,
        current_generation
    ));

    let (job_sender, _job_receiver) = mpsc::channel();
    let (result_sender, result_receiver) = mpsc::channel();
    let mut state = AppState::new(app, default_bindings());
    state.grammar_worker = Some(GrammarBackgroundWorker {
        sender: job_sender,
        receiver: result_receiver,
        generations: Arc::clone(&generations),
    });
    let make_result = |result_project_root: String, generation| GrammarBackgroundResult {
        scene_id: scene,
        scene_title: "Scene".into(),
        project_root: result_project_root,
        source_hash: source_hash.clone(),
        generation,
        result: Ok(story_analysis::GrammarCheckReport {
            findings: Vec::new(),
            unsupported_languages: Vec::new(),
        }),
        notes: Vec::new(),
    };
    result_sender
        .send(make_result(project_root_text.clone(), stale_generation))
        .unwrap();
    state.poll_background_grammar().unwrap();
    assert!(state.pane_states.additional().is_empty());

    let other_project_root = format!("{project_root_text}-other");
    let other_project_scene_key = format!("{other_project_root}:{scene}");
    let other_project_generation =
        next_grammar_job_generation(&generations, &other_project_scene_key).unwrap();
    result_sender
        .send(make_result(other_project_root, other_project_generation))
        .unwrap();
    state.poll_background_grammar().unwrap();
    assert!(state.pane_states.additional().is_empty());

    result_sender
        .send(make_result(project_root_text.clone(), current_generation))
        .unwrap();
    state.poll_background_grammar().unwrap();
    assert_eq!(state.pane_states.additional().len(), 1);
}

#[test]
fn background_grammar_results_ignore_dirty_target_buffer_when_facade_differs() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, source_hash) = app.load_scene_text(scene).unwrap();
    let source_hash = app
        .save_scene_text(scene, Some(&source_hash), "They is ready.")
        .unwrap();
    let project_root = project_path.canonicalize().unwrap();
    let project_root_text = project_root.to_string_lossy().into_owned();
    let project_scene_key = format!("{project_root_text}:{scene}");
    let generations = Arc::new(Mutex::new(BTreeMap::new()));
    let generation = next_grammar_job_generation(&generations, &project_scene_key).unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer_id = format!("scene:{scene}");
    let scene_buffer = state.editor.get_buffer_mut(&scene_buffer_id).unwrap();
    scene_buffer.replace_lines(vec!["They are ready.".into()]);
    scene_buffer.dirty = true;
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:grammar", vec!["Unrelated".into()]);
    state.editor.activate("scratch-buffer:grammar");

    let (job_sender, _job_receiver) = mpsc::channel();
    let (result_sender, result_receiver) = mpsc::channel();
    state.grammar_worker = Some(GrammarBackgroundWorker {
        sender: job_sender,
        receiver: result_receiver,
        generations: Arc::clone(&generations),
    });
    result_sender
        .send(GrammarBackgroundResult {
            scene_id: scene,
            scene_title: "Scene".into(),
            project_root: project_root_text,
            source_hash,
            generation,
            result: Ok(story_analysis::GrammarCheckReport {
                findings: Vec::new(),
                unsupported_languages: Vec::new(),
            }),
            notes: Vec::new(),
        })
        .unwrap();

    state.poll_background_grammar().unwrap();

    assert!(state.pane_states.additional().is_empty());
    assert!(state.editor.get_buffer(&scene_buffer_id).unwrap().dirty);
    assert_eq!(state.editor.active_id(), "scratch-buffer:grammar");
}

#[test]
fn proofreading_acceptance_targets_scene_buffer_when_active_facade_differs() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let original = "Mara said, \"They is ready.\"";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), original).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let first_author_pane = state.focused_pane_id();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let origin_pane_id = state
        .pane_states
        .panes()
        .iter()
        .find(|pane| pane.pane_id != first_author_pane)
        .expect("split creates a second registered author pane")
        .pane_id;
    assert!(state.focus_manual_pane(origin_pane_id));
    state.open_scene(scene).unwrap();
    assert_eq!(
        state.pane_states.get(origin_pane_id).unwrap().source_key,
        format!("scene:{scene}")
    );
    state
        .dispatch_registered_command_id("proofread.grammar-check")
        .unwrap();
    let review_pane_id = state.focused_pane_id();
    let unrelated_buffer_id = "scratch-buffer:99";
    state.editor.seed_loaded_buffer(
        unrelated_buffer_id,
        vec!["unrelated scratch text".to_owned()],
    );
    state.editor.activate(unrelated_buffer_id);
    // The review must follow its exact originating pane when two panes
    // share the same document buffer; it must not choose the first pane
    // merely because that pane has the same buffer identity.
    state.pane_states.get_mut(origin_pane_id).unwrap().cursor = (0, 2);
    state
        .pane_states
        .get_mut(origin_pane_id)
        .unwrap()
        .editor_selection = Some((0, 1));

    state.accept_selected_proofreading_finding().unwrap();

    let scene_buffer = state.editor.get_buffer(&format!("scene:{scene}")).unwrap();
    assert_eq!(scene_buffer.undo_stack.len(), 1);
    assert!(!scene_buffer.dirty);
    assert_eq!(
        state
            .editor
            .get_buffer(unrelated_buffer_id)
            .unwrap()
            .lines(),
        ["unrelated scratch text"]
    );
    assert!(
        state
            .app
            .load_scene_text(scene)
            .unwrap()
            .0
            .contains("They are ready.")
    );
    assert_ne!(review_pane_id, 1, "the Grammar review must retain focus");
    assert_eq!(state.selected_scene(), "Novel > Chapter > Scene");
    assert!(
        state
            .pane_states
            .get(review_pane_id)
            .is_some_and(|pane| pane.proofreading.is_some())
    );
    let source_pane = state
        .pane_states
        .get(origin_pane_id)
        .expect("the Grammar source remains in the originating author pane");
    assert_eq!(source_pane.cursor, (0, 2));
    assert_eq!(source_pane.editor_selection, Some((0, 1)));
    let highlight = source_pane
        .proofreading_highlight
        .expect("the source pane follows the selected grammar finding");
    assert_eq!((highlight.start_byte, highlight.end_byte), (17, 20));
    assert_eq!(highlight.buffer_revision, scene_buffer.revision);
    assert!(
        state
            .pane_states
            .get(first_author_pane)
            .unwrap()
            .proofreading_highlight
            .is_none(),
        "a peer view must not receive the review's pane-local highlight"
    );
    let source_lines =
        inactive_editor_render_lines(&mut state.editor, &state.editor_preferences, source_pane)
            .expect("the source pane renders its loaded manuscript buffer");
    let highlighted_suggestion = source_lines[0]
        .spans
        .iter()
        .find(|span| span.content.as_ref() == "are")
        .expect("the grammar source span is separately highlighted");
    assert_eq!(highlighted_suggestion.style.bg, Some(Color::Yellow));
}

#[test]
fn proofreading_anchor_rebases_only_unique_exact_text() {
    let source = "A deleted line.\nThey is ready.";
    let context_before = "They ";
    let context_after = " ready.";
    assert_eq!(
        AppState::resolve_proofreading_range(source, 21..23, "is", context_before, context_after,),
        Some(21..23),
        "a still-valid byte range remains authoritative"
    );
    assert_eq!(
        AppState::resolve_proofreading_range(source, 0..2, "is", context_before, context_after,),
        Some(21..23),
        "a stale range follows the unique exact target"
    );
    assert_eq!(
        AppState::resolve_proofreading_range("is here; is there", 3..5, "is", "", "",),
        None,
        "repeated source text is ambiguous and must not be guessed"
    );
    assert_eq!(
        AppState::resolve_proofreading_range(source, 0..2, "are", "", ""),
        None,
        "a target that no longer exists cannot be followed"
    );
    assert_eq!(
        AppState::resolve_proofreading_range("They is ready.", 0..2, "is", "They ", " ready.",),
        Some(5..7),
        "surrounding context resolves the intended duplicate after a line shift"
    );
    assert_eq!(
        AppState::resolve_proofreading_range(
            "They is ready. They is ready.",
            0..2,
            "is",
            "They ",
            " ready.",
        ),
        None,
        "a duplicate with matching context remains ambiguous"
    );
}

#[test]
fn grammar_finding_reanchors_after_saved_edit_above_source() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let original = "Preamble.\nThey is ready.";
    let (_, original_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&original_hash), original)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let source_pane_id = state.focused_pane_id();
    let source_range = original.find("is").unwrap();
    let (context_before, context_after) =
        AppState::proofreading_context(original, source_range..source_range + 2).unwrap();
    let action = ProofreadingAction {
        scene_id: Some(scene),
        content_unit_id: None,
        scene_title: "Scene".into(),
        language: "en-GB".into(),
        source_hash: state.app.load_scene_text(scene).unwrap().1,
        byte_range: source_range..source_range + 2,
        expected_text: "is".into(),
        context_before,
        context_after,
        suggestion: Some("are".into()),
        accepted_text: None,
        category: "grammar".into(),
        severity: "suggestion".into(),
        message: "Agreement".into(),
        status: ProofreadingActionStatus::Pending,
    };
    state
        .pane_states
        .get_mut(source_pane_id)
        .unwrap()
        .proofreading = Some(ProofreadingReview {
        findings: vec![action.clone()],
        selected: 0,
        notes: Vec::new(),
    });

    let current = "They is ready.";
    let current_hash = state
        .app
        .save_scene_text(scene, Some(&action.source_hash), current)
        .unwrap();
    let buffer = state
        .editor
        .get_buffer_mut(&format!("scene:{scene}"))
        .unwrap();
    buffer.replace_lines(vec![current.into()]);
    buffer.saved_hash = current_hash.clone();
    buffer.dirty = false;

    assert!(
        state
            .follow_proofreading_source(
                source_pane_id,
                &action,
                action.byte_range.clone(),
                &action.expected_text,
            )
            .unwrap()
    );
    let review_action = &state
        .pane_states
        .get(source_pane_id)
        .unwrap()
        .proofreading
        .as_ref()
        .unwrap()
        .findings[0];
    assert_eq!(review_action.byte_range, 5..7);
    assert_eq!(review_action.source_hash, current_hash);
    let highlight = state
        .pane_states
        .get(source_pane_id)
        .unwrap()
        .proofreading_highlight
        .unwrap();
    assert_eq!((highlight.start_byte, highlight.end_byte), (5, 7));

    state.accept_selected_proofreading_finding().unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "They are ready."
    );
}

#[test]
fn proofreading_and_spelling_ranges_render_with_a_yellow_background() {
    let prefs = EditorPreferences::default();
    let display = EditorDisplay::from(&prefs);
    let diagnostic = render_editor_lines(EditorRenderOptions {
        text: "They is ready.",
        start: 0,
        projection: None,
        cursor: (0, 0),
        selection: None,
        diagnostic_highlight: Some(((0, 5), (0, 7))),
        spelling: None,
        mentions: &[],
        preferences: &prefs,
        display,
        focused: false,
        line_marker: true,
        scroll: 0,
    });
    let diagnostic_span = diagnostic[0]
        .spans
        .iter()
        .find(|span| span.content.as_ref() == "is")
        .expect("Grammar finding remains visible as a rendered span");
    assert_eq!(diagnostic_span.style.bg, Some(Color::Yellow));

    let spelling = render_editor_lines(EditorRenderOptions {
        text: "Baad word.",
        start: 0,
        projection: None,
        cursor: (0, 0),
        selection: None,
        diagnostic_highlight: None,
        spelling: Some((0, 0, 4)),
        mentions: &[],
        preferences: &prefs,
        display,
        focused: false,
        line_marker: true,
        scroll: 0,
    });
    let spelling_span = spelling[0]
        .spans
        .iter()
        .find(|span| span.content.as_ref() == "Baad")
        .expect("spelling finding remains visible as rendered text");
    assert_eq!(spelling_span.style.bg, Some(Color::Yellow));
    assert_eq!(spelling_span.style.fg, Some(Color::Black));

    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Baad word.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let mut pane = state.focused_registered_pane().unwrap().clone();
    let revision = state.editor.get_buffer(&pane.source_key).unwrap().revision;
    pane.proofreading_highlight = Some(ProofreadingHighlight {
        start_byte: 0,
        end_byte: 4,
        buffer_revision: revision,
    });
    let inactive =
        inactive_editor_render_lines(&mut state.editor, &state.editor_preferences, &pane)
            .expect("unfocused manuscript pane uses the shared inactive editor renderer");
    let inactive_span = inactive[0]
        .spans
        .iter()
        .find(|span| span.content.as_ref() == "Baad")
        .expect("inactive manuscript view retains the highlighted error span");
    assert_eq!(inactive_span.style.bg, Some(Color::Yellow));
}

#[test]
fn spelling_occurrences_map_each_unicode_match_to_grapheme_columns() {
    let source = "e\u{301} café café.\nWrong.";
    let candidates = BTreeMap::from([("café".to_owned(), 2), ("wrong".to_owned(), 1)]);

    let occurrences = spelling_occurrences(source, &candidates);

    assert_eq!(occurrences.len(), 3);
    assert_eq!(
        occurrences
            .iter()
            .map(|occurrence| (occurrence.word.as_str(), occurrence.line, occurrence.column))
            .collect::<Vec<_>>(),
        [("café", 1, 3), ("café", 1, 8), ("Wrong", 2, 1)]
    );
    for occurrence in &occurrences {
        assert_eq!(
            source.get(occurrence.byte_range.clone()),
            Some(occurrence.word.as_str())
        );
    }
}
