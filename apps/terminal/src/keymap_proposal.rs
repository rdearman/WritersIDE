use super::*;
use std::fmt::Write as _;

const CONFIG: &str = "docs/default-keybindings-v1.0.proposed.toml";
const REFERENCE: &str = "docs/default-keybindings-v1.0.md";
const MENUS: [(&str, &str, &str); 13] = [
    ("File", "Alt+F", "menu.file"),
    ("Edit", "Alt+E", "menu.edit"),
    ("Insert", "Alt+I", "menu.insert"),
    ("Format", "Alt+O", "menu.format"),
    ("Navigate", "Alt+N", "menu.navigate"),
    ("View", "Alt+V", "menu.view"),
    ("Buffer", "Alt+B", "menu.buffer"),
    ("Review", "Alt+R", "menu.review"),
    ("Publish", "Alt+P", "menu.publish"),
    ("Tools", "Alt+T", "menu.tools"),
    ("Help", "Alt+H", "menu.help"),
    ("Outline", "Alt+U", "menu.scene"),
    ("Research", "Alt+S", "menu.research"),
];

fn path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative)
}

fn proposal() -> KeymapFile {
    toml::from_str(&fs::read_to_string(path(CONFIG)).expect("read proposal")).expect("native TOML")
}

fn category(command: &CommandSpec) -> &str {
    MENUS
        .iter()
        .find(|(_, _, id)| *id == command.id)
        .map_or_else(|| menu_category(command), |(menu, _, _)| *menu)
}

fn bindings_for(config: &KeymapFile, id: &str) -> Vec<(String, String)> {
    let mut bindings = config
        .commands
        .iter()
        .filter(|(_, command)| *command == id)
        .map(|(key, _)| ("global".into(), key.clone()))
        .collect::<Vec<_>>();
    for (context, commands) in &config.contexts {
        bindings.extend(
            commands
                .iter()
                .filter(|(_, command)| *command == id)
                .map(|(key, _)| (context.clone(), key.clone())),
        );
    }
    bindings
}

fn action_identity(command: &CommandSpec) -> String {
    if command.action == CommandAction::LegacyPalette {
        format!("palette:{}", command.palette_prefix.expect("legacy target"))
    } else {
        format!("{:?}", command.action)
    }
}

fn function_bindings(config: &KeymapFile) -> Vec<(u8, Workspace)> {
    let fixture = tempfile::tempdir().expect("isolated validation directory");
    let file = fixture.path().join("proposal.toml");
    fs::write(&file, toml::to_string(config).unwrap()).unwrap();
    load_bindings_from(&file, &fixture.path().join("no-project"))
        .expect("native function-key workspace validation")
}

fn inherited_bindings(
    config: &KeymapFile,
    command: &CommandSpec,
    functions: &[(u8, Workspace)],
) -> Vec<String> {
    let mut keys = if config.commands.values().any(|id| id == command.id) {
        Vec::new()
    } else if let CommandAction::Workspace(workspace) = command.action {
        functions
            .iter()
            .filter(|(_, target)| *target == workspace)
            .map(|(number, _)| format!("F{number}"))
            .collect()
    } else {
        command
            .default_shortcuts
            .iter()
            .map(|key| (*key).to_owned())
            .collect()
    };
    let contextual = match command.id {
        "scene.create" => Some("Insert (Outline/Cards)"),
        "structure.chapter" => Some("Shift+Insert (Outline/Cards)"),
        "structure.section" => Some("Ctrl+Shift+Insert (Outline/Cards)"),
        "outline.move-up" => Some("Shift+Up (Outline/Cards)"),
        "outline.move-down" => Some("Shift+Down (Outline/Cards)"),
        "outline.promote" => Some("Shift+Left (Outline/Cards)"),
        "outline.demote" => Some("Shift+Right (Outline/Cards)"),
        "document.rename-heading" => Some("Ctrl+R (Outline/Cards)"),
        "window.next" => Some(r"Ctrl+\, Tab"),
        "window.previous" => Some(r"Ctrl+\, Shift+Tab"),
        "window.split-top-bottom" => Some(r"Ctrl+\, H"),
        "window.split-side-by-side" => Some(r"Ctrl+\, V"),
        "window.close" => Some(r"Ctrl+\, X"),
        "window.maximize" => Some(r"Ctrl+\, M"),
        _ => None,
    };
    if let Some(key) = contextual {
        keys.push(key.into());
    }
    keys
}

fn audit(config: &KeymapFile) -> Vec<String> {
    let registry = command_registry();
    let mut findings = BTreeSet::new();
    for (key, id) in &config.commands {
        let event = parse_shortcut(key).expect("validated chord");
        for command in &registry {
            if command.id != id
                && command.default_shortcuts.iter().any(|shortcut| {
                    parse_effective_shortcut(shortcut).is_ok_and(|other| {
                        same_keycode(event.code, other.code) && event.modifiers == other.modifiers
                    })
                })
            {
                findings.insert(format!(
                    "Proposed global `{key}` → `{id}` supersedes inherited `{}` → `{}`; approval required.",
                    command.default_shortcuts.join(" / "),
                    command.id
                ));
            }
        }
    }
    for (context, bindings) in &config.contexts {
        for (key, id) in bindings {
            let sequence = parse_key_sequence(key).expect("validated sequence");
            for (global, global_id) in &config.commands {
                let event = parse_shortcut(global).expect("validated global chord");
                if key_sequence_starts_with(&sequence, &[event]) {
                    if context == "menu"
                        && MENUS.iter().any(|(_, _, menu_id)| *menu_id == global_id)
                    {
                        findings.insert(format!(
                            "Menu bridge required: global `{global}` → `{global_id}` currently consumes the opener before `{context}` descendants can complete."
                        ));
                    } else {
                        findings.insert(format!(
                            "SHADOWED: {context} `{key}` → `{id}` is intercepted by global `{global}` → `{global_id}`."
                        ));
                    }
                }
            }
        }
    }
    findings.into_iter().collect()
}

fn validate(config: &KeymapFile) {
    assert_eq!(config.profile, Some(EditorKeymapProfile::Standard));
    validate_command_binding_config(config).expect("native binding validation");
    merge_context_keymap_configs(vec![config.clone()])
        .expect("native effective context validation");
    function_bindings(config);
    for (_, chord, id) in MENUS {
        assert_eq!(config.commands.get(chord).map(String::as_str), Some(id));
    }
    assert!(
        !config.commands.iter().any(|(key, id)| {
            parse_shortcut(key).is_ok_and(|event| {
                event.code == KeyCode::Char('4') && event.modifiers == KeyModifiers::CONTROL
            }) && id != "window.prefix"
        }),
        "accepted pane prefix must not be reassigned"
    );
    assert!(
        audit(config)
            .iter()
            .all(|finding| !finding.starts_with("SHADOWED:")),
        "unintended global/context shadowing: {:?}",
        audit(config)
    );
}

fn markdown_cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

fn reference(config: &KeymapFile) -> String {
    let registry = command_registry();
    let functions = function_bindings(config);
    let identities = registry
        .iter()
        .map(action_identity)
        .collect::<BTreeSet<_>>();
    let assigned = registry
        .iter()
        .filter(|command| !bindings_for(config, command.id).is_empty())
        .map(action_identity)
        .collect::<BTreeSet<_>>();
    let direct = registry
        .iter()
        .filter(|command| {
            bindings_for(config, command.id)
                .iter()
                .any(|(context, _)| context != "menu")
        })
        .map(action_identity)
        .collect::<BTreeSet<_>>();
    let mut out = String::from(
        "# Proposed Standard keybindings — v1.0\n\n\
         **Review only. Not activated.** Edit \
         [`default-keybindings-v1.0.proposed.toml`](default-keybindings-v1.0.proposed.toml), \
         not this generated reference. No active defaults, user preferences or project keymaps \
         are changed. Individual assignments require author approval and a separate implementation issue.\n\n\
         ## Regenerate and validate\n\n\
         From the repository root:\n\n\
         ```sh\n\
         cargo test --offline -p writers-ide-terminal --bin writers-ide-terminal \
         keymap_proposal::regenerate_reference -- --ignored --exact\n\
         cargo test --offline -p writers-ide-terminal --bin writers-ide-terminal \
         keymap_proposal::proposal_and_reference_are_valid -- --exact\n\
         ```\n\n\
         The first command reads the editable TOML and regenerates only this document. \
         The second uses the application's actual `KeymapFile`, key parser, command registry \
         and context/conflict validators, checks this reference is current and enforces the \
         80% proposed-allocation target. Neither command starts the application or installs a keymap.\n\n\
         ## Scope and coverage\n\n",
    );
    writeln!(
        out,
        "Registry: **{} IDs**, **{} distinct dispatch actions**. Aliases sharing an action \
         count once; legacy actions are distinguished by their dispatch target. \
         Palette aliases and alternative shortcuts do not increase the denominator.\n",
        registry.len(),
        identities.len()
    )
    .unwrap();
    writeln!(
        out,
        "**Proposed allocation: {}/{} ({:.1}%)** distinct actions have an explicit proposed \
         route. **{}/{} ({:.1}%)** have a proposed non-menu binding. These are configuration \
         coverage measures, not functional acceptance or measured terminal reachability. \
         In particular, menu descendants need the dispatcher work below; inherited bindings \
         are listed separately and do not inflate proposed coverage.\n",
        assigned.len(),
        identities.len(),
        100.0 * assigned.len() as f64 / identities.len() as f64,
        direct.len(),
        identities.len(),
        100.0 * direct.len() as f64 / identities.len() as f64
    )
    .unwrap();
    out.push_str(
        "All registry entries are conservatively included, including advanced commands and \
         argument-taking actions. A binding does not establish that its command is complete, \
         available in every workspace or usable without further author-facing forms. \
         Commands absent from the registry are explicitly listed below, outside this denominator.\n\n\
         ## Context and inheritance\n\n\
         Native TOML supports `profile`, `[bindings]` (function-key workspaces), `[commands]` \
         (global single chords), and `[contexts.editor|navigation|dialog|menu]` (1–4 chords). \
         This proposal does not invent new schema fields. Modified chords use `+`; sequential \
         strokes use commas. Examples: `Alt+F, n, p` means Alt+F, release, N, release, P.\n\n\
         `global` bindings are checked before contextual ones. `editor` currently means the \
         Editor workspace, including some read-only activities; `navigation` means every other \
         non-modal workspace, not Outline alone. Dialog and menu capture precede ordinary editing. \
         The approved finer-grained authoring contexts must be enforced before activation.\n\n\
         Unspecified bindings inherit Standard, then user overrides, then project overrides; \
         this is an override file, not a replacement/unbinding schema. A configured global alias \
         replaces that command's displayed inherited alternatives. Contextual aliases do not \
         remove its global defaults. Reserved Ctrl+S/Z/Y/Shift+Z/G/Tab and F3/Shift+F3 cannot \
         currently be restated in TOML; their actual registry defaults are shown as inherited. \
         Optional F-keys never provide the only proposed route.\n\n\
         ## Approved menu families\n\n\
         | Menu | Opener | Stable command |\n\
         |---|---|---|\n",
    );
    for (menu, _, id) in MENUS {
        let keys = bindings_for(config, id)
            .into_iter()
            .map(|(_, key)| format!("`{key}`"))
            .collect::<Vec<_>>()
            .join("; ");
        writeln!(out, "| {menu} | {keys} | `{id}` |").unwrap();
    }
    out.push_str(
        "\nMenu descendants below are flat mnemonic labels, not cascading visual submenus. \
         The two-letter command labels are proposals, not already-approved individual assignments. \
         They allow large menus without arbitrary Ctrl-prefix families; \
         they must be visibly labelled, prefix-free and accept rapid input before rendering.\n\n\
         ## Required implementation and conflict audit\n\n\
         **Do not install this proposal yet.** Native parsing and same-context validation \
         pass, but do not prove runtime menu traversal. Current global menu openers consume \
         the first chord, whereas native sequences expect to receive the whole sequence in \
         one context. A menu bridge must retain the opener, display mnemonic labels and \
         dispatch subsequent printable strokes; arbitrary cross-context sequences must not \
         bypass modal capture. This is a known implementation dependency, not a resolved conflict.\n\n",
    );
    for finding in audit(config) {
        writeln!(out, "- {finding}").unwrap();
    }
    out.push_str(
        "\nFurther baseline conflicts/constraints: F3 names both Cards and Find Next in the \
         registry (workspace/context precedence matters). Ctrl+Tab is reserved and has historical \
         Reference/pane-navigation conflicts; no new assignment is proposed. Ctrl+W conventionally \
         closes a buffer here, replacing its inherited Close Project role only after approval. \
         Broad navigation bindings must be limited to a valid Outline/Cards selection; editor \
         formatting and editing commands must not intercept reference/review/form input. \
         The native validator does not independently resolve these semantic restrictions.\n\n\
         ## Unregistered or not natively expressible\n\n\
         | Requirement | Proposal / reason not assigned in TOML |\n\
         |---|---|\n\
         | Underline | Ctrl+U proposed; no registered underline command, so no fictitious ID is emitted. |\n\
         | Insert in Editor | Toggle insert/overtype (thin underline/block caret); no registered command and bare first-stroke Insert is rejected by the native parser. |\n\
         | Insert in Outline/Cards | Existing create-scene behavior retained; bare Insert cannot be restated in native TOML. Editor/Outline reuse needs finer contexts. |\n\
         | Forward word deletion | Ctrl+Delete proposed; current `edit.delete-word` does not distinguish backward/forward actions in its registry identity. Verify/add the directional operation rather than bind the wrong action. |\n\
         | Cut/copy current line | Ctrl+K / Ctrl+Shift+C proposed, subject to terminal interception; no distinct registered line commands. Preserve selection precedence; do not silently relabel selection-only actions. |\n\
         | Paste Special, paragraph alignment and other #81 additions | Not represented unless a corresponding registry command exists; no invented IDs or claim of scope completion. |\n\
         | Unbinding / scoped Outline-only entries | Native override schema has no explicit unbind, inheritance reset or Outline-specific context. Requires implementation before claiming an authoritative replacement default map. |\n\n\
         ## Preserved pane commands and ordinary controls\n\n\
         Ctrl+Backslash (raw 0x1C / Crossterm Ctrl+4 alias), then **Tab, Shift+Tab, 1–4, H, V, \
         X, M, P, ?, Esc** remains unchanged: next/previous pane, numbered pane, horizontal/vertical \
         split, close pane, maximise/restore, layouts, help, cancel. These built-in suffixes are \
         not new TOML assignments; the native sequence parser cannot spell bare Tab or Esc as \
         subsequent chords. No F6 or arrow-based pane focus is introduced.\n\n\
         Ordinary cursor/selection keys, Enter/Escape, Tab/Shift+Tab field traversal and mouse \
         interaction remain native controls, not falsely counted registry commands. Shift+Insert \
         remains chapter creation in Outline/Cards, not a global reassignment of terminal paste. \
         Ctrl+Insert/Shift+Insert clipboard alternatives need capability/context resolution \
         rather than overriding accepted structural insertion silently.\n\n\
         ## Terminal / SSH compatibility and UAT checklist\n\n\
         This proposal makes **no new target-terminal verification claim**. Local Linux PTYs \
         cannot establish Windows Terminal/SSH/tmux delivery; Alpha 89 recorded no decoded \
         Ctrl+V despite successful menu Paste. Keep that delivery defect open.\n\n\
         - Alt letters commonly arrive as Esc plus letter; terminal/desktop mnemonics may intercept them. Test every approved opener locally and over SSH/tmux, including rapid suffixes and cancellation.\n\
         - Ctrl+I/Tab, Ctrl+M/Enter, Ctrl+H/Backspace and Ctrl+[/Esc share legacy encodings. Ctrl+B/I formatting must not break Tab/forms or tmux's Ctrl+B prefix. Retain menu alternatives.\n\
         - Ctrl+S/Q can be intercepted by XON/XOFF; Ctrl+C by terminal signal processing; Ctrl+Z by job control; Ctrl+W by browser-hosted terminals. Verify actual events, not shortcut-label presence.\n\
         - Ctrl+Shift+letter may collapse to Ctrl+letter without an enhanced keyboard protocol. Ctrl+Shift+C/V is often intercepted by the terminal clipboard; prefer ordinary Ctrl+C/V when delivered and keep menus usable.\n\
         - Ctrl+Backspace/Delete, Shift+Insert, Ctrl+Shift+Insert and shifted arrows vary by terminal. Test byte/event decoding and focused-context routing separately. Ctrl+Backslash/Ctrl+4 and Ctrl+//Ctrl+7 aliases must remain safe.\n\
         - Verify global/context/inherited precedence, approved overrides, ambiguous prefixes, unavailable commands, invalid-config recovery and guaranteed menu/palette access.\n\
         - Verify Standard, WordStar and user/project override isolation; proposal tests never write those locations. Check manuscript typing, Unicode, selection, clipboard, undo/recovery and form controls remain unchanged.\n\
         - Exercise every proposed menu route and direct shortcut through the production event loop; confirm visible mnemonic/action equivalence, no cascading menus, shared-pane safety and unchanged accepted pane prefix.\n\n\
         ## Complete registry reference\n\n\
         Within each menu, rows are grouped by proposed context; alternatives share a row. \
         `menu` routes are proposed mnemonic traversal and require the bridge above. \
         Inherited entries describe current defaults, not new assignments or guaranteed availability. \
         Unbound registry entries, if any after author edits, are explicitly marked.\n",
    );
    for (menu, _, _) in MENUS {
        writeln!(out, "\n### {menu}\n").unwrap();
        let mut rows = registry
            .iter()
            .filter(|command| category(command) == menu)
            .map(|command| {
                let assigned = bindings_for(config, command.id);
                let context = assigned
                    .iter()
                    .map(|(context, _)| context.as_str())
                    .min()
                    .unwrap_or("unbound")
                    .to_owned();
                (context, command, assigned)
            })
            .collect::<Vec<_>>();
        rows.sort_by(|left, right| {
            (&left.0, left.1.label, left.1.id).cmp(&(&right.0, right.1.label, right.1.id))
        });
        let mut last_context = String::new();
        for (context, command, assigned) in rows {
            if context != last_context {
                writeln!(
                    out,
                    "\n#### {context}\n\n| Command | Proposed bindings (context) | Inherited alternatives | Notes / stable ID |\n|---|---|---|---|"
                )
                .unwrap();
                last_context = context;
            }
            let proposed = if assigned.is_empty() {
                "**UNBOUND — no explicit proposal; author allocation needed**".into()
            } else {
                assigned
                    .iter()
                    .map(|(context, key)| format!("`{key}` ({context})"))
                    .collect::<Vec<_>>()
                    .join("; ")
            };
            let mut inherited = inherited_bindings(config, command, &functions)
                .iter()
                .map(|key| format!("`{key}`"))
                .collect::<Vec<_>>()
                .join("; ");
            if config.commands.values().any(|id| id == command.id)
                && !command.default_shortcuts.is_empty()
            {
                if !inherited.is_empty() {
                    inherited.push_str("; ");
                }
                inherited.push_str("global defaults replaced by proposed aliases");
            }
            let note = if command.takes_arguments {
                "Arguments/author form required; "
            } else {
                ""
            };
            writeln!(
                out,
                "| {} | {} | {} | {note}`{}` — {} |",
                markdown_cell(command.label),
                markdown_cell(&proposed),
                markdown_cell(&inherited),
                command.id,
                markdown_cell(command.description)
            )
            .unwrap();
        }
    }
    out
}

#[test]
fn proposal_and_reference_are_valid() {
    let config = proposal();
    validate(&config);
    let registry = command_registry();
    let actions = registry
        .iter()
        .map(action_identity)
        .collect::<BTreeSet<_>>();
    let assigned = registry
        .iter()
        .filter(|command| !bindings_for(&config, command.id).is_empty())
        .map(action_identity)
        .collect::<BTreeSet<_>>();
    assert!(assigned.len() * 100 >= actions.len() * 80);
    assert_eq!(
        fs::read_to_string(path(REFERENCE)).unwrap(),
        reference(&config)
    );
}

#[test]
#[ignore = "explicitly regenerate the reference from the editable proposal; never activates it"]
fn regenerate_reference() {
    let config = proposal();
    validate(&config);
    fs::write(path(REFERENCE), reference(&config)).unwrap();
}

#[test]
#[ignore = "one-time registry-derived proposal bootstrap; refuses to overwrite author edits"]
fn bootstrap_proposal() {
    assert!(
        !path(CONFIG).exists(),
        "never overwrite an existing proposal"
    );
    let mut config = KeymapFile {
        profile: Some(EditorKeymapProfile::Standard),
        ..Default::default()
    };
    for (_, key, id) in MENUS {
        config.commands.insert(key.into(), id.into());
    }
    for (key, id) in [
        ("Ctrl+N", "file.new-project"),
        ("Ctrl+O", "file.open-project"),
        ("Ctrl+Shift+S", "file.save-as"),
        ("Ctrl+W", "window.close-buffer"),
        ("Ctrl+Shift+W", "file.close-project"),
        ("Ctrl+Q", "file.quit"),
        ("Ctrl+X", "edit.cut-selection"),
        ("Ctrl+C", "edit.copy-selection"),
        ("Ctrl+V", "edit.paste-clipboard"),
        ("Ctrl+A", "edit.select-all"),
        ("Ctrl+F", "search.find-panel"),
        ("Ctrl+H", "search.replace-panel"),
        ("Ctrl+P", "command.palette-open"),
        ("Ctrl+Shift+P", "command.palette-open"),
        ("Ctrl+/", "menu.main"),
        ("Alt+M", "menu.main"),
        ("Ctrl+PageDown", "window.next-buffer"),
        ("Ctrl+PageUp", "window.previous-buffer"),
    ] {
        config.commands.insert(key.into(), id.into());
    }
    for (context, keys) in [
        (
            "editor",
            vec![
                ("Ctrl+B", "edit.bold-selection"),
                ("Ctrl+I", "edit.italic-selection"),
                ("Ctrl+D", "edit.duplicate-selection"),
                ("Ctrl+Backspace", "edit.delete-word"),
                ("Ctrl+Shift+Delete", "edit.delete-sentence"),
                ("Ctrl+Shift+A", "edit.uppercase"),
                ("Ctrl+Shift+L", "edit.lowercase"),
                ("Ctrl+Shift+T", "edit.title-case"),
            ],
        ),
        (
            "navigation",
            vec![
                ("Shift+Insert", "structure.chapter"),
                ("Ctrl+Shift+Insert", "structure.section"),
                ("Shift+Up", "outline.move-up"),
                ("Shift+Down", "outline.move-down"),
                ("Shift+Left", "outline.promote"),
                ("Shift+Right", "outline.demote"),
                ("Ctrl+R", "document.rename-heading"),
            ],
        ),
    ] {
        config.contexts.insert(
            context.into(),
            keys.into_iter()
                .map(|(key, id)| (key.into(), id.into()))
                .collect(),
        );
    }
    let mut registry = command_registry();
    registry.sort_by_key(|command| (command.menu_priority, command.id));
    let menu_bindings = config.contexts.entry("menu".into()).or_default();
    let mut used = BTreeSet::new();
    for command in registry {
        if MENUS.iter().any(|(_, _, id)| *id == command.id) {
            continue;
        }
        let (_, opener, _) = MENUS
            .iter()
            .find(|(menu, _, _)| *menu == category(&command))
            .expect("every registry entry has a menu");
        let letters = command
            .label
            .chars()
            .filter(char::is_ascii_alphabetic)
            .map(|ch| ch.to_ascii_lowercase())
            .collect::<Vec<_>>();
        let initials = command
            .label
            .split(|ch: char| !ch.is_ascii_alphabetic())
            .filter_map(|word| word.chars().next())
            .map(|ch| ch.to_ascii_lowercase())
            .collect::<Vec<_>>();
        let mut candidates = Vec::new();
        for (index, &first) in initials.iter().enumerate() {
            for (other, &second) in initials.iter().enumerate() {
                if index != other {
                    candidates.push((first, second));
                }
            }
        }
        for (index, &first) in letters.iter().enumerate() {
            for (other, &second) in letters.iter().enumerate() {
                if index != other {
                    candidates.push((first, second));
                }
            }
        }
        for first in 'a'..='z' {
            for second in 'a'..='z' {
                candidates.push((first, second));
            }
        }
        let key = candidates
            .into_iter()
            .map(|(first, second)| format!("{opener}, {first}, {second}"))
            .find(|candidate| used.insert(candidate.clone()))
            .expect("enough flat mnemonic labels");
        menu_bindings.insert(key, command.id.into());
    }
    validate(&config);
    let header = "# REVIEW-ONLY Standard proposal for #31; NOT installed or activated.\n\
                  # Native KeymapFile schema. Edit assignments here, then regenerate the reference.\n\
                  # Menu sequences propose flat mnemonic labels, e.g. Alt+F then N then P.\n\
                  # They require the menu bridge described in default-keybindings-v1.0.md.\n\
                  # Ctrl+S/Z/Y/Shift+Z and accepted Ctrl+Backslash pane commands inherit Standard.\n\
                  # Underline Ctrl+U, overtype Insert and line commands need registry additions.\n\
                  # Do not copy this proposal into live user/project settings before approval.\n\n";
    fs::write(
        path(CONFIG),
        format!("{header}{}", toml::to_string_pretty(&config).unwrap()),
    )
    .unwrap();
    fs::write(path(REFERENCE), reference(&config)).unwrap();
}
