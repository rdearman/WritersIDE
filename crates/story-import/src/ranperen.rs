//! Read-only inventory of Ranperen XLSX and ODS planning workbooks.
//!
//! The importer deliberately inventories workbook structure before assigning
//! WIDE entities. Formula text, cached values, hidden rows/sheets and merged
//! ranges are retained so later mapping does not silently discard source data.

use super::{ImportError, read_source_bytes};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

type ParsedWorkbookParts = (Vec<RanperenSheet>, Vec<String>, Vec<String>);

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct RanperenCell {
    /// Cached/display value from the workbook. Empty cells are represented by
    /// an empty string, preserving their column position in a row.
    pub value: String,
    /// Formula source, when present. It is retained separately from `value`.
    pub formula: Option<String>,
    /// Spreadsheet cell kind such as `number`, `date`, `time`, or `boolean`.
    pub value_kind: Option<String>,
    /// XLSX style index, retained for date/time number-format interpretation.
    pub style_index: Option<u32>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct RanperenSheet {
    pub name: String,
    pub hidden: bool,
    pub rows: Vec<Vec<RanperenCell>>,
    pub hidden_rows: Vec<u32>,
    pub merged_ranges: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RanperenWorkbook {
    pub source_identifier: String,
    pub source_fingerprint: String,
    pub format: String,
    pub sheets: Vec<RanperenSheet>,
    pub warnings: Vec<String>,
    pub unsupported: Vec<String>,
}

impl RanperenWorkbook {
    /// Converts the workbook into the common, loss-aware import inventory.
    ///
    /// Every non-empty source row is retained with its original sheet and row
    /// coordinate. The method intentionally leaves destination mapping open;
    /// an inventory must not masquerade as a completed WIDE project import.
    pub fn to_import_inventory(&self) -> super::ImportInventory {
        let mut items = Vec::new();
        let mut warnings = self.warnings.clone();
        let unsupported = self.unsupported.clone();
        warnings.extend(unsupported.iter().cloned());
        for sheet in &self.sheets {
            if !sheet.merged_ranges.is_empty() {
                warnings.push(format!(
                    "sheet '{}' contains {} merged ranges; source layout is retained but not mapped",
                    sheet.name,
                    sheet.merged_ranges.len()
                ));
            }
            if !sheet.hidden_rows.is_empty() {
                warnings.push(format!(
                    "sheet '{}' contains {} hidden rows; their values are inventoried",
                    sheet.name,
                    sheet.hidden_rows.len()
                ));
            }
            let header_index = sheet
                .rows
                .iter()
                .enumerate()
                .find(|(_, row)| {
                    let values = row
                        .iter()
                        .map(|cell| cell.value.trim().to_ascii_lowercase())
                        .collect::<BTreeSet<_>>();
                    if sheet.name.eq_ignore_ascii_case("arc") {
                        values.contains("scene description") || values.contains("purpose")
                    } else if sheet.name.eq_ignore_ascii_case("general") {
                        values.contains("full name") || values.contains("plot or sub-plots")
                    } else if sheet.name.to_ascii_lowercase().contains("issue") {
                        values.contains("issue")
                    } else {
                        false
                    }
                })
                .map(|(index, _)| index)
                .or_else(|| {
                    sheet
                        .rows
                        .iter()
                        .enumerate()
                        .find(|(_, row)| {
                            row.iter()
                                .filter(|cell| !cell.value.trim().is_empty())
                                .count()
                                >= 2
                        })
                        .map(|(index, _)| index)
                });
            let Some(header_index) = header_index else {
                if sheet.name.to_ascii_lowercase().contains("note") {
                    for (row_index, row) in sheet.rows.iter().enumerate() {
                        let fields = row
                            .iter()
                            .enumerate()
                            .filter_map(|(column, cell)| {
                                if cell.value.is_empty() && cell.formula.is_none() {
                                    return None;
                                }
                                let mut value = cell.value.clone();
                                if let Some(formula) = &cell.formula {
                                    if !value.is_empty() {
                                        value.push_str(" · ");
                                    }
                                    value.push_str("formula: ");
                                    value.push_str(formula);
                                }
                                Some((format!("Column {}", column + 1), value))
                            })
                            .collect::<BTreeMap<_, _>>();
                        if fields.is_empty() {
                            continue;
                        }
                        let text = fields.values().cloned().collect::<Vec<_>>().join("\t");
                        let mut fields = fields;
                        fields.insert("Text".into(), text);
                        items.push(super::InventoryItem {
                            source_document_id: format!("{}:{}", sheet.name, row_index + 1),
                            item_type: "research-note-row".into(),
                            parent_source_id: None,
                            source_sheet: Some(sheet.name.clone()),
                            source_row: Some((row_index + 1) as u32),
                            fields,
                            unsupported: Vec::new(),
                        });
                    }
                    continue;
                }
                warnings.push(format!(
                    "sheet '{}' contains no usable column headings; non-empty rows are retained with positional column labels",
                    sheet.name
                ));
                for (row_index, row) in sheet.rows.iter().enumerate() {
                    if let Some(item) =
                        spreadsheet_row_item(sheet, row_index, row, "unheaded-spreadsheet-row")
                    {
                        items.push(item);
                    }
                }
                continue;
            };
            // Planning workbooks commonly place merged group labels, titles,
            // or explanatory text above the machine-readable table header.
            // Retain those rows as source context instead of silently
            // dropping them merely because they are not table records.
            for (row_index, row) in sheet.rows.iter().enumerate().take(header_index) {
                if let Some(item) =
                    spreadsheet_row_item(sheet, row_index, row, "source-context-row")
                {
                    items.push(item);
                }
            }
            let header = &sheet.rows[header_index];
            let mut names = Vec::with_capacity(header.len());
            let mut counts = BTreeMap::<String, usize>::new();
            for (index, cell) in header.iter().enumerate() {
                let base = if cell.value.trim().is_empty() {
                    format!("column_{}", index + 1)
                } else {
                    cell.value.trim().to_owned()
                };
                let count = counts.entry(base.clone()).or_default();
                *count += 1;
                names.push(if *count == 1 {
                    base
                } else {
                    format!("{base}_{}", *count)
                });
            }
            let mut source_count = 0usize;
            for (row_index, row) in sheet.rows.iter().enumerate().skip(header_index + 1) {
                if row
                    .iter()
                    .all(|cell| cell.value.trim().is_empty() && cell.formula.is_none())
                {
                    continue;
                }
                source_count += 1;
                let mut fields = BTreeMap::new();
                let mut row_unsupported = Vec::new();
                for (column, cell) in row.iter().enumerate() {
                    let name = names
                        .get(column)
                        .cloned()
                        .unwrap_or_else(|| format!("column_{}", column + 1));
                    if !cell.value.is_empty() {
                        fields.insert(name.clone(), cell.value.clone());
                    }
                    if let Some(formula) = &cell.formula {
                        fields.insert(format!("{name}.__formula"), formula.clone());
                    }
                    if let Some(kind) = &cell.value_kind
                        && !matches!(
                            kind.as_str(),
                            "string"
                                | "float"
                                | "percentage"
                                | "currency"
                                | "date"
                                | "time"
                                | "boolean"
                                | "number"
                                | "s"
                                | "str"
                                | "inlineStr"
                                | "b"
                        )
                    {
                        row_unsupported.push(format!(
                            "unrecognized source cell kind '{kind}' in column '{name}'"
                        ));
                    }
                }
                let item_type = if sheet.name.eq_ignore_ascii_case("arc") {
                    "story-planning-row"
                } else if sheet.name.to_ascii_lowercase().contains("issue") {
                    "planning-issue-row"
                } else {
                    "spreadsheet-row"
                };
                items.push(super::InventoryItem {
                    source_document_id: format!("{}:{}", sheet.name, row_index + 1),
                    item_type: item_type.into(),
                    parent_source_id: None,
                    source_sheet: Some(sheet.name.clone()),
                    source_row: Some((row_index + 1).min(u32::MAX as usize) as u32),
                    fields,
                    unsupported: row_unsupported,
                });
            }
            if source_count == 0 {
                warnings.push(format!(
                    "sheet '{}' has headings but no populated records",
                    sheet.name
                ));
            }
        }
        super::ImportInventory {
            source_type: super::SourceType::Spreadsheet,
            source_identifier: self.source_identifier.clone(),
            source_fingerprint: self.source_fingerprint.clone(),
            items,
            warnings,
        }
    }
}

fn spreadsheet_row_item(
    sheet: &RanperenSheet,
    row_index: usize,
    row: &[RanperenCell],
    item_type: &str,
) -> Option<super::InventoryItem> {
    let mut fields = BTreeMap::new();
    let mut text_lines = Vec::new();
    for (column, cell) in row.iter().enumerate() {
        let name = format!("Column {}", column + 1);
        if !cell.value.is_empty() {
            text_lines.push(format!("{name}: {}", cell.value));
            fields.insert(name.clone(), cell.value.clone());
        }
        if let Some(formula) = &cell.formula {
            text_lines.push(format!("{name} formula: {formula}"));
            fields.insert(format!("{name}.__formula"), formula.clone());
        }
    }
    if fields.is_empty() {
        return None;
    }
    fields.insert("Text".into(), text_lines.join("\n"));
    Some(super::InventoryItem {
        source_document_id: format!("{}:{}", sheet.name, row_index + 1),
        item_type: item_type.into(),
        parent_source_id: None,
        source_sheet: Some(sheet.name.clone()),
        source_row: Some((row_index + 1).min(u32::MAX as usize) as u32),
        fields,
        unsupported: Vec::new(),
    })
}

/// Opens and inventories one Ranperen workbook without modifying it.
///
/// Both OOXML `.xlsx` and OpenDocument `.ods` are supported. The result is an
/// inventory, not an assertion that all workbook semantics have been mapped
/// into WIDE entities. Consumers must surface `warnings` and `unsupported`.
pub fn inspect_ranperen_workbook(path: impl AsRef<Path>) -> Result<RanperenWorkbook, ImportError> {
    let path = path.as_ref();
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !matches!(extension.as_str(), "xlsx" | "ods") {
        return Err(ImportError::UnsupportedFormat(extension));
    }
    let bytes = read_source_bytes(path)?;
    super::validate_archive_limits_with(&bytes, super::DEFAULT_ARCHIVE_LIMITS)?;
    let source_fingerprint = format!("{:x}", Sha256::digest(&bytes));
    let (sheets, mut warnings, unsupported) = match extension.as_str() {
        "xlsx" => parse_xlsx(&bytes)?,
        "ods" => parse_ods(&bytes)?,
        _ => unreachable!(),
    };
    if sheets.is_empty() {
        return Err(ImportError::Archive(
            "spreadsheet contains no readable sheets".into(),
        ));
    }
    for sheet in &sheets {
        if sheet.hidden {
            warnings.push(format!("hidden sheet '{}' was inventoried", sheet.name));
        }
    }
    Ok(RanperenWorkbook {
        source_identifier: path.to_string_lossy().into_owned(),
        source_fingerprint,
        format: extension,
        sheets,
        warnings,
        unsupported,
    })
}

fn zip_member(
    archive: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>,
    name: &str,
) -> Result<String, ImportError> {
    super::read_zip_member_limited(archive, name)
}

fn xml_attribute(
    event: &quick_xml::events::BytesStart<'_>,
    name: &[u8],
    decoder: quick_xml::encoding::Decoder,
) -> Result<Option<String>, ImportError> {
    for attribute in event.attributes().with_checks(false) {
        let attribute = attribute.map_err(|error| ImportError::Archive(error.to_string()))?;
        if attribute.key.local_name().as_ref() == name {
            let value = attribute
                .decoded_and_normalized_value(quick_xml::XmlVersion::Implicit1_0, decoder)
                .map_err(|error| ImportError::Archive(error.to_string()))?;
            return Ok(Some(value.into_owned()));
        }
    }
    Ok(None)
}

fn parse_ods(bytes: &[u8]) -> Result<ParsedWorkbookParts, ImportError> {
    use quick_xml::events::Event;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|error| ImportError::Archive(error.to_string()))?;
    let xml = zip_member(&mut archive, "content.xml")?;
    let mut reader = quick_xml::Reader::from_str(&xml);
    let mut sheets = Vec::<RanperenSheet>::new();
    let mut sheet = None::<RanperenSheet>;
    let mut row = None::<Vec<RanperenCell>>;
    let mut cell = None::<RanperenCell>;
    let mut row_repeat = 1usize;
    let mut cell_repeat = 1usize;
    let mut in_paragraph = false;
    let mut cell_has_cached_value = false;
    let mut cell_paragraphs = 0usize;
    let warnings = Vec::new();
    let mut unsupported = Vec::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => match event.local_name().as_ref() {
                b"table" => {
                    if let Some(name) = xml_attribute(&event, b"name", reader.decoder())? {
                        sheet = Some(RanperenSheet {
                            name,
                            hidden: xml_attribute(&event, b"display", reader.decoder())?
                                .is_some_and(|value| value == "false"),
                            ..RanperenSheet::default()
                        });
                    }
                }
                b"table-row" if sheet.is_some() => {
                    row_repeat = xml_attribute(&event, b"number-rows-repeated", reader.decoder())?
                        .and_then(|value| value.parse::<usize>().ok())
                        .unwrap_or(1)
                        .min(100_000);
                    row = Some(Vec::new());
                }
                b"table-cell" | b"covered-table-cell" if row.is_some() => {
                    cell_repeat =
                        xml_attribute(&event, b"number-columns-repeated", reader.decoder())?
                            .and_then(|value| value.parse::<usize>().ok())
                            .unwrap_or(1)
                            .min(10_000);
                    cell = Some(RanperenCell {
                        value_kind: xml_attribute(&event, b"value-type", reader.decoder())?,
                        formula: xml_attribute(&event, b"formula", reader.decoder())?,
                        value: xml_attribute(&event, b"string-value", reader.decoder())?
                            .or(xml_attribute(&event, b"date-value", reader.decoder())?)
                            .or(xml_attribute(&event, b"time-value", reader.decoder())?)
                            .or(xml_attribute(&event, b"boolean-value", reader.decoder())?)
                            .or(xml_attribute(&event, b"value", reader.decoder())?)
                            .unwrap_or_default(),
                        ..RanperenCell::default()
                    });
                    cell_has_cached_value = !cell.as_ref().unwrap().value.is_empty();
                    cell_paragraphs = 0;
                }
                b"p" if cell.is_some() => in_paragraph = true,
                _ => {}
            },
            Ok(Event::Empty(event)) => match event.local_name().as_ref() {
                b"table" => {
                    if let Some(name) = xml_attribute(&event, b"name", reader.decoder())? {
                        sheets.push(RanperenSheet {
                            name,
                            hidden: xml_attribute(&event, b"display", reader.decoder())?
                                .is_some_and(|value| value == "false"),
                            ..RanperenSheet::default()
                        });
                    }
                }
                b"table-row" if sheet.is_some() => {
                    // Empty repeated rows are formatting/extent padding in
                    // ODS files. They carry no inventory records and should
                    // not create warnings or large in-memory row vectors.
                }
                b"table-cell" | b"covered-table-cell" if row.is_some() => {
                    let repeat =
                        xml_attribute(&event, b"number-columns-repeated", reader.decoder())?
                            .and_then(|value| value.parse::<usize>().ok())
                            .unwrap_or(1)
                            .min(1000);
                    let cell = RanperenCell {
                        value_kind: xml_attribute(&event, b"value-type", reader.decoder())?,
                        formula: xml_attribute(&event, b"formula", reader.decoder())?,
                        value: xml_attribute(&event, b"string-value", reader.decoder())?
                            .or(xml_attribute(&event, b"date-value", reader.decoder())?)
                            .or(xml_attribute(&event, b"time-value", reader.decoder())?)
                            .or(xml_attribute(&event, b"boolean-value", reader.decoder())?)
                            .or(xml_attribute(&event, b"value", reader.decoder())?)
                            .unwrap_or_default(),
                        ..RanperenCell::default()
                    };
                    row.as_mut()
                        .unwrap()
                        .extend(std::iter::repeat_n(cell, repeat));
                }
                _ => {}
            },
            Ok(Event::Text(text)) if in_paragraph && cell.is_some() => {
                let decoded = text
                    .decode()
                    .map_err(|error| ImportError::Archive(error.to_string()))?;
                let decoded = quick_xml::escape::unescape(&decoded)
                    .map_err(|error| ImportError::Archive(error.to_string()))?;
                if !cell_has_cached_value {
                    if cell_paragraphs > 0 {
                        cell.as_mut().unwrap().value.push('\n');
                    }
                    cell.as_mut().unwrap().value.push_str(&decoded);
                    cell_paragraphs += 1;
                }
            }
            Ok(Event::End(event)) => match event.local_name().as_ref() {
                b"p" => in_paragraph = false,
                b"table-cell" | b"covered-table-cell" if cell.is_some() => {
                    row.as_mut().unwrap().extend(std::iter::repeat_n(
                        cell.take().unwrap(),
                        cell_repeat.min(1000),
                    ));
                }
                b"table-row" if row.is_some() => {
                    let row = row.take().unwrap();
                    if row
                        .iter()
                        .any(|cell| !cell.value.is_empty() || cell.formula.is_some())
                    {
                        let expanded = row_repeat.min(100);
                        if row_repeat > expanded {
                            unsupported.push(format!(
                                "sheet '{}' has a populated row repeated {row_repeat} times; only {expanded} copies were inventoried",
                                sheet.as_ref().unwrap().name
                            ));
                        }
                        for _ in 0..expanded {
                            sheet.as_mut().unwrap().rows.push(row.clone());
                        }
                    }
                }
                b"table" if sheet.is_some() => sheets.push(sheet.take().unwrap()),
                _ => {}
            },
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(ImportError::Archive(error.to_string())),
        }
    }
    if sheets
        .iter()
        .any(|sheet| sheet.name.eq_ignore_ascii_case("chart"))
    {
        unsupported.push("embedded chart rendering is not represented by the row inventory".into());
    }
    Ok((sheets, warnings, unsupported))
}

fn parse_xlsx(bytes: &[u8]) -> Result<ParsedWorkbookParts, ImportError> {
    use quick_xml::events::Event;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|error| ImportError::Archive(error.to_string()))?;
    let workbook = zip_member(&mut archive, "xl/workbook.xml")?;
    let relationships = zip_member(&mut archive, "xl/_rels/workbook.xml.rels")?;
    let mut rel_targets = BTreeMap::new();
    let mut reader = quick_xml::Reader::from_str(&relationships);
    loop {
        match reader.read_event() {
            Ok(Event::Start(event) | Event::Empty(event))
                if event.local_name().as_ref() == b"Relationship" =>
            {
                if let (Some(id), Some(target)) = (
                    xml_attribute(&event, b"Id", reader.decoder())?,
                    xml_attribute(&event, b"Target", reader.decoder())?,
                ) {
                    rel_targets.insert(id, target);
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(ImportError::Archive(error.to_string())),
        }
    }
    let mut declared = Vec::<(String, String, bool)>::new();
    reader = quick_xml::Reader::from_str(&workbook);
    loop {
        match reader.read_event() {
            Ok(Event::Start(event) | Event::Empty(event))
                if event.local_name().as_ref() == b"sheet" =>
            {
                let name = xml_attribute(&event, b"name", reader.decoder())?.unwrap_or_default();
                let relation = event
                    .attributes()
                    .with_checks(false)
                    .filter_map(Result::ok)
                    .find(|attribute| attribute.key.as_ref().ends_with(b":id"))
                    .map(|attribute| {
                        attribute.decoded_and_normalized_value(
                            quick_xml::XmlVersion::Implicit1_0,
                            reader.decoder(),
                        )
                    })
                    .transpose()
                    .map_err(|error| ImportError::Archive(error.to_string()))?
                    .map(|value| value.into_owned())
                    .ok_or_else(|| {
                        ImportError::Archive(format!("sheet '{name}' has no relationship"))
                    })?;
                let target = rel_targets.get(&relation).ok_or_else(|| {
                    ImportError::Archive(format!("sheet '{name}' has an unresolved relationship"))
                })?;
                let hidden = xml_attribute(&event, b"state", reader.decoder())?
                    .is_some_and(|state| state != "visible");
                let member = if target.starts_with('/') {
                    target.trim_start_matches('/').to_owned()
                } else {
                    format!("xl/{target}")
                };
                declared.push((name, member, hidden));
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(ImportError::Archive(error.to_string())),
        }
    }
    let shared = if archive
        .file_names()
        .any(|name| name == "xl/sharedStrings.xml")
    {
        parse_xlsx_shared_strings(&zip_member(&mut archive, "xl/sharedStrings.xml")?)?
    } else {
        Vec::new()
    };
    let mut sheets = Vec::new();
    for (name, member, hidden) in declared {
        let xml = zip_member(&mut archive, &member)?;
        sheets.push(parse_xlsx_sheet(&name, hidden, &xml, &shared)?);
    }
    let unsupported = if archive
        .file_names()
        .any(|name| name.starts_with("xl/charts/"))
    {
        vec!["embedded chart rendering is not represented by the row inventory".into()]
    } else {
        Vec::new()
    };
    Ok((sheets, Vec::new(), unsupported))
}

fn parse_xlsx_shared_strings(xml: &str) -> Result<Vec<String>, ImportError> {
    use quick_xml::events::Event;
    let mut result = Vec::new();
    let mut current = None::<String>;
    let mut in_text = false;
    let mut reader = quick_xml::Reader::from_str(xml);
    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) if event.local_name().as_ref() == b"si" => {
                current = Some(String::new())
            }
            Ok(Event::Start(event)) if event.local_name().as_ref() == b"t" && current.is_some() => {
                in_text = true
            }
            Ok(Event::Text(text)) if in_text => {
                let text = text
                    .decode()
                    .map_err(|error| ImportError::Archive(error.to_string()))?;
                let text = quick_xml::escape::unescape(&text)
                    .map_err(|error| ImportError::Archive(error.to_string()))?;
                current.as_mut().unwrap().push_str(&text);
            }
            Ok(Event::End(event)) if event.local_name().as_ref() == b"t" => in_text = false,
            Ok(Event::End(event)) if event.local_name().as_ref() == b"si" => {
                result.push(current.take().unwrap_or_default())
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(ImportError::Archive(error.to_string())),
        }
    }
    Ok(result)
}

fn xlsx_column_index(reference: &str) -> Result<usize, ImportError> {
    let mut value = 0usize;
    let mut found = false;
    for byte in reference.bytes().take_while(u8::is_ascii_alphabetic) {
        found = true;
        value = value
            .checked_mul(26)
            .and_then(|value| value.checked_add((byte.to_ascii_uppercase() - b'A' + 1) as usize))
            .ok_or_else(|| ImportError::Archive("XLSX column index overflow".into()))?;
    }
    if !found || value == 0 || value > 16_384 {
        return Err(ImportError::Archive(format!(
            "invalid XLSX cell reference '{reference}'"
        )));
    }
    Ok(value - 1)
}

fn parse_xlsx_sheet(
    name: &str,
    hidden: bool,
    xml: &str,
    shared: &[String],
) -> Result<RanperenSheet, ImportError> {
    use quick_xml::events::Event;
    let mut sheet = RanperenSheet {
        name: name.into(),
        hidden,
        ..RanperenSheet::default()
    };
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut active_cell = None::<(usize, RanperenCell, String)>;
    let mut row_index = 0usize;
    let mut text_tag = None::<u8>;
    loop {
        match reader.read_event() {
            Ok(Event::Start(event) | Event::Empty(event)) => match event.local_name().as_ref() {
                b"row" => {
                    row_index = xml_attribute(&event, b"r", reader.decoder())?
                        .and_then(|value| value.parse::<usize>().ok())
                        .unwrap_or(row_index.saturating_add(1));
                    if sheet.rows.len() < row_index {
                        sheet.rows.resize_with(row_index, Vec::new);
                    }
                    if xml_attribute(&event, b"hidden", reader.decoder())?
                        .is_some_and(|v| v == "1" || v == "true")
                    {
                        sheet.hidden_rows.push(row_index as u32);
                    }
                }
                b"c" => {
                    let reference = xml_attribute(&event, b"r", reader.decoder())?
                        .ok_or_else(|| ImportError::Archive("XLSX cell has no reference".into()))?;
                    let col = xlsx_column_index(&reference)?;
                    let cell_type =
                        xml_attribute(&event, b"t", reader.decoder())?.unwrap_or_default();
                    let style =
                        xml_attribute(&event, b"s", reader.decoder())?.and_then(|v| v.parse().ok());
                    active_cell = Some((
                        col,
                        RanperenCell {
                            value_kind: (!cell_type.is_empty()).then_some(cell_type.clone()),
                            style_index: style,
                            ..RanperenCell::default()
                        },
                        cell_type,
                    ));
                }
                b"f" if active_cell.is_some() => text_tag = Some(b'f'),
                b"v" if active_cell.is_some() => text_tag = Some(b'v'),
                b"t" if active_cell.is_some() => text_tag = Some(b't'),
                b"mergeCell" => {
                    if let Some(reference) = xml_attribute(&event, b"ref", reader.decoder())? {
                        sheet.merged_ranges.push(reference);
                    }
                }
                _ => {}
            },
            Ok(Event::Text(text)) if active_cell.is_some() && text_tag.is_some() => {
                let text = text
                    .decode()
                    .map_err(|error| ImportError::Archive(error.to_string()))?;
                let text = quick_xml::escape::unescape(&text)
                    .map_err(|error| ImportError::Archive(error.to_string()))?;
                match text_tag {
                    Some(b'f') => active_cell.as_mut().unwrap().1.formula = Some(text.into_owned()),
                    Some(b'v') | Some(b't') => {
                        active_cell.as_mut().unwrap().1.value.push_str(&text)
                    }
                    _ => {}
                }
            }
            Ok(Event::End(event)) => match event.local_name().as_ref() {
                b"f" | b"v" | b"t" => text_tag = None,
                b"c" => {
                    if let Some((column, mut cell, cell_type)) = active_cell.take() {
                        if cell_type == "s" {
                            let index = cell.value.parse::<usize>().map_err(|_| {
                                ImportError::Archive("invalid XLSX shared-string index".into())
                            })?;
                            cell.value = shared.get(index).cloned().ok_or_else(|| {
                                ImportError::Archive(
                                    "XLSX shared-string index is out of range".into(),
                                )
                            })?;
                        }
                        if let Some(row) = sheet.rows.get_mut(row_index.saturating_sub(1)) {
                            if row.len() <= column {
                                row.resize(column + 1, RanperenCell::default());
                            }
                            row[column] = cell;
                        }
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(ImportError::Archive(error.to_string())),
        }
    }
    Ok(sheet)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn archive(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options =
            zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (name, contents) in entries {
            writer.start_file(*name, options).unwrap();
            writer.write_all(contents).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn xlsx_inventory_resolves_relationships_shared_strings_and_formulas() {
        let bytes = archive_bytes_for_test();
        let (sheets, _, _) = parse_xlsx(&bytes).unwrap();
        let sheet = &sheets[0];
        assert_eq!(sheet.rows[0][0].value, "Scene");
        assert_eq!(sheet.rows[0][2].value, "Literal");
        assert_eq!(sheet.rows[1][1].value, "Start Time");
        assert_eq!(sheet.rows[1][2].value, "2");
        assert_eq!(sheet.rows[1][2].formula.as_deref(), Some("1+1"));
        assert_eq!(sheet.merged_ranges, vec!["A1:B1"]);
    }

    fn archive_bytes_for_test() -> Vec<u8> {
        archive(&[
            ("xl/workbook.xml", br#"<workbook xmlns:r="rel"><sheets><sheet name="Arc" sheetId="1" r:id="rId1"/></sheets></workbook>"#),
            ("xl/_rels/workbook.xml.rels", br#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/></Relationships>"#),
            ("xl/sharedStrings.xml", br#"<sst><si><t>Scene</t></si><si><r><t>Start</t></r><r><t> Time</t></r></si></sst>"#),
            ("xl/worksheets/sheet1.xml", br#"<worksheet><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="C1" t="inlineStr"><is><t>Literal</t></is></c></row><row r="2"><c r="B2" t="s"><v>1</v></c><c r="C2"><f>1+1</f><v>2</v></c></row></sheetData><mergeCells><mergeCell ref="A1:B1"/></mergeCells></worksheet>"#),
        ])
    }

    #[test]
    fn ods_inventory_expands_repeated_cells_and_retains_formula_and_merged_cells() {
        let bytes = archive(&[("content.xml", br#"<document-content xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"><table:table table:name="Arc"><table:table-row><table:table-cell office:value-type="string"><text:p>Scene</text:p></table:table-cell><table:table-cell table:number-columns-repeated="2"/></table:table-row><table:table-row><table:table-cell table:formula="of:=1+1" office:value-type="float" office:value="2"><text:p>2</text:p></table:table-cell></table:table-row></table:table></document-content>"#)]);
        let (sheets, _, _) = parse_ods(&bytes).unwrap();
        assert_eq!(sheets[0].name, "Arc");
        assert_eq!(sheets[0].rows[0].len(), 3);
        assert_eq!(sheets[0].rows[0][0].value, "Scene");
        assert_eq!(sheets[0].rows[1][0].formula.as_deref(), Some("of:=1+1"));
        assert_eq!(sheets[0].rows[1][0].value, "2");
    }

    #[test]
    fn ods_ignores_empty_repeated_rows_and_reports_capped_populated_repeats() {
        let bytes = archive(&[(
            "content.xml",
            br#"<document-content xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"><table:table table:name="Arc"><table:table-row><table:table-cell office:value-type="string"><text:p>Scene Description</text:p></table:table-cell></table:table-row><table:table-row table:number-rows-repeated="100000"/><table:table-row table:number-rows-repeated="101"><table:table-cell office:value-type="string"><text:p>Repeated scene</text:p></table:table-cell></table:table-row></table:table></document-content>"#,
        )]);
        let (sheets, warnings, unsupported) = parse_ods(&bytes).unwrap();

        assert!(warnings.is_empty());
        assert_eq!(sheets[0].rows.len(), 101);
        assert_eq!(sheets[0].rows[1][0].value, "Repeated scene");
        assert!(unsupported.iter().any(|message| {
            message.contains("populated row repeated 101 times")
                && message.contains("only 100 copies were inventoried")
        }));
    }

    #[test]
    fn ranperen_inspector_rejects_unsupported_extensions_without_writing_source() {
        let error = inspect_ranperen_workbook("book.xls").unwrap_err();
        assert!(matches!(error, ImportError::UnsupportedFormat(_)));
    }

    #[test]
    fn common_inventory_preserves_sheet_row_coordinates_and_formula_source() {
        let workbook = RanperenWorkbook {
            source_identifier: "fixture.ods".into(),
            source_fingerprint: "abc123".into(),
            format: "ods".into(),
            sheets: vec![RanperenSheet {
                name: "Arc".into(),
                rows: vec![
                    vec![RanperenCell {
                        value: "Timeline".into(),
                        ..Default::default()
                    }],
                    vec![
                        RanperenCell {
                            value: "Scene Description".into(),
                            ..Default::default()
                        },
                        RanperenCell {
                            value: "Purpose".into(),
                            ..Default::default()
                        },
                    ],
                    vec![
                        RanperenCell {
                            value: "Opening".into(),
                            ..Default::default()
                        },
                        RanperenCell {
                            value: "Introduce the setting".into(),
                            formula: Some("=A1".into()),
                            ..Default::default()
                        },
                    ],
                ],
                ..Default::default()
            }],
            warnings: Vec::new(),
            unsupported: Vec::new(),
        };
        let inventory = workbook.to_import_inventory();
        inventory.validate().unwrap();
        assert_eq!(inventory.items.len(), 2);
        assert_eq!(inventory.items[0].item_type, "source-context-row");
        assert_eq!(inventory.items[0].source_document_id, "Arc:1");
        assert_eq!(inventory.items[0].fields["Text"], "Column 1: Timeline");
        assert_eq!(inventory.items[1].source_document_id, "Arc:3");
        assert_eq!(inventory.items[1].source_row, Some(3));
        assert_eq!(inventory.items[1].fields["Scene Description"], "Opening");
        assert_eq!(inventory.items[1].fields["Purpose.__formula"], "=A1");
    }

    #[test]
    fn unheaded_non_note_sheets_retain_every_non_empty_source_row() {
        let workbook = RanperenWorkbook {
            source_identifier: "fixture.ods".into(),
            source_fingerprint: "abc123".into(),
            format: "ods".into(),
            sheets: vec![RanperenSheet {
                name: "Reference Items".into(),
                rows: vec![
                    vec![RanperenCell {
                        value: "Opening beat".into(),
                        ..Default::default()
                    }],
                    vec![RanperenCell {
                        value: "Move the reveal later".into(),
                        ..Default::default()
                    }],
                ],
                ..Default::default()
            }],
            warnings: Vec::new(),
            unsupported: Vec::new(),
        };

        let inventory = workbook.to_import_inventory();
        inventory.validate().unwrap();
        assert_eq!(inventory.items.len(), 2);
        assert!(inventory.items.iter().all(|item| {
            item.item_type == "unheaded-spreadsheet-row" && item.fields.contains_key("Text")
        }));
        assert_eq!(inventory.items[0].fields["Text"], "Column 1: Opening beat");
        assert_eq!(
            inventory.items[1].fields["Text"],
            "Column 1: Move the reveal later"
        );
        assert!(inventory.warnings.iter().any(|warning| {
            warning.contains("no usable column headings")
                && warning.contains("non-empty rows are retained")
        }));
    }

    #[test]
    fn single_column_notes_are_preserved_as_inventory_items_without_inventing_headers() {
        let workbook = RanperenWorkbook {
            source_identifier: "fixture.ods".into(),
            source_fingerprint: "abc123".into(),
            format: "ods".into(),
            sheets: vec![RanperenSheet {
                name: "Notes on Format".into(),
                rows: vec![
                    vec![RanperenCell {
                        value: "Keep the author notes".into(),
                        ..Default::default()
                    }],
                    vec![RanperenCell::default()],
                ],
                ..Default::default()
            }],
            warnings: Vec::new(),
            unsupported: Vec::new(),
        };
        let inventory = workbook.to_import_inventory();
        inventory.validate().unwrap();
        assert_eq!(inventory.items.len(), 1);
        assert_eq!(inventory.items[0].item_type, "research-note-row");
        assert_eq!(inventory.items[0].source_row, Some(1));
        assert_eq!(inventory.items[0].fields["Text"], "Keep the author notes");
        assert!(
            !inventory
                .warnings
                .iter()
                .any(|warning| warning.contains("Notes on Format"))
        );
    }
}
