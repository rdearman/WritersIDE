//! Tutorial lesson content and progress presentation model.

use super::{HelpPanel, onboarding};
use std::path::Path;

pub(super) fn tutorial_panel_at(
    track: onboarding::TutorialTrack,
    step: usize,
    preferences_path: &Path,
) -> HelpPanel {
    let lessons: &[(&str, &str)] = match track {
        onboarding::TutorialTrack::QuickStart => &[
            (
                "Find your way around",
                "Practice one task at a time. The sample book is disposable; your project stays unchanged.",
            ),
            (
                "Write and save",
                "This separate sample book is disposable. Your opened novel is unchanged. Open the sample scene from Outline, type normally and save with File > Save or the shortcut shown below.",
            ),
            (
                "Compile",
                "Open the Publish menu and choose Compile. Select EPUB and inspect Compile Results.",
            ),
        ],
        onboarding::TutorialTrack::GuidedTour => &[
            (
                "Find your way around",
                "Practice one task at a time. The sample book is disposable; your project stays unchanged.",
            ),
            (
                "Your sample book",
                "This separate sample book is disposable. Switch the Outline to Scene Cards; it is the same manuscript structure in a visual presentation.",
            ),
            (
                "Write and save",
                "Write a short sentence in the sample scene and save it. Your own manuscript stays unchanged.",
            ),
            (
                "References",
                r"View > Split side-by-side keeps the current pane focused and creates an empty scratch buffer. Use Ctrl+\ then 2 to focus it; File > Open Text File opens a read-only source there.",
            ),
            (
                "Search and review",
                "Search for a word in the sample manuscript, then press Esc to return.",
            ),
            (
                "Compile",
                "Compile the sample manuscript as an EPUB. The project remains disposable.",
            ),
        ],
    };
    let (title, body) = lessons
        .get(step)
        .copied()
        .unwrap_or(("Complete", "The tutorial route is complete."));
    let preferences = onboarding::load(preferences_path).ok();
    let progress = preferences
        .as_ref()
        .and_then(|prefs| prefs.active_tutorial.as_ref());
    let required = tutorial_required_actions(track, step);
    let verified = progress.map(|progress| &progress.verified_actions);
    let lesson_complete = required
        .iter()
        .all(|(action, _)| verified.is_some_and(|actions| actions.contains(*action)));
    let mut lines = Vec::new();
    if step != 0 {
        lines.push(body.into());
    }
    if lesson_complete {
        lines.push(if step == 0 {
            "Navigation lesson complete · Enter continues".into()
        } else {
            format!("{title} lesson complete · Enter continues")
        });
    } else {
        let completed = verified.map_or(0, |actions| {
            required
                .iter()
                .filter(|(key, _)| actions.contains(*key))
                .count()
        });
        let next_task = required
            .iter()
            .find(|(key, _)| !verified.is_some_and(|actions| actions.contains(*key)));
        let task = next_task.map_or(
            "All practice tasks verified. Resume the lesson to continue.".to_owned(),
            |(action, label)| {
                if step == 0 {
                    tutorial_navigation_task_label(action).to_owned()
                } else {
                    (*label).to_owned()
                }
            },
        );
        lines.push(format!("{completed}/{} verified · {task}", required.len()));
    }
    lines.push("Alt+P Previous · Alt+R Retry · Alt+S Skip · Alt+Q Exit · Esc Pause".into());
    lines.push("Help > Resume Tutorial returns to this step".into());
    HelpPanel {
        title: format!("Tutorial · {title} · {}/{}", step + 1, lessons.len()),
        lines,
        scroll: 0,
    }
}

pub(super) fn tutorial_navigation_task_label(action: &str) -> &'static str {
    match action {
        "menu" => "Press Ctrl+/ to open the menu",
        "navigate-menu" => "Press → until Navigate is highlighted",
        "outline-select" => "Press ↓ until Outline is highlighted",
        "outline" => "Press Enter to open Outline",
        "scene" => "Select the sample scene and press Enter",
        "write" => "Type a few words in the sample scene",
        "save" => "Save your writing from File > Save",
        "show-outline" => "Use View to switch to the Outline",
        "resume" => "Press Esc to pause, then choose Help > Resume Tutorial",
        _ => "Continue the practice in the sample book",
    }
}

pub(super) fn tutorial_required_actions(
    track: onboarding::TutorialTrack,
    step: usize,
) -> &'static [(&'static str, &'static str)] {
    const CARDS: [(&str, &str); 1] = [("cards", "Show Scene Cards from View")];
    const WRITE_SAVE: [(&str, &str); 2] = [
        ("write", "Type a few words in the sample scene"),
        ("save", "Save the sample scene from File > Save"),
    ];
    const REFERENCE: [(&str, &str); 2] = [
        ("reference-open", "Open View > Open Outline Reference"),
        (
            "reference-focus",
            r"Move focus with Ctrl+\ then Tab or a pane number; click a pane to focus it",
        ),
    ];
    const SEARCH: [(&str, &str); 1] = [("search", "Search for a word in the sample manuscript")];
    const COMPILE: [(&str, &str); 1] = [(
        "compile",
        "Compile an EPUB from Publish > Compile, then choose EPUB with Alt+F",
    )];
    match (track, step) {
        (_, 0) => &TUTORIAL_NAVIGATION_ACTIONS,
        (onboarding::TutorialTrack::QuickStart, 1) | (onboarding::TutorialTrack::GuidedTour, 2) => {
            &WRITE_SAVE
        }
        (onboarding::TutorialTrack::QuickStart, 2) | (onboarding::TutorialTrack::GuidedTour, 5) => {
            &COMPILE
        }
        (onboarding::TutorialTrack::GuidedTour, 1) => &CARDS,
        (onboarding::TutorialTrack::GuidedTour, 3) => &REFERENCE,
        (onboarding::TutorialTrack::GuidedTour, 4) => &SEARCH,
        _ => &[],
    }
}

pub(super) const TUTORIAL_NAVIGATION_ACTIONS: [(&str, &str); 9] = [
    ("menu", "Open the menu"),
    ("navigate-menu", "Move the menu highlight to Navigate"),
    ("outline-select", "Highlight Outline"),
    ("outline", "Visit Outline"),
    ("scene", "Open the sample scene"),
    ("write", "Write in the scene"),
    ("save", "Save your writing"),
    ("show-outline", "Use View to switch to the Outline"),
    ("resume", "Resume this tutorial from Help"),
];
