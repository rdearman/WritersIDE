#[cfg(target_os = "linux")]
#[test]
fn formatting_only_find_uses_the_production_keyboard_workflow() {
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Formatting Only Find PTY");
    let mut app = WriterApp::create_project(&project, "Formatting Only Find PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "**bold one** and plain and **bold two** and *italic text*",
    )
    .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("find-format-only")
        .output()
        .expect("exercise formatting-only Find through the production terminal PTY");
    assert!(
        result.status.success(),
        "formatting-only Find PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "**bold one** and plain and **bold two** and *italic text*",
        "format-only Find must not modify manuscript text"
    );
}
