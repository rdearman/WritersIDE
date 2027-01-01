//! Display projections for Scrivener binder import review.

use super::{ScrivenerImportTarget, ScrivenerImportWizard};

pub(super) fn scrivener_import_detail(
    wizard: &ScrivenerImportWizard,
    selected: usize,
    message: &str,
) -> String {
    let preview = wizard.plan.preview(&wizard.inventory).ok();
    let destination = if wizard.target == ScrivenerImportTarget::Standalone {
        "WIDE-managed temporary working storage; Save chooses a permanent location".to_owned()
    } else if wizard.destination_selected {
        wizard
            .series_root
            .join(&wizard.folder_name)
            .display()
            .to_string()
    } else {
        "Choose a writable destination before importing".to_owned()
    };
    let status = if message.starts_with("Import could not be completed")
        || message.starts_with("Destination")
        || message.starts_with("Choose a writable")
    {
        format!("\n\nStatus: {message}")
    } else {
        String::new()
    };
    let selected_item = wizard.inventory.items.get(selected);
    let mut text = format!(
        "Scrivener project: {}\nDestination: {}\n\n{} binder items · {} manuscript entries · {} research items · {} excluded{}",
        wizard.inventory.title,
        destination,
        wizard.inventory.items.len(),
        preview.as_ref().map_or(0, |value| value.manuscript_items),
        preview.as_ref().map_or(0, |value| value.research_items),
        preview.as_ref().map_or(0, |value| value.skipped_items),
        status,
    );
    if let Some(item) = selected_item {
        let path = scrivener_binder_path(&wizard.inventory.items, item);
        let mapping = wizard
            .plan
            .decisions
            .iter()
            .find(|decision| decision.source_document_id == item.source_document_id)
            .map(|decision| scrivener_destination_label(decision.destination_kind))
            .unwrap_or_else(|| "Needs review".to_owned());
        text.push_str(&format!(
            "\n\nSelected: {path}\nImported as: {mapping}\nText available: {} characters",
            item.content_markdown
                .as_ref()
                .map_or(0, |value| value.chars().count())
        ));
        let warnings = item
            .unsupported
            .iter()
            .filter(|warning| {
                !warning.contains("Scrivener RTF font, colour, layout and embedded-object fidelity")
            })
            .take(3)
            .collect::<Vec<_>>();
        let warnings_truncated = warnings.len() == 3 && item.unsupported.len() > 3;
        if !warnings.is_empty() {
            text.push_str("\n\nReview notes:");
            for warning in warnings {
                text.push_str(&format!("\n• {warning}"));
            }
            if warnings_truncated {
                text.push_str(&format!(
                    "\n• and {} more; see Import Diagnostics",
                    item.unsupported.len() - 3
                ));
            }
        }
    }
    text.push_str("\n\nThe automatic mapping preserves the binder hierarchy. Import warnings are available after import; use Advanced Mapping only when you want to change the suggested roles.");
    text
}

pub(super) fn scrivener_destination_label(kind: story_import::ScrivenerDestinationKind) -> String {
    use story_import::ScrivenerDestinationKind as Kind;
    match kind {
        Kind::Unmapped => "Needs review".into(),
        Kind::Section => "Section heading".into(),
        Kind::Chapter => "Chapter".into(),
        Kind::Scene => "Scene".into(),
        Kind::FrontMatter => "Front matter".into(),
        Kind::BackMatter => "Back matter".into(),
        Kind::Research => "Private research".into(),
        Kind::Skip => "Excluded from this import".into(),
    }
}

pub(super) fn scrivener_binder_path(
    items: &[story_import::ScrivenerBinderItem],
    item: &story_import::ScrivenerBinderItem,
) -> String {
    let mut parts = vec![if item.title.trim().is_empty() {
        "(untitled)".to_owned()
    } else {
        item.title.clone()
    }];
    let mut parent_id = item.parent_source_id.as_deref();
    while let Some(id) = parent_id {
        let Some(parent) = items
            .iter()
            .find(|candidate| candidate.source_document_id == id)
        else {
            break;
        };
        parts.push(parent.title.clone());
        parent_id = parent.parent_source_id.as_deref();
    }
    parts.reverse();
    parts.join(" / ")
}
