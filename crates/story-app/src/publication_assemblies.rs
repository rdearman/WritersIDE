//! Publication assembly drafts, ordered content and compile projections.

use super::{AppError, Result, WriterApp};
use story_core::{
    AssemblyDraft, AssemblyDraftId, AssemblyId, AssemblyItemId, ContentUnitId, ContentUnitKind,
    SceneId,
};
use story_storage::StorageError;

impl WriterApp {
    /// Return the manuscript scene identities used by a managed publication
    /// profile. This follows the same two inclusion sources as compilation:
    /// explicit assembly membership when configured, otherwise the canonical
    /// per-scene publication inclusion flags.
    pub fn analytics_scene_ids_for_publication_profile(
        &self,
        profile_name: &str,
    ) -> Result<std::collections::BTreeSet<String>> {
        let recipe = self.get_compile_configuration(profile_name)?;
        if let Some(assembly_id) = recipe.assembly_id.as_deref() {
            let assembly = AssemblyId(uuid::Uuid::parse_str(assembly_id).map_err(|error| {
                AppError::Domain(format!(
                    "publication profile has an invalid assembly UUID: {error}"
                ))
            })?);
            let assemblies = self.store.list_assemblies()?;
            if !assemblies.iter().any(|item| item.id == assembly) {
                return Err(AppError::Domain(format!(
                    "publication profile '{}' refers to a missing manuscript assembly",
                    recipe.name
                )));
            }
            Ok(self
                .store
                .list_assembly_items(assembly)?
                .into_iter()
                .filter(|item| item.included)
                .filter_map(|item| item.scene_id)
                .map(|scene| scene.to_string())
                .collect())
        } else {
            let mut selected = std::collections::BTreeSet::new();
            for row in self.store.list_scenes(false)? {
                if self.store.scene_is_included(row.scene.id)? {
                    selected.insert(row.scene.id.to_string());
                }
            }
            Ok(selected)
        }
    }

    pub fn create_assembly(&mut self, title: &str) -> Result<AssemblyId> {
        Ok(self.store.create_assembly(title)?)
    }

    pub fn create_assembly_draft(&mut self, assembly: AssemblyId) -> Result<AssemblyDraft> {
        Ok(self.store.create_assembly_draft(assembly)?)
    }

    pub fn load_assembly_draft(&self, id: AssemblyDraftId) -> Result<AssemblyDraft> {
        Ok(self.store.load_assembly_draft(id)?)
    }

    pub fn save_assembly_draft(&mut self, id: AssemblyDraftId) -> Result<()> {
        self.store.save_assembly_draft(id)?;
        Ok(())
    }

    pub fn list_assembly_drafts(&self) -> Result<Vec<AssemblyDraft>> {
        Ok(self.store.list_assembly_drafts()?)
    }

    pub fn update_assembly_draft_item(
        &mut self,
        draft: AssemblyDraftId,
        scene: SceneId,
        text: &str,
    ) -> Result<()> {
        Ok(self.store.update_assembly_draft_item(draft, scene, text)?)
    }

    pub fn replace_assembly_draft_items(
        &mut self,
        draft: AssemblyDraftId,
        items: &[(SceneId, String)],
    ) -> Result<()> {
        Ok(self.store.replace_assembly_draft_items(draft, items)?)
    }

    pub fn validate_assembly_draft_items(
        &self,
        draft: AssemblyDraftId,
        items: &[(SceneId, String)],
    ) -> Result<()> {
        Ok(self.store.validate_assembly_draft_items(draft, items)?)
    }

    pub fn commit_assembly_draft(&mut self, draft: AssemblyDraftId) -> Result<()> {
        Ok(self.store.commit_assembly_draft(draft)?)
    }

    pub fn list_assemblies(&self) -> Result<Vec<story_storage::AssemblySummary>> {
        Ok(self.store.list_assemblies()?)
    }
    pub fn list_assembly_items(
        &self,
        assembly: AssemblyId,
    ) -> Result<Vec<story_storage::AssemblyItemRecord>> {
        Ok(self.store.list_assembly_items(assembly)?)
    }
    pub fn add_assembly_scene(
        &mut self,
        assembly: AssemblyId,
        scene: SceneId,
        position: u32,
    ) -> Result<AssemblyItemId> {
        Ok(self.store.add_assembly_scene(assembly, scene, position)?)
    }
    pub fn add_assembly_content_unit(
        &mut self,
        assembly: AssemblyId,
        content: ContentUnitId,
        position: u32,
    ) -> Result<AssemblyItemId> {
        Ok(self
            .store
            .add_assembly_content_unit(assembly, content, position)?)
    }
    pub fn move_assembly_item(
        &mut self,
        assembly: AssemblyId,
        item: AssemblyItemId,
        position: u32,
    ) -> Result<()> {
        Ok(self.store.move_assembly_item(assembly, item, position)?)
    }
    pub fn set_assembly_item_included(
        &mut self,
        item: AssemblyItemId,
        included: bool,
    ) -> Result<()> {
        Ok(self.store.set_assembly_item_included(item, included)?)
    }
    pub fn compile_assembly_ir(&self, assembly: AssemblyId) -> Result<story_document::CompileIr> {
        let assembly_record = self
            .store
            .list_assemblies()?
            .into_iter()
            .find(|item| item.id == assembly)
            .ok_or_else(|| StorageError::NotFound(assembly.to_string()))?;
        let project = self.get_project()?;
        let mut ir = story_document::CompileIr::new(&assembly_record.title);
        ir.author = (!project.author.trim().is_empty()).then_some(project.author.clone());
        ir.language_code = Some(project.language_code.clone());
        let nodes = self
            .store
            .list_structural_nodes()?
            .into_iter()
            .map(|node| {
                (
                    node.id.to_string(),
                    (
                        node.parent_id.map(|id| id.to_string()),
                        match node.kind.as_str() {
                            "section" => story_document::StructuralKind::Section,
                            "chapter" => story_document::StructuralKind::Chapter,
                            _ => story_document::StructuralKind::Group,
                        },
                        node.title,
                    ),
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        let mut inserted_groups = std::collections::BTreeSet::new();
        fn add_ancestors(
            ir: &mut story_document::CompileIr,
            nodes: &std::collections::BTreeMap<
                String,
                (Option<String>, story_document::StructuralKind, String),
            >,
            inserted_groups: &mut std::collections::BTreeSet<String>,
            parent: Option<String>,
        ) -> Option<String> {
            let mut path = Vec::new();
            let mut cursor = parent;
            while let Some(id) = cursor {
                let node = nodes.get(&id)?;
                path.push((id.clone(), node.0.clone(), node.1, node.2.clone()));
                cursor = node.0.clone();
            }
            path.reverse();
            for (id, parent_id, kind, title) in &path {
                if inserted_groups.insert(id.clone()) {
                    ir.push_group(story_document::CompileGroup {
                        id: id.clone(),
                        parent_id: parent_id.clone(),
                        kind: *kind,
                        title: title.clone(),
                    });
                }
            }
            path.last().map(|(id, _, _, _)| id.clone())
        }
        for item in self.store.list_assembly_items(assembly)? {
            if !item.included {
                continue;
            }
            let (kind, title, language_code, source_id, text, group_parent) = if let Some(scene) =
                item.scene_id
            {
                let row = self.store.get_scene(scene)?;
                let (text, _) = self.store.load_text(scene)?;
                let language_code = Some(row.scene.effective_language_code(&project).to_owned());
                (
                    story_document::ContentUnitKind::Scene,
                    row.scene.title,
                    language_code,
                    scene.to_string(),
                    text,
                    row.chapter_id.map(|id| id.to_string()),
                )
            } else if let Some(content) = item.content_unit_id {
                let row = self.store.get_content_unit(content)?;
                let (text, _) = self.store.load_content_unit_text(content)?;
                let kind = match row.kind {
                    ContentUnitKind::FrontMatter => story_document::ContentUnitKind::FrontMatter,
                    ContentUnitKind::SectionBody => story_document::ContentUnitKind::SectionBody,
                    ContentUnitKind::ChapterBody => story_document::ContentUnitKind::ChapterBody,
                    ContentUnitKind::BackMatter => story_document::ContentUnitKind::BackMatter,
                };
                let language_code = Some(row.effective_language_code(&project).to_owned());
                (
                    kind,
                    row.title,
                    language_code,
                    content.to_string(),
                    text,
                    row.parent_id.map(|id| id.to_string()),
                )
            } else {
                return Err(AppError::Domain(
                    "assembly item has no source entity".into(),
                ));
            };
            let group_parent = add_ancestors(&mut ir, &nodes, &mut inserted_groups, group_parent);
            ir.push(story_document::CompileUnit {
                id: item.id.to_string(),
                parent_id: group_parent,
                kind,
                title,
                language_code,
                segments: vec![story_document::CompileSegment::new(source_id, text)],
            });
        }
        if !ir.validate() {
            return Err(AppError::Domain(
                "assembly produced invalid Compile IR".into(),
            ));
        }
        Ok(ir)
    }

    pub fn compile_assembly_markdown(&self, assembly: AssemblyId) -> Result<String> {
        let ir = self.compile_assembly_ir(assembly)?;
        let title = ir.title.clone();
        let language = ir.language_code.clone();
        let (content, _) = ir.render_markdown();
        if let Some(language) = language {
            let metadata = format!("---\nlang: {language}\n---\n\n");
            let body = content.strip_prefix(&metadata).unwrap_or(&content);
            Ok(format!("{metadata}# {title}\n\n{body}"))
        } else {
            Ok(format!("# {title}\n\n{content}"))
        }
    }
}
