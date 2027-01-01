//! Manuscript assembly and compilation command workflows.
//!
//! These handlers preserve the existing assembly and compiler services.

use super::*;

pub(super) fn handle(state: &mut AppState, cmd: &str) -> Result<bool, Box<dyn std::error::Error>> {
    if let Some(value) = cmd.strip_prefix("assembly-resume ") {
        let id = story_core::AssemblyDraftId(value.trim().parse()?);
        state.open_assembly_draft(id)?;
    } else if cmd == "assembly-drafts" {
        state.message = state
            .app
            .list_assembly_drafts()?
            .into_iter()
            .map(|draft| {
                format!(
                    "{} · assembly {} · {} scenes",
                    draft.id,
                    draft.assembly_id,
                    draft.items.len()
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
    } else if let Some(value) = cmd.strip_prefix("assembly-edit ") {
        let assembly = story_core::AssemblyId(value.trim().parse()?);
        let draft = state.app.create_assembly_draft(assembly)?;
        state.open_assembly_draft(draft.id)?;
    } else if let Some(title) = cmd.strip_prefix("assembly ") {
        let id = state.app.create_assembly(title.trim())?;
        state.message = format!("Created manuscript assembly {id}");
    } else if cmd == "assembly-list" {
        state.message = state
            .app
            .list_assemblies()?
            .into_iter()
            .map(|assembly| format!("{} · {}", assembly.id, assembly.title))
            .collect::<Vec<_>>()
            .join(" | ");
    } else if let Some(rest) = cmd.strip_prefix("assembly-add ") {
        let mut parts = rest.split_whitespace();
        let assembly =
            story_core::AssemblyId(parts.next().ok_or("missing assembly UUID")?.parse()?);
        let scene = SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
        let position = parts.next().ok_or("missing position")?.parse()?;
        let item = state.app.add_assembly_scene(assembly, scene, position)?;
        state.message = format!("Added scene to assembly as item {item}");
    } else if let Some(rest) = cmd.strip_prefix("assembly-add-content ") {
        let mut parts = rest.split_whitespace();
        let assembly =
            story_core::AssemblyId(parts.next().ok_or("missing assembly UUID")?.parse()?);
        let content =
            story_core::ContentUnitId(parts.next().ok_or("missing content-unit UUID")?.parse()?);
        let position = parts.next().ok_or("missing position")?.parse()?;
        let item = state
            .app
            .add_assembly_content_unit(assembly, content, position)?;
        state.message = format!("Added content unit to assembly as item {item}");
    } else if let Some(rest) = cmd.strip_prefix("assembly-move ") {
        let mut parts = rest.split_whitespace();
        let assembly =
            story_core::AssemblyId(parts.next().ok_or("missing assembly UUID")?.parse()?);
        let item = story_core::AssemblyItemId(parts.next().ok_or("missing item UUID")?.parse()?);
        let position = parts.next().ok_or("missing position")?.parse()?;
        state.app.move_assembly_item(assembly, item, position)?;
        state.message = "Moved assembly item; canonical manuscript order is unchanged".into();
    } else if let Some(rest) = cmd.strip_prefix("assembly-include ") {
        let mut parts = rest.split_whitespace();
        let item = story_core::AssemblyItemId(parts.next().ok_or("missing item UUID")?.parse()?);
        let included = match parts.next().ok_or("use on or off")? {
            "on" => true,
            "off" => false,
            _ => return Err("assembly inclusion must be on or off".into()),
        };
        state.app.set_assembly_item_included(item, included)?;
        state.message = format!(
            "Assembly item {}",
            if included { "included" } else { "excluded" }
        );
    } else if let Some(value) = cmd.strip_prefix("assembly-compile ") {
        let assembly = story_core::AssemblyId(value.trim().parse()?);
        let text = state.app.compile_assembly_markdown(assembly)?;
        let destination = state
            .app
            .project_root()
            .join("exports")
            .join(format!("assembly-{assembly}.md"));
        fs::write(&destination, text.as_bytes())?;
        state.message = format!("Compiled assembly to {}", destination.display());
    } else if cmd == "compile-suppressions" {
        let suppressions = state.app.diagnostic_suppressions()?;
        let content = if suppressions.is_empty() {
            "No diagnostic suppressions are recorded.".to_owned()
        } else {
            suppressions
                .iter()
                .map(|entry| {
                    format!(
                        "{} · {} [{}] · {} · {}{}{}",
                        entry.id,
                        entry.rule_id,
                        entry.scope,
                        entry.status,
                        entry.reason,
                        entry
                            .scene_id
                            .as_deref()
                            .map(|id| format!(" · scene {id}"))
                            .unwrap_or_default(),
                        entry
                            .expires_unix_ms
                            .map(|at| format!(" · expires {at}ms"))
                            .unwrap_or_default()
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        state.open_reference_buffer(
            "diagnostic-suppressions:project".into(),
            None,
            "Diagnostic Suppressions".into(),
            content,
        );
        state.focus_other_pane();
    } else if let Some(arguments) = cmd.strip_prefix("compile-suppress ") {
        let mut parts = arguments.splitn(3, ' ');
        let index: usize = parts
            .next()
            .ok_or("usage: compile-suppress <number> <rule|scene|finding> <reason>")?
            .parse()?;
        let scope = parts.next().ok_or("missing suppression scope")?;
        let reason = parts.next().ok_or("a suppression reason is required")?;
        let findings = state.app.compile_diagnostics()?;
        let finding = findings
            .get(
                index
                    .checked_sub(1)
                    .ok_or("diagnostic numbers start at 1")?,
            )
            .ok_or("diagnostic number is out of range")?;
        let id = state
            .app
            .add_diagnostic_suppression(finding, scope, reason, None)?;
        state.message = format!("Suppressed {} by {scope} · {id}", finding.code);
    } else if let Some(id) = cmd.strip_prefix("compile-unsuppress ") {
        let id = id.trim();
        if id.is_empty() || id.chars().any(char::is_whitespace) {
            return Err("usage: compile-unsuppress <suppression-id>".into());
        }
        state.app.revoke_diagnostic_suppression(id)?;
        state.message = format!("Revoked diagnostic suppression {id}");
    } else if cmd == "compile-results" || cmd.starts_with("compile-results ") {
        let filter = cmd
            .strip_prefix("compile-results")
            .unwrap_or_default()
            .trim();
        state.open_temporary_activity_buffer(
            "compile-results",
            format!("compile-results:project:{filter}"),
            None,
            if filter.is_empty() {
                "Compile Results".into()
            } else {
                format!("Compile Results · {filter}")
            },
            compile_results_reference_text(&state.app, filter)?,
        );
        state.focus_other_pane();
    } else if let Some(arguments) = cmd.strip_prefix("compile-config ") {
        let mut parts = arguments.split_whitespace();
        let action = parts
            .next()
            .ok_or("usage: compile-config <list|results|create|run|all|rebuild|clean> ...")?;
        match action {
            "list" => {
                let names = state.app.list_compile_configurations()?;
                state.message = if names.is_empty() {
                    "No Compile Configurations are defined".into()
                } else {
                    names.join(" · ")
                };
            }
            "results" => {
                let results = state.app.list_compile_results()?;
                state.message = if results.is_empty() {
                    "No Compile result history".into()
                } else {
                    results
                        .iter()
                        .take(10)
                        .map(|record| {
                            let detail = record
                                .error
                                .clone()
                                .unwrap_or_else(|| record.outputs.join(", "));
                            format!(
                                "{} {} · {} ms · {}",
                                record.configuration,
                                if record.succeeded {
                                    "success"
                                } else {
                                    "failed"
                                },
                                record.elapsed_millis,
                                detail
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                };
            }
            "create" => {
                let preset = parts.next().ok_or("missing preset name")?;
                let name = parts.next().unwrap_or(preset);
                let path = state
                    .app
                    .create_builtin_compile_configuration(name, preset)?;
                state.message = format!("Created Compile Configuration {name}: {}", path.display());
            }
            "run" | "rebuild" => {
                let name = parts.next().ok_or("missing configuration name")?;
                let mut overwrite = action == "rebuild";
                let mut overrides = story_document::DiagnosticOverrides::default();
                for flag in parts {
                    if flag == "--overwrite" {
                        overwrite = true;
                    } else if !overrides.parse_flag(flag)? {
                        return Err(format!("unknown Compile option: {flag}").into());
                    }
                }
                match state
                    .app
                    .compile_configuration_with_diagnostic_overrides(name, overwrite, &overrides)
                {
                    Ok(result) => {
                        state.message = format!(
                            "Compile {} {} in {} ms · {}",
                            result.configuration,
                            result.status,
                            result.elapsed_millis,
                            result.outputs.join(", ")
                        );
                        if !result.warnings.is_empty() {
                            state
                                .message
                                .push_str(&format!(" · {} warning(s)", result.warnings.len()));
                        }
                        if !result.diagnostics.is_empty() {
                            state.open_compile_results_reference()?;
                        }
                    }
                    Err(error) => {
                        state.message = format!("Compile {name} failed: {error}");
                        state.open_compile_results_reference()?;
                    }
                }
            }
            "all" => {
                let mut overwrite = false;
                let mut overrides = story_document::DiagnosticOverrides::default();
                for flag in parts {
                    if flag == "--overwrite" {
                        overwrite = true;
                    } else if !overrides.parse_flag(flag)? {
                        return Err(format!("unknown Compile option: {flag}").into());
                    }
                }
                let names = state.app.list_compile_configurations()?;
                let mut done = Vec::new();
                let mut failed = Vec::new();
                let mut has_findings = false;
                for name in names {
                    match state.app.compile_configuration_with_diagnostic_overrides(
                        &name, overwrite, &overrides,
                    ) {
                        Ok(result) => {
                            has_findings |= !result.diagnostics.is_empty();
                            if result.status == "success" {
                                done.push(name);
                            } else {
                                failed.push(format!("{name}: diagnostic policy promoted findings"));
                            }
                        }
                        Err(error) => failed.push(format!("{name}: {error}")),
                    }
                }
                state.message = if failed.is_empty() {
                    format!("Compile All complete · {} configuration(s)", done.len())
                } else {
                    format!("Compile All incomplete · {}", failed.join("; "))
                };
                if has_findings || !failed.is_empty() {
                    state.open_compile_results_reference()?;
                }
            }
            "clean" => {
                let name = parts.next().ok_or("missing configuration name or all")?;
                if parts.next() != Some("--yes") {
                    return Err("Clean requires explicit --yes confirmation".into());
                }
                let names = if name == "all" {
                    state.app.list_compile_configurations()?
                } else {
                    vec![name.to_owned()]
                };
                let mut count = 0usize;
                for name in names {
                    count += state.app.clean_compile_configuration(&name)?.len();
                }
                state.message = format!("Clean removed {count} managed Compile artefact(s)");
            }
            _ => {
                return Err(
                    "action must be list, results, create, run, all, rebuild, or clean".into(),
                );
            }
        }
    } else if let Some(arguments) = cmd.strip_prefix("compile-format ") {
        let mut parts = arguments.split_whitespace();
        let format_name = parts.next().ok_or("usage: compile-format <text|markdown|latex|html|epub|docx|pdf|typst|odt|rtf|azw3|mobi> [output-path] [--overwrite] [--expand-transclusions]")?;
        let format = story_document::CompileFormat::parse(format_name)
                .ok_or("format must be text, markdown, latex, html, epub, docx, pdf, typst, odt, rtf, azw3, or mobi")?;
        let rest = parts.collect::<Vec<_>>();
        let expand = rest.contains(&"--expand-transclusions");
        let design = rest
                .iter()
                .find_map(|argument| argument.strip_prefix("--design="))
                .map(|name| {
                    story_document::BookDesign::parse(name)
                        .ok_or("design must be trade-paperback, hardback, manuscript, nonfiction, or technical-academic")
                })
                .transpose()?
                .unwrap_or_default();
        let output = rest.iter().find(|item| !item.starts_with("--"));
        let artifact = if let Some(profile_path) = rest
            .iter()
            .find_map(|argument| argument.strip_prefix("--design-file="))
        {
            let root = state.app.project_root().canonicalize()?;
            let path = root.join(profile_path).canonicalize()?;
            if !path.starts_with(&root) || !path.is_file() {
                return Err("design profile must be a project-local regular file".into());
            }
            let profile = story_document::BookDesignProfile::from_toml(&fs::read_to_string(path)?)?;
            state
                .app
                .compile_artifact_recording_failure(format, expand, profile)?
        } else {
            state
                .app
                .compile_artifact_recording_failure(format, expand, design.profile())?
        };
        let destination = output
            .map(Path::new)
            .map(Path::to_path_buf)
            .unwrap_or_else(|| {
                state
                    .app
                    .project_root()
                    .join("exports")
                    .join(format!("compiled.{}", format.extension()))
            });
        let destination = if destination.is_absolute() {
            destination
        } else {
            std::env::current_dir()?.join(destination)
        };
        let overwrite = rest.contains(&"--overwrite");
        match state
            .app
            .publish_compile_artifact(&destination, &artifact, overwrite)
        {
            Ok(output_files) => {
                state.message = format!(
                    "Compiled to {} · {} artefact(s)",
                    destination.display(),
                    output_files.len()
                );
                if format == story_document::CompileFormat::Epub {
                    state.record_tutorial_action("compile");
                }
                if state
                    .app
                    .list_compile_results()?
                    .first()
                    .is_some_and(|record| !record.diagnostics.is_empty())
                {
                    state.open_compile_results_reference()?;
                }
            }
            Err(error) => {
                state.message = format!("Compile failed: {error}");
                state.open_compile_results_reference()?;
            }
        }
    } else {
        return Ok(false);
    }
    Ok(true)
}
