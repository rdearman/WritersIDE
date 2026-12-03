#[cfg(target_os = "linux")]
#[test]
fn shell_debug_sidebar_preserves_navigation_and_private_input() {
    use std::process::Command;
    use story_app::WriterApp;

    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Project");
    let mut app = WriterApp::create_project(&project, "Private project title").unwrap();
    let chapter = app
        .create_chapter(None, "Private chapter title", 0)
        .unwrap();
    let scene = app
        .create_scene(chapter, "Private document title", 0)
        .unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "PRIVATE-MANUSCRIPT-CONTENT")
        .unwrap();
    drop(app);

    let result = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/debug_sidebar.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(project)
        .arg(directory.path().join("home"))
        .output()
        .expect("run shell diagnostics against the production terminal executable");
    assert!(
        result.status.success(),
        "diagnostic PTY failed\n{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr),
    );
}
