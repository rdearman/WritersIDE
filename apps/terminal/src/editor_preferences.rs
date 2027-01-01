use super::*;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct TextExpansionFile {
    pub(super) text_expansion: TextExpansionConfig,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct EditorPreferencesFile {
    editor: EditorPreferences,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct TextExpansionConfig {
    pub(super) enabled: bool,
    pub(super) triggers: Vec<String>,
    pub(super) mappings: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct EditorPreferences {
    pub(super) line_ending: String,
    pub(super) indentation: String,
    pub(super) indent_width: usize,
    #[serde(default)]
    pub(super) show_formatting_marks: bool,
    #[serde(default = "default_rendered_markdown")]
    pub(super) rendered_markdown: bool,
    pub(super) contextual_help: bool,
    #[serde(default)]
    pub(super) recent_special_characters: Vec<String>,
    #[serde(default = "default_date_format")]
    pub(super) date_format: String,
    #[serde(default = "default_custom_date_format")]
    pub(super) custom_date_format: String,
    #[serde(default = "default_time_format")]
    pub(super) time_format: String,
    #[serde(default = "default_time_zone")]
    pub(super) time_zone: String,
    #[serde(default = "default_automatic_backups")]
    pub(super) automatic_backups: bool,
    #[serde(default = "default_backup_interval_minutes")]
    pub(super) backup_interval_minutes: u16,
    #[serde(default = "default_backup_retention")]
    pub(super) backup_retention: usize,
    #[serde(default)]
    pub(super) backup_destination: String,
    #[serde(default = "default_backup_on_exit")]
    pub(super) backup_on_exit: bool,
    #[serde(default = "default_backup_on_close")]
    pub(super) backup_on_close: bool,
    #[serde(default = "default_backup_changed_only")]
    pub(super) backup_changed_only: bool,
}

impl Default for TextExpansionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            triggers: vec!["space".into(), "enter".into()],
            mappings: BTreeMap::new(),
        }
    }
}

pub(super) fn default_automatic_backups() -> bool {
    true
}
pub(super) fn default_backup_interval_minutes() -> u16 {
    15
}
pub(super) fn default_backup_retention() -> usize {
    24
}
pub(super) fn default_backup_on_exit() -> bool {
    true
}
pub(super) fn default_backup_on_close() -> bool {
    true
}
pub(super) fn default_backup_changed_only() -> bool {
    true
}

pub(super) fn default_date_format() -> String {
    "auto".into()
}
pub(super) fn default_custom_date_format() -> String {
    "dd/MM/yyyy".into()
}
pub(super) fn default_rendered_markdown() -> bool {
    true
}
pub(super) fn default_time_format() -> String {
    "auto".into()
}
pub(super) fn default_time_zone() -> String {
    "local".into()
}

impl Default for EditorPreferences {
    fn default() -> Self {
        Self {
            line_ending: "lf".into(),
            indentation: "tabs".into(),
            indent_width: 4,
            show_formatting_marks: false,
            rendered_markdown: true,
            contextual_help: true,
            recent_special_characters: Vec::new(),
            date_format: default_date_format(),
            custom_date_format: default_custom_date_format(),
            time_format: default_time_format(),
            time_zone: default_time_zone(),
            automatic_backups: default_automatic_backups(),
            backup_interval_minutes: default_backup_interval_minutes(),
            backup_retention: default_backup_retention(),
            backup_destination: String::new(),
            backup_on_exit: default_backup_on_exit(),
            backup_on_close: default_backup_on_close(),
            backup_changed_only: default_backup_changed_only(),
        }
    }
}

pub(super) fn load_editor_preferences(
    root: &Path,
) -> Result<EditorPreferences, Box<dyn std::error::Error>> {
    let path = root.join(".writers-ide/editor-preferences.toml");
    match fs::read_to_string(path) {
        Ok(text) => {
            let file: EditorPreferencesFile = toml::from_str(&text)?;
            validate_editor_preferences(&file.editor)?;
            Ok(file.editor)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(EditorPreferences::default()),
        Err(error) => Err(error.into()),
    }
}

pub(super) fn save_editor_preferences(
    root: &Path,
    preferences: &EditorPreferences,
) -> Result<(), Box<dyn std::error::Error>> {
    validate_editor_preferences(preferences)?;
    let directory = root.join(".writers-ide");
    fs::create_dir_all(&directory)?;
    let path = directory.join("editor-preferences.toml");
    let text = toml::to_string_pretty(&EditorPreferencesFile {
        editor: preferences.clone(),
    })?;
    let mut temporary = tempfile::NamedTempFile::new_in(&directory)?;
    use std::io::Write;
    temporary.write_all(text.as_bytes())?;
    temporary.as_file().sync_all()?;
    temporary.persist(&path)?;
    fs::File::open(directory)?.sync_all()?;
    Ok(())
}

pub(super) fn validate_editor_preferences(
    preferences: &EditorPreferences,
) -> Result<(), Box<dyn std::error::Error>> {
    if !matches!(preferences.line_ending.as_str(), "lf" | "crlf")
        || !matches!(preferences.indentation.as_str(), "tabs" | "spaces")
        || !(1..=8).contains(&preferences.indent_width)
    {
        return Err("editor preferences require line_ending=lf|crlf, indentation=tabs|spaces, and indent_width=1..8".into());
    }
    if !matches!(
        preferences.date_format.as_str(),
        "auto" | "en-GB" | "en-US" | "european" | "korean" | "iso" | "long" | "custom"
    ) || !matches!(
        preferences.time_format.as_str(),
        "auto" | "12-hour" | "24-hour"
    ) || !matches!(preferences.time_zone.as_str(), "local" | "utc")
        || validate_custom_date_format(&preferences.custom_date_format).is_err()
    {
        return Err("date/time preferences require a supported date format, time format, timezone and valid custom date pattern".into());
    }
    if !(5..=720).contains(&preferences.backup_interval_minutes)
        || !(1..=96).contains(&preferences.backup_retention)
        || preferences.backup_destination.len() > 4096
    {
        return Err("automatic backup interval must be 5–720 minutes, retention 1–96, and destination at most 4096 bytes".into());
    }
    if preferences.recent_special_characters.len() > 12
        || preferences
            .recent_special_characters
            .iter()
            .any(|character| {
                character.chars().count() != 1 || character.chars().any(char::is_control)
            })
        || preferences
            .recent_special_characters
            .iter()
            .collect::<BTreeSet<_>>()
            .len()
            != preferences.recent_special_characters.len()
    {
        return Err(
            "recent special characters must contain at most 12 distinct printable Unicode scalars"
                .into(),
        );
    }
    Ok(())
}

pub(super) fn validate_backup_destination(
    project_root: &Path,
    destination: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if destination.trim().is_empty() {
        return Ok(());
    }
    let path = Path::new(destination.trim());
    if !path.is_absolute() {
        return Err("backup destination must be an absolute folder path".into());
    }
    let project = project_root.canonicalize()?;
    let mut existing = path;
    while !existing.exists() {
        existing = existing
            .parent()
            .ok_or("backup destination has no existing parent folder")?;
    }
    let canonical = existing.canonicalize()?;
    if canonical.starts_with(project) {
        return Err("automatic backups must be stored outside the project folder".into());
    }
    Ok(())
}

pub(super) fn validate_custom_date_format(pattern: &str) -> Result<(), String> {
    if pattern.is_empty() || pattern.len() > 64 {
        return Err("custom date format must contain 1 to 64 characters".into());
    }
    let mut index = 0;
    let mut has_year = false;
    let mut has_month = false;
    let mut has_day = false;
    while index < pattern.len() {
        let remaining = &pattern[index..];
        let token = ["yyyy", "MMMM", "MMM", "yy", "MM", "dd", "M", "d"]
            .into_iter()
            .find(|token| remaining.starts_with(token));
        if let Some(token) = token {
            match token {
                "yyyy" | "yy" => has_year = true,
                "MMMM" | "MMM" | "MM" | "M" => has_month = true,
                "dd" | "d" => has_day = true,
                _ => {}
            }
            index += token.len();
        } else {
            let character = remaining.chars().next().expect("non-empty remainder");
            if character.is_ascii_alphanumeric() || character.is_control() {
                return Err(format!(
                    "unsupported custom date format token near '{character}'"
                ));
            }
            index += character.len_utf8();
        }
    }
    if !has_year || !has_month || !has_day {
        return Err("custom date format must include year, month and day".into());
    }
    Ok(())
}

pub(super) fn format_date_pattern(date: time::Date, pattern: &str, locale: &str) -> String {
    let year = date.year();
    let month = date.month() as u8;
    let day = date.day();
    let month_names = match locale {
        "fr" => [
            "janvier",
            "février",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août",
            "septembre",
            "octobre",
            "novembre",
            "décembre",
        ],
        "de" => [
            "Januar",
            "Februar",
            "März",
            "April",
            "Mai",
            "Juni",
            "Juli",
            "August",
            "September",
            "Oktober",
            "November",
            "Dezember",
        ],
        "it" => [
            "gennaio",
            "febbraio",
            "marzo",
            "aprile",
            "maggio",
            "giugno",
            "luglio",
            "agosto",
            "settembre",
            "ottobre",
            "novembre",
            "dicembre",
        ],
        "es" => [
            "enero",
            "febrero",
            "marzo",
            "abril",
            "mayo",
            "junio",
            "julio",
            "agosto",
            "septiembre",
            "octubre",
            "noviembre",
            "diciembre",
        ],
        _ => [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ],
    };
    let mut result = String::new();
    let mut index = 0;
    while index < pattern.len() {
        let remaining = &pattern[index..];
        if remaining.starts_with("yyyy") {
            result.push_str(&format!("{year:04}"));
            index += 4;
        } else if remaining.starts_with("MMMM") {
            result.push_str(month_names[usize::from(month - 1)]);
            index += 4;
        } else if remaining.starts_with("MMM") {
            let name = month_names[usize::from(month - 1)];
            result.push_str(name.chars().take(3).collect::<String>().as_str());
            index += 3;
        } else if remaining.starts_with("yy") {
            result.push_str(&format!("{:02}", year.rem_euclid(100)));
            index += 2;
        } else if remaining.starts_with("MM") {
            result.push_str(&format!("{month:02}"));
            index += 2;
        } else if remaining.starts_with("dd") {
            result.push_str(&format!("{day:02}"));
            index += 2;
        } else if remaining.starts_with('M') {
            result.push_str(&month.to_string());
            index += 1;
        } else if remaining.starts_with('d') {
            result.push_str(&day.to_string());
            index += 1;
        } else {
            let character = remaining.chars().next().expect("non-empty remainder");
            result.push(character);
            index += character.len_utf8();
        }
    }
    result
}

pub(super) fn system_date_locale() -> &'static str {
    let locale = ["LC_ALL", "LC_TIME", "LANG"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|value| !value.is_empty())
        .unwrap_or_default();
    let language = locale
        .split(['.', '@'])
        .next()
        .unwrap_or_default()
        .replace('-', "_");
    if language.ends_with("_US") {
        "en-US"
    } else if language.starts_with("ko") {
        "ko"
    } else if language.starts_with("fr") {
        "fr"
    } else if language.starts_with("de") {
        "de"
    } else if language.starts_with("it") {
        "it"
    } else if language.starts_with("es") {
        "es"
    } else {
        "en-GB"
    }
}

pub(super) fn effective_date_pattern(preferences: &EditorPreferences, locale: &str) -> String {
    match preferences.date_format.as_str() {
        "en-GB" => "dd/MM/yyyy".into(),
        "en-US" => "MM/dd/yyyy".into(),
        "european" => "dd.MM.yyyy".into(),
        "korean" => "yyyy.MM.dd".into(),
        "iso" => "yyyy-MM-dd".into(),
        "long" if locale == "en-US" => "MMMM d, yyyy".into(),
        "long" if locale == "ko" => "yyyy년 M월 d일".into(),
        "long" if locale == "fr" => "d MMMM yyyy".into(),
        "long" if locale == "de" => "d. MMMM yyyy".into(),
        "long" if locale == "it" || locale == "es" => "d MMMM yyyy".into(),
        "long" => "d MMMM yyyy".into(),
        "custom" => preferences.custom_date_format.clone(),
        _ if locale == "en-US" => "MM/dd/yyyy".into(),
        _ if locale == "ko" => "yyyy.MM.dd".into(),
        _ if matches!(locale, "fr" | "de" | "it" | "es") => "dd.MM.yyyy".into(),
        _ => "dd/MM/yyyy".into(),
    }
}

pub(super) fn format_insert_date_time(
    now: time::OffsetDateTime,
    preferences: &EditorPreferences,
    locale: &str,
    local_offset: Option<time::UtcOffset>,
    kind: DateTimeInsertion,
) -> Result<String, String> {
    let utc = preferences.time_zone == "utc";
    let timestamp = if utc {
        now.to_offset(time::UtcOffset::UTC)
    } else if let Some(offset) = local_offset {
        now.to_offset(offset)
    } else {
        now.to_offset(time::UtcOffset::UTC)
    };
    let date_pattern = effective_date_pattern(preferences, locale);
    let date = format_date_pattern(timestamp.date(), &date_pattern, locale);
    let use_twelve_hour = match preferences.time_format.as_str() {
        "12-hour" => true,
        "24-hour" => false,
        _ => locale == "en-US",
    };
    let hour = timestamp.hour();
    let time = if use_twelve_hour {
        let suffix = if hour < 12 { "am" } else { "pm" };
        format!(
            "{}:{:02} {suffix}",
            match hour % 12 {
                0 => 12,
                value => value,
            },
            timestamp.minute()
        )
    } else {
        format!("{hour:02}:{:02}", timestamp.minute())
    };
    let time = if utc { format!("{time} UTC") } else { time };
    match kind {
        DateTimeInsertion::Date => Ok(date),
        DateTimeInsertion::Time => Ok(time),
        DateTimeInsertion::DateAndTime => Ok(format!("{date} {time}")),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DateTimeInsertion {
    Date,
    Time,
    DateAndTime,
}
