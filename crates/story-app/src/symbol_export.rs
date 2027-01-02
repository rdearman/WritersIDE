//! Stable project symbol inventory and Emacs TAGS export use cases.

use super::{
    AppError, EmacsTagsExport, ProjectSymbolDefinition, Result, WriterApp,
    write_project_file_atomically,
};
use std::{fs, path::PathBuf};

impl WriterApp {
    pub fn list_project_symbols(&self) -> Result<Vec<ProjectSymbolDefinition>> {
        let mut symbols = Vec::new();
        for scene in self.list_scenes(false)? {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "scene".into(),
                entity_id: scene.scene.id.to_string(),
                name: scene.scene.title,
                aliases: Vec::new(),
                source_path: Some(self.store.scene_content_relative_path(scene.scene.id)?),
            });
        }
        for node in self
            .list_structural_nodes()?
            .into_iter()
            .filter(|node| node.kind == "chapter")
        {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "chapter".into(),
                entity_id: node.id.to_string(),
                name: node.title,
                aliases: Vec::new(),
                source_path: None,
            });
        }
        for character in self.list_characters()? {
            let record = self.get_character(character.id)?;
            let aliases = std::iter::once(record.full_name)
                .chain(std::iter::once(record.preferred_name))
                .chain(record.aliases)
                .filter(|alias| !alias.is_empty())
                .collect::<Vec<_>>();
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "character".into(),
                entity_id: character.id.to_string(),
                name: character.name,
                aliases,
                source_path: None,
            });
        }
        for location in self.list_locations()? {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "location".into(),
                entity_id: location.id.to_string(),
                name: location.name,
                aliases: Vec::new(),
                source_path: None,
            });
        }
        for object in self.list_story_objects()? {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "object".into(),
                entity_id: object.id.to_string(),
                name: object.name,
                aliases: Vec::new(),
                source_path: None,
            });
        }
        for plotline in self.list_plotlines()? {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "plotline".into(),
                entity_id: plotline.id.to_string(),
                name: plotline.name,
                aliases: Vec::new(),
                source_path: None,
            });
        }
        for event in self.list_events()? {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "event".into(),
                entity_id: event.id.to_string(),
                name: event.title,
                aliases: Vec::new(),
                source_path: None,
            });
        }
        for research in self.list_research_items()? {
            symbols.push(ProjectSymbolDefinition {
                entity_kind: "research".into(),
                entity_id: research.id.to_string(),
                name: research.title,
                aliases: Vec::new(),
                source_path: None,
            });
        }
        symbols.sort_by(|left, right| {
            left.name
                .to_lowercase()
                .cmp(&right.name.to_lowercase())
                .then_with(|| left.entity_kind.cmp(&right.entity_kind))
                .then_with(|| left.entity_id.cmp(&right.entity_id))
        });
        Ok(symbols)
    }

    pub fn build_emacs_tags_export(&self) -> Result<EmacsTagsExport> {
        let symbols = self.list_project_symbols()?;
        let mut markdown = String::from(
            "# Generated Writer's IDE symbol index\n\nGenerated from stable project entity IDs. Re-export after project changes.\n",
        );
        let mut entries = Vec::new();
        for symbol in symbols {
            let clean = |value: &str| {
                value
                    .chars()
                    .map(|character| {
                        if character.is_control() {
                            ' '
                        } else {
                            character
                        }
                    })
                    .collect::<String>()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let name = clean(&symbol.name);
            if name.is_empty() {
                continue;
            }
            let heading = format!(
                "## {}: {} [{}]",
                clean(&symbol.entity_kind),
                name,
                clean(&symbol.entity_id)
            );
            let offset = markdown.len();
            let line = markdown.bytes().filter(|byte| *byte == b'\n').count() + 1;
            markdown.push_str(&heading);
            markdown.push('\n');
            markdown.push_str("Entity ID: `");
            markdown.push_str(&clean(&symbol.entity_id));
            markdown.push_str("`\n");
            let aliases = symbol
                .aliases
                .iter()
                .map(|alias| clean(alias))
                .filter(|alias| !alias.is_empty())
                .collect::<Vec<_>>();
            if !aliases.is_empty() {
                markdown.push_str("Aliases: ");
                markdown.push_str(
                    &aliases
                        .iter()
                        .map(|alias| format!("`{alias}`"))
                        .collect::<Vec<_>>()
                        .join(", "),
                );
                markdown.push('\n');
            }
            if let Some(path) = symbol.source_path {
                markdown.push_str("Project source: `");
                markdown.push_str(&clean(&path.to_string_lossy()));
                markdown.push_str("`\n");
            } else {
                markdown.push_str("Definition: structured project record\n");
            }
            let mut tag_names = vec![name];
            tag_names.extend(aliases);
            tag_names.sort();
            tag_names.dedup();
            for tag_name in tag_names
                .into_iter()
                .filter(|tag_name| !tag_name.is_empty())
            {
                entries.push((heading.clone(), tag_name, line, offset));
            }
        }
        let mut tags_file = format!("\u{c}\nsymbols.md,{}\n", markdown.len());
        for (text, name, line, offset) in entries {
            tags_file.push_str(&text);
            tags_file.push('\u{7f}');
            tags_file.push_str(&name);
            tags_file.push('\u{1}');
            tags_file.push_str(&format!("{line},{offset}\n"));
        }
        Ok(EmacsTagsExport {
            symbols_markdown: markdown,
            tags_file,
        })
    }

    pub fn export_emacs_tags(&self) -> Result<PathBuf> {
        let root = self
            .project_root()
            .canonicalize()
            .map_err(|error| AppError::Domain(format!("open project for TAGS export: {error}")))?;
        let control = root.join(".writers-ide");
        fs::create_dir_all(&control).map_err(|error| {
            AppError::Domain(format!("create symbol export directory: {error}"))
        })?;
        let metadata = fs::symlink_metadata(&control).map_err(|error| {
            AppError::Domain(format!("inspect symbol export directory: {error}"))
        })?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(AppError::Domain(
                "symbol export directory must be a real project directory".into(),
            ));
        }
        let directory = control.join("tags");
        fs::create_dir_all(&directory)
            .map_err(|error| AppError::Domain(format!("create TAGS directory: {error}")))?;
        let metadata = fs::symlink_metadata(&directory)
            .map_err(|error| AppError::Domain(format!("inspect TAGS directory: {error}")))?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(AppError::Domain(
                "symbol TAGS directory must be a real project directory".into(),
            ));
        }
        let directory = directory
            .canonicalize()
            .map_err(|error| AppError::Domain(format!("resolve TAGS directory: {error}")))?;
        if !directory.starts_with(&root) {
            return Err(AppError::Domain(
                "symbol export path escapes the project".into(),
            ));
        }
        let export = self.build_emacs_tags_export()?;
        write_project_file_atomically(
            &directory.join("symbols.md"),
            export.symbols_markdown.as_bytes(),
        )?;
        write_project_file_atomically(&directory.join("TAGS"), export.tags_file.as_bytes())?;
        Ok(directory.join("TAGS"))
    }
}
