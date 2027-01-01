//! Language-aware readability report projections.
//!
//! The existing `story_analysis` linguistic algorithms remain the source of
//! measures; this module adds WIDE document, selection and chapter context.

use super::*;

pub(super) fn analytics_document_readability_rows(
    label: &str,
    language: &str,
    text: &str,
) -> Vec<String> {
    let language = if language.trim().is_empty() {
        "und"
    } else {
        language.trim()
    };
    let mut rows = vec![format!("Document readability · {label} · {language}")];
    rows.extend(
        analytics_readability_rows(language, text)
            .into_iter()
            .skip(1)
            .map(|detail| format!("Document detail · {label} · {detail}")),
    );
    rows.push(format!("Document source · {label}"));
    rows
}

pub(super) fn analytics_selection_readability_rows(
    snapshot: &AnalyticsSelectionSnapshot,
) -> Vec<String> {
    let mut rows = vec![format!(
        "Selection readability · {} · {}",
        snapshot.source_label, snapshot.language
    )];
    rows.extend(
        analytics_readability_rows(&snapshot.language, &snapshot.text)
            .into_iter()
            .skip(1)
            .map(|detail| format!("Selection detail · {} · {detail}", snapshot.source_label)),
    );
    rows.push(format!(
        "Selection scope · captured manuscript text from {} when Linguistic Analysis was opened",
        snapshot.source_label
    ));
    rows.push(if snapshot.source_span.is_some() {
        "Selection source · Return to captured manuscript passage".into()
    } else {
        "Selection source · direct return unavailable for this multi-document or rendered span"
            .into()
    });
    rows
}

pub(super) fn analytics_chapter_readability_rows(
    nodes: &[story_storage::StructuralNodeSummary],
    documents: &[AnalyticsReadabilityDocument],
) -> Vec<String> {
    let nodes_by_id = nodes
        .iter()
        .map(|node| (node.id, node))
        .collect::<BTreeMap<_, _>>();
    let mut chapter_documents =
        BTreeMap::<(story_core::NodeId, String), Vec<&AnalyticsReadabilityDocument>>::new();
    for document in documents {
        let mut ancestor = document.parent;
        let mut visited = std::collections::BTreeSet::new();
        while let Some(id) = ancestor {
            if !visited.insert(id) {
                break;
            }
            let Some(node) = nodes_by_id.get(&id) else {
                break;
            };
            if node.kind == "chapter" {
                chapter_documents
                    .entry((id, document.language.clone()))
                    .or_default()
                    .push(document);
            }
            ancestor = node.parent_id;
        }
    }

    let mut rows = Vec::new();
    for ((chapter_id, language), documents) in chapter_documents {
        let Some(chapter) = nodes_by_id.get(&chapter_id) else {
            continue;
        };
        let label = format!("{} · {}", chapter.title, language);
        rows.push(format!(
            "Chapter readability · {label} · {} documents",
            documents.len()
        ));
        let text = documents
            .iter()
            .map(|document| document.text.as_str())
            .collect::<Vec<_>>()
            .join("\n\n");
        rows.extend(
            analytics_readability_rows(&language, &text)
                .into_iter()
                .skip(1)
                .map(|detail| format!("Chapter detail · {label} · {detail}")),
        );
        rows.extend(
            documents
                .into_iter()
                .map(|document| format!("Chapter source · {} · {}", document.kind, document.title)),
        );
    }
    rows
}
