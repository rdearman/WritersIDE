use super::*;

pub(super) fn validate_window_layout_name(
    value: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let name = value.trim();
    if name.is_empty()
        || name.chars().count() > 64
        || name.chars().any(char::is_control)
        || name.contains('/')
        || name.contains('\\')
    {
        return Err(
            "layout names must be 1–64 characters and cannot contain path separators".into(),
        );
    }
    Ok(name.to_owned())
}

pub(super) fn validate_outliner_view_name(
    value: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let name = value.trim();
    if name.is_empty()
        || name.chars().count() > 64
        || name.chars().any(char::is_control)
        || name.contains('/')
        || name.contains('\\')
    {
        return Err("view names must be 1–64 characters and cannot contain path separators".into());
    }
    Ok(name.to_owned())
}

pub(super) fn read_named_outliner_views(
    path: &Path,
) -> Result<NamedOutlinerViewsFile, Box<dyn std::error::Error>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(NamedOutlinerViewsFile::default());
        }
        Err(error) => return Err(error.into()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("saved Outliner views must be a regular project file".into());
    }
    if metadata.len() > 1_048_576 {
        return Err("saved Outliner view file exceeds the 1 MiB safety limit".into());
    }
    let saved: NamedOutlinerViewsFile = serde_json::from_slice(&fs::read(path)?)?;
    if saved.version != 1 {
        return Err(format!("unsupported saved Outliner view version {}", saved.version).into());
    }
    let mut names = BTreeSet::new();
    for view in &saved.views {
        if !names.insert(validate_outliner_view_name(&view.name)?.to_lowercase()) {
            return Err("saved Outliner views contain duplicate names".into());
        }
        let mut columns = BTreeSet::new();
        if view.columns.is_empty()
            || view.columns.iter().any(|column| !columns.insert(*column))
            || !columns.contains(&OutlinerColumn::Inclusion)
        {
            return Err("saved Outliner view has invalid or duplicate columns".into());
        }
        let mut widths = BTreeSet::new();
        if view
            .widths
            .iter()
            .any(|(column, width)| !widths.insert(*column) || !(12..=120).contains(width))
        {
            return Err("saved Outliner view has invalid or duplicate column widths".into());
        }
    }
    Ok(saved)
}

pub(super) fn read_named_window_layouts(
    path: &Path,
) -> Result<NamedWindowLayoutsFile, Box<dyn std::error::Error>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(NamedWindowLayoutsFile::default());
        }
        Err(error) => return Err(error.into()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("saved window layouts must be a regular project file".into());
    }
    if metadata.len() > 1_048_576 {
        return Err("saved window layout file exceeds the 1 MiB safety limit".into());
    }
    let mut layouts: NamedWindowLayoutsFile = serde_json::from_slice(&fs::read(path)?)?;
    if layouts.version != 1 {
        return Err(format!(
            "unsupported named window layout version {}",
            layouts.version
        )
        .into());
    }
    let mut names = BTreeSet::new();
    for saved in &layouts.layouts {
        let normalized = validate_window_layout_name(&saved.name)?.to_lowercase();
        if !names.insert(normalized) {
            return Err("saved window layouts contain duplicate names".into());
        }
        let mut stored_ids = saved
            .panes
            .iter()
            .map(|pane| pane.pane_id)
            .collect::<Vec<_>>();
        let mut layout_ids = saved.layout.panes();
        stored_ids.sort_unstable();
        layout_ids.sort_unstable();
        if stored_ids != layout_ids
            || saved
                .panes
                .iter()
                .any(|pane| pane.source_key.trim().is_empty())
        {
            return Err(format!(
                "saved window layout “{}” has inconsistent pane identities",
                saved.name
            )
            .into());
        }
    }
    layouts
        .layouts
        .sort_by_key(|layout| layout.name.to_lowercase());
    Ok(layouts)
}
