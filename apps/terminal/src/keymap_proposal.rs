use super::*;
use std::fmt::Write as _;

const CONFIG: &str = "docs/default-keybindings-v1.0.proposed.toml";
const REFERENCE: &str = "docs/default-keybindings-v1.0.md";
const INVENTORY: &str = "docs/non-menu-keybindings-v1.0.proposed.md";
const INVENTORY_HEADING: &str = "## Complete registry disposition inventory\n";
const UNMAPPED_START: &str = "# BEGIN UNMAPPED MENU TARGETS\n";
const UNMAPPED_END: &str = "# END UNMAPPED MENU TARGETS";
const MENUS: [(&str, &str, &str); 14] = [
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
    ("Table", "Alt+A", ""),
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
        if id.is_empty() {
            assert!(
                !config.commands.contains_key(chord),
                "an unregistered menu must not use a fictitious ID"
            );
        } else {
            assert_eq!(config.commands.get(chord).map(String::as_str), Some(id));
        }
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

fn approved_menu_rows() -> Vec<(String, String, String, String, String)> {
    let spec = fs::read_to_string(path("docs/menu-design-v1.0.md")).expect("read menu design");
    let mut current = None;
    let mut rows = Vec::new();
    for line in spec.lines() {
        if line.starts_with("## ") {
            current = MENUS.iter().find(|(menu, _, _)| {
                line.strip_prefix("## ")
                    .is_some_and(|heading| heading.starts_with(&format!("{menu} — ")))
            });
        }
        let Some((menu, opener, _)) = current else {
            continue;
        };
        let cells = line.split('|').map(str::trim).collect::<Vec<_>>();
        if cells.len() != 5 {
            continue;
        }
        let key = cells[1];
        if key.len() != 1
            || !key
                .chars()
                .next()
                .is_some_and(|character| character.is_ascii_uppercase() || character == '/')
        {
            continue;
        }
        rows.push((
            (*menu).to_owned(),
            (*opener).to_owned(),
            key.to_owned(),
            cells[2].to_owned(),
            cells[3].to_owned(),
        ));
    }
    rows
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
    let rows = approved_menu_rows();
    let approved_rows = rows
        .iter()
        .filter(|(_, _, _, label, _)| !label.contains("mnemonic pending review"))
        .collect::<Vec<_>>();
    let mapped_rows = approved_rows
        .iter()
        .filter(|(_, opener, key, _, _)| {
            config.contexts.get("menu").is_some_and(|bindings| {
                bindings.contains_key(&format!("{opener}, {}", key.to_ascii_lowercase()))
            })
        })
        .count();
    let mut out = String::from(
        "# Proposed Standard keybindings — v1.0\n\n\
         **Review only. Not activated.** Edit \
         [`default-keybindings-v1.0.proposed.toml`](default-keybindings-v1.0.proposed.toml), \
         not this generated reference. No active defaults, user preferences or project keymaps \
         are changed. Thirteen menus and the contextual Table menu are approved; this incomplete native proposal \
         requires separate author review before default activation under #83.\n\n\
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
         and context/conflict validators and checks this reference is current. The 80% usable \
         coverage target remains an open release requirement, not a test of allocated strings. \
         Neither command starts the application or installs a keymap.\n\n\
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
        "| Measure | Evidence |\n|---|---|\n\
         | Visible menu rows with specified mnemonic | {0}/{0} (100%) of {0} rows in the \
         current approved-row table have a target sequence; Figure and other #84/#85 additions without \
         approved mnemonics are excluded. This is specification coverage, not working accessibility. |\n\
         | Visible rows with candidate native mapping | {mapped_rows}/{0} ({1:.1}%); \
         some candidates are partial and the menu bridge is not implemented. |\n\
         | Visible rows with verified working keyboard routes | Unknown; every contextual route and effect still needs production verification. |\n\
         | Distinct author-facing commands with usable default shortcuts | Unknown; \
         the author-facing denominator, runtime precedence and effects are not fully verified. \
         The minimum remains 80%; generic palette access does not count. |\n\
         | Author-facing commands custom-bindable | Unknown; the 100% target remains \
         open pending dispatcher, contexts, implicit operations and argument-dialogue audit. |\n\
         | Contextual dialogue accessibility | Not measured; field precedence, modal \
         navigation and individual actions require production and human checks. |\n\
         | Proposed / implemented / tested | Candidate mappings are listed below. Native \
         parse/conflict tests do not establish production delivery or human acceptance. |\n",
        approved_rows.len(),
        100.0 * mapped_rows as f64 / approved_rows.len() as f64,
    )
    .unwrap();
    writeln!(
        out,
        "**Explicit proposal allocation: {}/{} ({:.1}%)** distinct registry actions have \
         a proposed route, of which **{}/{} ({:.1}%)** have a proposed non-menu binding. \
         The denominator conservatively includes all registry actions, including internal \
         or argument-taking entries; the author-facing denominator has not yet been audited. \
         These are allocation counts, not usable coverage: menu routes need dispatcher work, \
         some underlying commands implement only part of the approved action, and neither \
         terminal delivery nor resulting side effects have been verified for this proposal. \
         The 80% usable author-facing target and 100% visible-route target remain unverified \
         and must not be inferred from these numbers. Inherited bindings are listed separately.\n",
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
         strokes use commas. `Alt+F, n` means Alt+F, release, then N.\n\n\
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
    for (menu, opener, id) in MENUS {
        let (keys, command) = if id.is_empty() {
            (
                format!("`{opener}` (target only)"),
                "**Requires registration**".into(),
            )
        } else {
            (
                bindings_for(config, id)
                    .into_iter()
                    .map(|(_, key)| format!("`{key}`"))
                    .collect::<Vec<_>>()
                    .join("; "),
                format!("`{id}`"),
            )
        };
        writeln!(out, "| {menu} | {keys} | {command} |").unwrap();
    }
    out.push_str(
        "\n## Approved visible rows and candidate registry mappings\n\n\
         This inventory is generated from the approved design and the editable TOML. \
         An ID identifies a candidate existing command, not complete semantics, availability \
         or a working route. **Unmapped** means no candidate has been assigned; it does \
         not by itself establish that no underlying command exists. Direct shortcuts \
         are approved target assignments, not evidence that they work.\n\n\
         | Menu | Mnemonic | Approved action | Approved direct shortcut | Candidate registry ID |\n\
         |---|---|---|---|---|\n",
    );
    for (menu, opener, key, label, direct) in approved_menu_rows() {
        let sequence = format!("{opener}, {}", key.to_ascii_lowercase());
        let id = config
            .contexts
            .get("menu")
            .and_then(|bindings| bindings.get(&sequence))
            .map_or_else(|| "**Unmapped**".to_owned(), |id| format!("`{id}`"));
        writeln!(
            out,
            "| {menu} | `{key}` | {} | {} | {id} |",
            markdown_cell(&label),
            markdown_cell(&direct)
        )
        .unwrap();
    }
    out.push_str(
        "\nThe single-letter menu mnemonics are approved in \
         [the consolidated design](menu-design-v1.0.md); this proposal includes only rows \
         with candidate existing registry IDs. Some IDs are partial implementations, not \
         equivalent complete dialogues. Missing rows must not be assigned to unrelated IDs. \
         Menus must be visibly labelled and accept rapid input before rendering. The table \
         above reflects the #31 rows and the #83 Table decision: #84/#85 replace Picture with \
         Figure and add object, index, cross-reference and generated-content actions; \
         their placement, mnemonics and registry mappings remain to be reviewed. See \
         the consolidated design. They are not represented in this TOML or its counts. \
         The #88–#93 amendments add continuous editing, structural operations, \
         collections, individual templates, semantic editing and publication controls. \
         Their missing commands and any new bindings are likewise not represented or \
         approved; related existing IDs are not proof of equivalent workflows.\n\n\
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
         | Table menu and cells | Alt+A and the approved contextual Table rows/grid controls \
         require a table context, registered commands and dispatcher support. No fictitious IDs are emitted. |\n\
         | Case conversion | Alt+C then U/L/T/S/I is approved. U/L/T use candidate existing IDs; \
         they support selection or word-at-caret/advance, but document-language and semantic \
         editing handling remain incomplete. Sentence \
         and invert lack IDs; all require correct Unicode, language and undo semantics. |\n\
         | Numbered bookmarks | Alt+N then 0–9 and the Bookmarks dialogue need registered \
         commands and a menu-prefix bridge; existing passage bookmarks are not equivalent. |\n\
         | Outline and Cards | Ctrl+G/group, Ctrl+Shift+G/ungroup, Ctrl+D/duplicate, \
         branch expansion, bare navigation/selection and fine-grained context require \
         additional IDs, reserved-key and dispatcher changes. |\n\
         | Underline | Ctrl+U approved; no registered underline command, so no fictitious ID is emitted. |\n\
         | Insert in Editor | Toggle insert/overtype (thin underline/block caret); no registered command and bare first-stroke Insert is rejected by the native parser. |\n\
         | Insert in Outline/Cards | Existing create-scene behavior retained; bare Insert cannot be restated in native TOML. Editor/Outline reuse needs finer contexts. |\n\
         | Forward word deletion | Ctrl+Delete proposed; current `edit.delete-word` does not distinguish backward/forward actions in its registry identity. Verify/add the directional operation rather than bind the wrong action. |\n\
         | Cut/copy current line | No new default assigned; no distinct registered line commands. Ctrl+K conflicts with the approved hyperlink intention. |\n\
         | Paste Special, paragraph alignment and other #81 additions | Not represented unless a corresponding registry command exists; no invented IDs or claim of scope completion. |\n\
         | Unbinding / scoped Outline-only entries | Native override schema has no explicit unbind, inheritance reset or Outline-specific context. Requires implementation before claiming an authoritative replacement default map. |\n\n\
         ## Preserved pane commands and ordinary controls\n\n\
         Ctrl+Backslash (raw 0x1C / Crossterm Ctrl+4 alias), then **Tab, Shift+Tab, 1–4, H, V, \
         X, M, P, S, G, R, L, ?, Esc**: next/previous pane, numbered pane, horizontal/vertical \
         split, close pane, maximise/restore, layouts, swap, grow, reduce, context mode, help, cancel. \
         The newly approved S/G/R/L controls still need implementation and contextual dispatch. These suffixes are \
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
         - Verify Standard and user/project override isolation; bundled WordStar compatibility is no longer mandatory. Check manuscript typing, Unicode, selection, clipboard, undo/recovery and form controls remain unchanged.\n\
         - Exercise every proposed menu route and direct shortcut through the production event loop; confirm visible mnemonic/action equivalence, no cascading menus, shared-pane safety and unchanged accepted pane prefix.\n\n\
         ## Complete registry reference\n\n\
         Within each menu, rows are grouped by proposed context; alternatives share a row. \
         `menu` routes are proposed mnemonic traversal and require the bridge above. \
         Inherited entries describe current defaults, not new assignments or guaranteed availability. \
         Unbound registry entries, if any after author edits, are explicitly marked.\n",
    );
    for (menu, _, _) in MENUS {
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
        if rows.is_empty() {
            continue;
        }
        writeln!(out, "\n### {menu}\n").unwrap();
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

fn registry_disposition_inventory(config: &KeymapFile) -> String {
    let functions = function_bindings(config);
    let mut identities = BTreeMap::<String, Vec<CommandSpec>>::new();
    for command in command_registry() {
        identities
            .entry(action_identity(&command))
            .or_default()
            .push(command);
    }
    let mut categories = BTreeMap::<String, Vec<Vec<CommandSpec>>>::new();
    for commands in identities.into_values() {
        let representative = commands
            .iter()
            .find(|command| !bindings_for(config, command.id).is_empty())
            .unwrap_or(&commands[0]);
        categories
            .entry(category(representative).to_owned())
            .or_default()
            .push(commands);
    }
    let mut out = String::from(
        "## Complete registry disposition inventory\n\n\
         Generated from `command_registry()` and the review-only TOML. Each row represents \
         one distinct dispatch identity; IDs sharing an identity are shown together. \
         The category is a registry label, not a proven runtime context. A declared or \
         proposed binding does not prove accessibility or functional equivalence. \
         “Custom-bindable” below means the native validator accepts the registered ID; \
         actual dispatch, scope, argument forms and side effects still need verification. \
         Missing required operations are listed in the contextual tables above and \
         the generated reference; they cannot be bound until registered. Multi-cursor \
         development is deferred, not ordinary selection or find/replace. Generic \
         command search is infrastructure, not a shortcut for other commands.\n\n\
         Regenerate this section with `cargo test --offline -p writers-ide-terminal \
         --bin writers-ide-terminal keymap_proposal::regenerate_disposition_inventory \
         -- --ignored --exact`. Validate both generated documents with \
         `keymap_proposal::proposal_and_reference_are_valid`.\n",
    );
    for (category, mut groups) in categories {
        groups
            .sort_by(|left, right| (left[0].label, left[0].id).cmp(&(right[0].label, right[0].id)));
        writeln!(
            out,
            "\n### {}\n\n| Command ID / aliases | Operation | Context | Current binding | Proposed binding | Disposition | Conflict / implementation status |\n|---|---|---|---|---|---|---|",
            markdown_cell(&category)
        )
        .unwrap();
        for commands in groups {
            let ids = commands
                .iter()
                .map(|command| format!("`{}`", command.id))
                .collect::<Vec<_>>()
                .join(", ");
            let mut current = BTreeSet::new();
            let mut proposed = BTreeSet::new();
            for command in &commands {
                current.extend(inherited_bindings(config, command, &functions));
                proposed.extend(bindings_for(config, command.id));
            }
            let internal = commands.iter().all(|command| {
                command.id.starts_with("menu.") || command.id == "command.palette-open"
            });
            let deferred = commands.iter().any(|command| {
                matches!(
                    command.id,
                    "edit.cursor-add"
                        | "edit.cursor-clear"
                        | "edit.multi-insert"
                        | "edit.multi-replace"
                )
            });
            let has_direct = proposed.iter().any(|(context, _)| context != "menu");
            let has_menu = proposed.iter().any(|(context, _)| context == "menu");
            let disposition = if internal {
                "Internal menu/search infrastructure or alias"
            } else if deferred {
                "Custom-bindable; further multi-cursor work deferred"
            } else if has_direct {
                "Direct default candidate"
            } else if has_menu {
                "Menu mnemonic candidate"
            } else if !current.is_empty() {
                "Declared/inherited default; unverified"
            } else {
                "Custom-bindable without explicit default; unverified"
            };
            let conflict = if internal {
                "Infrastructure; not counted as coverage for other actions"
            } else if deferred {
                "Existing behavior only; no default or visible entry"
            } else if commands.iter().any(|command| {
                matches!(
                    command.id,
                    "edit.uppercase" | "edit.lowercase" | "edit.title-case"
                )
            }) {
                "Document-language and semantic editing support remain incomplete"
            } else if has_menu {
                "Menu bridge and equivalent dialogue/effects require verification"
            } else if commands.iter().any(|command| command.takes_arguments) {
                "Argument dialogue, contextual availability and effects require verification"
            } else {
                "Precedence, terminal delivery and actual effects require verification"
            };
            let current = if current.is_empty() {
                "None declared; implicit handlers unreviewed".to_owned()
            } else {
                format!(
                    "{} (declared/inherited; reachability unverified)",
                    current.into_iter().collect::<Vec<_>>().join("; ")
                )
            };
            let proposed = if proposed.is_empty() {
                "None explicit".to_owned()
            } else {
                proposed
                    .into_iter()
                    .map(|(context, key)| format!("{key} ({context})"))
                    .collect::<Vec<_>>()
                    .join("; ")
            };
            writeln!(
                out,
                "| {ids} | {} | {} | {} | {} | {disposition} | {conflict} |",
                markdown_cell(commands[0].label),
                markdown_cell(&category),
                markdown_cell(&current),
                markdown_cell(&proposed),
            )
            .unwrap();
        }
    }
    out
}

fn inventory_document(config: &KeymapFile) -> String {
    let document = fs::read_to_string(path(INVENTORY)).expect("read inventory");
    let prefix = document
        .split_once(INVENTORY_HEADING)
        .or_else(|| document.split_once("## Registered non-menu operation inventory\n"))
        .expect("inventory section");
    format!("{}{}", prefix.0, registry_disposition_inventory(config))
}

fn proposal_with_unmapped_targets(config: &KeymapFile) -> String {
    let source = fs::read_to_string(path(CONFIG)).expect("read proposal");
    let (before, remainder) = source.split_once(UNMAPPED_START).expect("start marker");
    let (_, after) = remainder.split_once(UNMAPPED_END).expect("end marker");
    let mut output = format!("{before}{UNMAPPED_START}");
    output.push_str(
        "# Review targets only: not valid bindings until registered and supported.\n\
         # Existing row mnemonics are approved except where explicitly marked pending.\n",
    );
    for (menu, opener, key, label, _) in approved_menu_rows() {
        let sequence = format!("{opener}, {}", key.to_ascii_lowercase());
        if !config
            .contexts
            .get("menu")
            .is_some_and(|bindings| bindings.contains_key(&sequence))
        {
            writeln!(output, "# {sequence} — {menu}: {label}").unwrap();
        }
    }
    output.push_str(UNMAPPED_END);
    output.push_str(after);
    output
}

#[test]
fn proposal_and_reference_are_valid() {
    let config = proposal();
    validate(&config);
    let rows = approved_menu_rows();
    let mut approved = BTreeSet::new();
    for (_, opener, key, _, _) in rows {
        assert!(
            approved.insert(format!("{opener}, {}", key.to_ascii_lowercase())),
            "duplicate approved menu mnemonic"
        );
    }
    assert_eq!(
        approved
            .iter()
            .map(|sequence| sequence.split(',').next().unwrap())
            .collect::<BTreeSet<_>>()
            .len(),
        MENUS.len(),
        "every approved menu must have rows"
    );
    for (sequence, id) in &config.contexts["menu"] {
        assert_eq!(
            parse_key_sequence(sequence).unwrap().len(),
            2,
            "{sequence} → {id} is not an approved single-letter menu route"
        );
        assert!(
            approved.contains(sequence),
            "{sequence} → {id} is absent from the approved menu design"
        );
    }
    assert_eq!(
        fs::read_to_string(path(REFERENCE)).unwrap(),
        reference(&config)
    );
    assert_eq!(
        fs::read_to_string(path(INVENTORY)).unwrap(),
        inventory_document(&config)
    );
    assert_eq!(
        fs::read_to_string(path(CONFIG)).unwrap(),
        proposal_with_unmapped_targets(&config)
    );
}

#[test]
fn disposition_inventory_includes_each_registered_id_once() {
    let registry = command_registry();
    let expected = registry
        .iter()
        .map(|command| command.id.to_owned())
        .collect::<BTreeSet<_>>();
    let generated = registry_disposition_inventory(&proposal());
    let mut actual = BTreeSet::new();
    let mut rows = 0;
    for line in generated.lines().filter(|line| line.starts_with("| `")) {
        rows += 1;
        let ids = line.split('|').nth(1).unwrap();
        for id in ids.split('`').skip(1).step_by(2) {
            assert!(actual.insert(id.to_owned()), "duplicate registry ID {id}");
        }
    }
    assert_eq!(actual, expected);
    assert_eq!(
        rows,
        registry
            .iter()
            .map(action_identity)
            .collect::<BTreeSet<_>>()
            .len()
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
#[ignore = "explicitly regenerate the registry disposition inventory"]
fn regenerate_disposition_inventory() {
    let config = proposal();
    validate(&config);
    fs::write(path(INVENTORY), inventory_document(&config)).unwrap();
}

#[test]
#[ignore = "refresh review-only annotations for unmapped approved menu rows"]
fn regenerate_unmapped_targets() {
    let config = proposal();
    validate(&config);
    fs::write(path(CONFIG), proposal_with_unmapped_targets(&config)).unwrap();
}

#[test]
#[ignore = "emit registry data for review inventories without loading user configuration"]
fn export_registry_inventory() {
    for command in command_registry() {
        println!(
            "REGISTRY\t{}",
            serde_json::json!({
                "id": command.id,
                "action": action_identity(&command),
                "label": command.label,
                "description": command.description,
                "category": command.category,
                "shortcuts": command.default_shortcuts,
                "takes_arguments": command.takes_arguments,
            })
        );
    }
}
