//! Read-only analytical projections over the canonical story model.
use harper_core::{
    Dialect, Document,
    linting::{Lint, LintGroup, Linter, Suggestion},
    parsers::MarkdownOptions,
    spell::FstDictionary,
    weirpack::Weirpack,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;
use story_core::{ParticipationRole, TimeOrdering};
use unicode_segmentation::UnicodeSegmentation;

pub mod linguistic;
pub mod report_builder;

/// A locally loaded MyThes-compatible dictionary. The parser accepts the
/// redistributable text data format used by LibreOffice's Mythes packages; no
/// network access or native runtime library is required.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct OfflineThesaurus {
    pub encoding: String,
    pub entries: BTreeMap<String, Vec<ThesaurusSense>>,
}

#[cfg(test)]
mod thesaurus_tests {
    use super::OfflineThesaurus;

    #[test]
    fn mythes_lookup_is_offline_case_insensitive_and_groups_senses() {
        let source =
            "UTF-8\n2\ncolour|2\n(noun)|color|hue\n(verb)|tint|paint\nbook|1\n(noun)|volume|tome\n";
        let thesaurus = OfflineThesaurus::parse_mythes_data(source).unwrap();
        let senses = thesaurus.lookup("COLOUR").unwrap();
        assert_eq!(senses.len(), 2);
        assert_eq!(senses[0].part_of_speech.as_deref(), Some("noun"));
        assert_eq!(senses[0].synonyms, ["color", "hue"]);
        assert_eq!(thesaurus.lookup("missing"), None);
    }

    #[test]
    fn malformed_or_inconsistent_mythes_data_is_rejected() {
        assert!(OfflineThesaurus::parse_mythes_data("UTF-16\n0\n").is_err());
        assert!(OfflineThesaurus::parse_mythes_data("UTF-8\n2\nword|1\n(noun)|term\n").is_err());
        assert!(OfflineThesaurus::parse_mythes_data("UTF-8\n1\nword|2\n(noun)|term\n").is_err());
    }

    #[test]
    fn mythes_bytes_decode_declared_legacy_encodings() {
        let data = b"ISO8859-1\ncaf\xe9|1\n(noun)|infusion\n";
        let thesaurus = OfflineThesaurus::parse_mythes_bytes(data).unwrap();
        assert_eq!(thesaurus.encoding, "ISO8859-1");
        assert_eq!(thesaurus.lookup("CAFÉ").unwrap()[0].synonyms, ["infusion"]);
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ThesaurusSense {
    pub part_of_speech: Option<String>,
    pub synonyms: Vec<String>,
}

impl OfflineThesaurus {
    pub fn parse_mythes_bytes(bytes: &[u8]) -> Result<Self, String> {
        let header_end = bytes
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or_else(|| "MyThes data is missing its encoding header".to_owned())?;
        let source_encoding = std::str::from_utf8(&bytes[..header_end])
            .map_err(|_| "MyThes encoding header is not ASCII/UTF-8".to_owned())?
            .trim();
        let encoding = encoding_rs::Encoding::for_label(source_encoding.as_bytes())
            .ok_or_else(|| format!("unsupported MyThes encoding '{source_encoding}'"))?;
        let (decoded, had_errors) = encoding.decode_without_bom_handling(&bytes[header_end + 1..]);
        if had_errors {
            return Err(format!(
                "MyThes data contains invalid {source_encoding} sequences"
            ));
        }
        let normalized = format!("UTF-8\n{decoded}");
        let mut result = Self::parse_mythes_data(&normalized)?;
        result.encoding = source_encoding.to_owned();
        Ok(result)
    }

    pub fn parse_mythes_data(source: &str) -> Result<Self, String> {
        let mut lines = source.lines();
        let encoding = lines
            .next()
            .ok_or_else(|| "MyThes data is empty".to_owned())?
            .trim()
            .to_owned();
        if !encoding.eq_ignore_ascii_case("UTF-8") {
            return Err(format!("unsupported MyThes encoding '{encoding}'"));
        }
        // The companion .idx has a total-entry count after its encoding
        // header; the .dat data file begins directly with the first headword.
        // Accept either form while parsing the .dat file itself.
        let remaining = lines.collect::<Vec<_>>();
        let declared = remaining
            .first()
            .and_then(|line| line.trim().parse::<usize>().ok());
        let records = if declared.is_some() {
            &remaining[1..]
        } else {
            &remaining[..]
        };
        let mut result = Self {
            encoding,
            entries: BTreeMap::new(),
        };
        let mut parsed = 0usize;
        let mut lines = records.iter().copied();
        while let Some(header) = lines.next() {
            let header = header.trim_end_matches('\r');
            if header.is_empty() {
                continue;
            }
            let (word, count) = header
                .rsplit_once('|')
                .ok_or_else(|| format!("invalid MyThes headword record: {header}"))?;
            if word.is_empty() {
                return Err("MyThes headword cannot be empty".into());
            }
            let count = count
                .parse::<usize>()
                .map_err(|_| format!("invalid MyThes sense count for '{word}'"))?;
            let mut senses = Vec::with_capacity(count);
            for _ in 0..count {
                let line = lines
                    .next()
                    .ok_or_else(|| format!("truncated MyThes senses for '{word}'"))?
                    .trim_end_matches('\r');
                let mut fields = line.split('|');
                let first = fields.next().unwrap_or_default();
                let (part_of_speech, first_synonym) =
                    if first.starts_with('(') && first.ends_with(')') {
                        (Some(first[1..first.len() - 1].to_owned()), None)
                    } else {
                        (None, Some(first))
                    };
                let synonyms = first_synonym
                    .into_iter()
                    .chain(fields)
                    .filter(|term| !term.trim().is_empty())
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                senses.push(ThesaurusSense {
                    part_of_speech,
                    synonyms,
                });
            }
            result.entries.insert(word.to_lowercase(), senses);
            parsed += 1;
        }
        if declared.is_some_and(|declared| parsed != declared) {
            let declared = declared.unwrap_or_default();
            return Err(format!(
                "MyThes data declares {declared} entries but contains {parsed}"
            ));
        }
        Ok(result)
    }

    pub fn lookup(&self, word: &str) -> Option<&[ThesaurusSense]> {
        self.entries.get(&word.to_lowercase()).map(Vec::as_slice)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProofreadingConfig {
    pub version: u16,
    pub rules: Vec<ProofreadingRule>,
    #[serde(default)]
    pub grammar: GrammarProofreadingConfig,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GrammarProofreadingConfig {
    /// Grammar engine selected for interactive checks. Harper remains the
    /// default; LanguageTool is an optional locally hosted provider.
    #[serde(default)]
    pub provider: GrammarProviderKind,
    /// Local LanguageTool server base URL. Network manuscript submission is
    /// deliberately not supported by this configuration.
    #[serde(default = "default_language_tool_endpoint")]
    pub language_tool_endpoint: String,
    /// Harper lint categories enabled for this project. The set is explicit so
    /// new categories in a later engine version do not silently change policy.
    pub categories: BTreeMap<String, GrammarCategorySetting>,
    /// Optional per-linter overrides. Missing entries retain Harper's curated
    /// defaults; explicit entries persist the author's on/off choice.
    #[serde(default)]
    pub rule_overrides: BTreeMap<String, bool>,
    /// Exact words or phrases that the author wants omitted from grammar review.
    pub excluded_terms: BTreeSet<String>,
    /// Run an offline grammar pass after a scene is successfully saved.
    #[serde(default)]
    pub background_enabled: bool,
    /// Include grammar findings in compile diagnostics when explicitly enabled.
    #[serde(default)]
    pub compile_enabled: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GrammarProviderKind {
    #[default]
    Harper,
    LanguageTool,
}

fn default_language_tool_endpoint() -> String {
    "http://127.0.0.1:8081".into()
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GrammarCategorySetting {
    pub enabled: bool,
    pub severity: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProofreadingRule {
    pub id: String,
    pub enabled: bool,
    /// Built-ins: `repeated-word`, `double-space`, `space-before-punctuation`; custom: `regex`.
    pub kind: String,
    pub pattern: Option<String>,
    pub severity: String,
    pub message: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProofreadingPreset {
    Drafting,
    Copyedit,
    Publication,
    Quiet,
    Thorough,
    Extended,
    Pedantic,
}

impl ProofreadingPreset {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "drafting" | "standard" => Some(Self::Drafting),
            "copyedit" => Some(Self::Copyedit),
            "publication" => Some(Self::Publication),
            "quiet" => Some(Self::Quiet),
            "thorough" => Some(Self::Thorough),
            "extended" => Some(Self::Extended),
            "pedantic" => Some(Self::Pedantic),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Drafting => "drafting",
            Self::Copyedit => "copyedit",
            Self::Publication => "publication",
            Self::Quiet => "quiet",
            Self::Thorough => "thorough",
            Self::Extended => "extended",
            Self::Pedantic => "pedantic",
        }
    }
}

impl Default for ProofreadingConfig {
    fn default() -> Self {
        let mut config = Self::preset(ProofreadingPreset::Drafting);
        config.grammar = GrammarProofreadingConfig::default();
        config
    }
}

impl Default for GrammarProofreadingConfig {
    fn default() -> Self {
        let mut categories = harper_category_names()
            .iter()
            .map(|category| {
                (
                    (*category).to_owned(),
                    GrammarCategorySetting {
                        enabled: !matches!(
                            *category,
                            "Enhancement" | "Readability" | "Redundancy" | "Style"
                        ),
                        severity: "suggestion".into(),
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        // WIDE's Spell Check workflow owns spelling diagnostics. Keep Harper's
        // spelling category off here to avoid duplicate reports by default.
        for category in ["Regionalism", "Spelling"] {
            if let Some(setting) = categories.get_mut(category) {
                setting.enabled = false;
            }
        }
        Self {
            provider: GrammarProviderKind::Harper,
            language_tool_endpoint: default_language_tool_endpoint(),
            categories,
            rule_overrides: BTreeMap::new(),
            excluded_terms: BTreeSet::new(),
            background_enabled: false,
            compile_enabled: false,
        }
    }
}

fn harper_category_names() -> &'static [&'static str] {
    &[
        "Agreement",
        "BoundaryError",
        "Capitalization",
        "Eggcorn",
        "Enhancement",
        "Formatting",
        "Grammar",
        "Malapropism",
        "Miscellaneous",
        "Nonstandard",
        "Punctuation",
        "Readability",
        "Redundancy",
        "Regionalism",
        "Repetition",
        "Spelling",
        "Style",
        "Typo",
        "Usage",
        "WordChoice",
        "WordOrder",
    ]
}

/// Return the stable rule names exposed by the bundled Harper version.
/// Names are suitable for project settings and must be treated as versioned
/// identifiers when the Harper dependency changes.
pub fn harper_rule_names() -> Vec<String> {
    static NAMES: LazyLock<Vec<String>> = LazyLock::new(|| {
        let dialect = Dialect::try_from_bcp47("en-GB").expect("built-in Harper dialect is valid");
        let group = LintGroup::new_curated(FstDictionary::curated(), dialect);
        let mut names = group.iter_keys().map(str::to_owned).collect::<Vec<_>>();
        names.sort();
        names
    });
    NAMES.clone()
}

impl ProofreadingConfig {
    pub fn preset(preset: ProofreadingPreset) -> Self {
        let mut config = Self {
            version: 1,
            rules: vec![
                ProofreadingRule {
                    id: "repeated-word".into(),
                    enabled: true,
                    kind: "repeated-word".into(),
                    pattern: None,
                    severity: "warning".into(),
                    message: "Repeated word".into(),
                },
                ProofreadingRule {
                    id: "double-space".into(),
                    enabled: true,
                    kind: "double-space".into(),
                    pattern: None,
                    severity: "information".into(),
                    message: "Repeated spaces".into(),
                },
                ProofreadingRule {
                    id: "space-before-punctuation".into(),
                    enabled: true,
                    kind: "space-before-punctuation".into(),
                    pattern: None,
                    severity: "information".into(),
                    message: "Space before punctuation".into(),
                },
            ],
            grammar: GrammarProofreadingConfig::default(),
        };
        match preset {
            ProofreadingPreset::Drafting => {}
            ProofreadingPreset::Copyedit => {
                for rule in &mut config.rules {
                    rule.severity = "warning".into();
                }
            }
            ProofreadingPreset::Publication => {
                for rule in &mut config.rules {
                    rule.severity = if rule.kind == "repeated-word" {
                        "error"
                    } else {
                        "warning"
                    }
                    .into();
                }
            }
            ProofreadingPreset::Quiet => {
                for rule in &mut config.rules {
                    rule.severity = "off".into();
                }
            }
            ProofreadingPreset::Thorough | ProofreadingPreset::Extended => {
                for rule in &mut config.rules {
                    rule.severity = "warning".into();
                }
            }
            ProofreadingPreset::Pedantic => {
                for rule in &mut config.rules {
                    rule.severity = "error".into();
                }
            }
        }
        config
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err(format!(
                "unsupported diagnostics configuration version {}",
                self.version
            ));
        }
        let mut ids = BTreeSet::new();
        for rule in &self.rules {
            if rule.id.trim().is_empty() || !ids.insert(rule.id.as_str()) {
                return Err(format!(
                    "diagnostic rule ID is empty or duplicated: {}",
                    rule.id
                ));
            }
            if !matches!(
                rule.severity.as_str(),
                "off" | "error" | "warning" | "information" | "info"
            ) {
                return Err(format!("invalid severity in rule {}", rule.id));
            }
            match rule.kind.as_str() {
                "repeated-word" | "double-space" | "space-before-punctuation" => {}
                "regex" => {
                    let pattern = rule
                        .pattern
                        .as_deref()
                        .ok_or_else(|| format!("regex rule {} has no pattern", rule.id))?;
                    regex::Regex::new(pattern)
                        .map_err(|error| format!("invalid regex in rule {}: {error}", rule.id))?;
                }
                other => return Err(format!("unknown diagnostic rule kind: {other}")),
            }
        }
        validate_grammar_config(&self.grammar)?;
        Ok(())
    }
    pub fn to_toml(&self) -> Result<String, String> {
        self.validate()?;
        toml::to_string_pretty(self).map_err(|error| error.to_string())
    }
    pub fn from_toml(source: &str) -> Result<Self, String> {
        let config: Self = toml::from_str(source).map_err(|error| error.to_string())?;
        config.validate()?;
        Ok(config)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofreadingFinding {
    pub byte_range: std::ops::Range<usize>,
    pub category: String,
    pub severity: String,
    pub message: String,
    /// Suggested replacement strings. Applying a suggestion is always an explicit editor action.
    pub suggestions: Vec<String>,
}

/// Offline grammar and spelling capability provided by the embedded Harper engine.
/// Harper currently supplies grammar rules for English dialects only; the existing
/// Aspell/Hunspell integrations remain responsible for other project languages.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrammarCapability {
    pub engine: &'static str,
    pub supported_language_tags: &'static [&'static str],
    /// Some providers obtain the installed language list at runtime.
    pub language_support_is_service_defined: bool,
    pub offline: bool,
    pub markup_aware: bool,
}

/// Common boundary for offline grammar engines. Providers return WIDE's stable
/// UTF-8 byte-span finding type; source-revision checks and UI application stay
/// in the existing proofreading workflow.
pub trait GrammarProvider: Send + Sync {
    fn capability(&self) -> GrammarCapability;

    fn check(
        &self,
        text: &str,
        language: &str,
        config: &GrammarProofreadingConfig,
    ) -> Result<Vec<ProofreadingFinding>, String>;
}

/// LanguageTool accessed through a locally running, author-managed server.
/// The adapter intentionally rejects non-loopback URLs so manuscript text is
/// never sent to a public proofreading service.
#[derive(Clone, Debug)]
pub struct LanguageToolGrammarProvider {
    check_url: reqwest::Url,
    client: reqwest::blocking::Client,
}

impl LanguageToolGrammarProvider {
    pub fn new(endpoint: &str) -> Result<Self, String> {
        let mut url = reqwest::Url::parse(endpoint)
            .map_err(|error| format!("invalid LanguageTool endpoint: {error}"))?;
        let loopback = matches!(
            url.host_str(),
            Some("localhost" | "127.0.0.1" | "[::1]" | "::1")
        );
        if url.scheme() != "http" || !loopback || url.port().is_none_or(|port| port == 0) {
            return Err(
                "LanguageTool must use an explicit HTTP loopback endpoint such as http://127.0.0.1:8081".into(),
            );
        }
        let path = url.path().trim_end_matches('/');
        let check_path = match path {
            "" | "/" => "/v2/check",
            "/v2" => "/v2/check",
            "/v2/check" => "/v2/check",
            _ => return Err("LanguageTool endpoint path must be empty, /v2, or /v2/check".into()),
        };
        url.set_path(check_path);
        url.set_query(None);
        url.set_fragment(None);
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .build()
            .map_err(|error| format!("could not initialise LanguageTool client: {error}"))?;
        Ok(Self {
            check_url: url,
            client,
        })
    }
}

#[derive(serde::Deserialize)]
struct LanguageToolResponse {
    #[serde(default)]
    matches: Vec<LanguageToolMatch>,
}

#[derive(serde::Deserialize)]
struct LanguageToolMatch {
    offset: usize,
    length: usize,
    message: String,
    #[serde(default)]
    replacements: Vec<LanguageToolReplacement>,
    #[serde(default)]
    rule: LanguageToolRule,
}

#[derive(Default, serde::Deserialize)]
struct LanguageToolRule {
    #[serde(default)]
    id: String,
    #[serde(default, rename = "issueType")]
    issue_type: String,
    #[serde(default)]
    category: LanguageToolCategory,
}

#[derive(Default, serde::Deserialize)]
struct LanguageToolCategory {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
}

#[derive(serde::Deserialize)]
struct LanguageToolReplacement {
    value: String,
}

fn utf16_span_to_utf8(text: &str, offset: usize, length: usize) -> Option<std::ops::Range<usize>> {
    let target_end = offset.checked_add(length)?;
    let byte_at = |target: usize| {
        let mut units = 0usize;
        for (byte, character) in text.char_indices() {
            if units == target {
                return Some(byte);
            }
            units += character.len_utf16();
        }
        (units == target).then_some(text.len())
    };
    let start = byte_at(offset)?;
    let end = byte_at(target_end)?;
    let range = start..end;
    (range.start <= range.end && range.end <= text.len()).then_some(range)
}

impl GrammarProvider for LanguageToolGrammarProvider {
    fn capability(&self) -> GrammarCapability {
        GrammarCapability {
            engine: "LanguageTool (local)",
            supported_language_tags: &[],
            language_support_is_service_defined: true,
            offline: true,
            markup_aware: false,
        }
    }

    fn check(
        &self,
        text: &str,
        language: &str,
        config: &GrammarProofreadingConfig,
    ) -> Result<Vec<ProofreadingFinding>, String> {
        let mut parameters = vec![("text", text.to_owned()), ("language", language.to_owned())];
        let enabled_rules = config
            .rule_overrides
            .iter()
            .filter_map(|(rule, enabled)| enabled.then_some(rule.as_str()))
            .collect::<Vec<_>>();
        let disabled_rules = config
            .rule_overrides
            .iter()
            .filter_map(|(rule, enabled)| (!enabled).then_some(rule.as_str()))
            .collect::<Vec<_>>();
        if !enabled_rules.is_empty() {
            parameters.push(("enabledRules", enabled_rules.join(",")));
        }
        if !disabled_rules.is_empty() {
            parameters.push(("disabledRules", disabled_rules.join(",")));
        }
        let response = self
            .client
            .post(self.check_url.clone())
            .form(&parameters)
            .send()
            .map_err(|error| format!("local LanguageTool request failed: {error}"))?;
        if response.status().is_redirection() {
            return Err("local LanguageTool redirect refused to protect manuscript privacy".into());
        }
        let response = response
            .error_for_status()
            .map_err(|error| format!("local LanguageTool returned an error: {error}"))?
            .json::<LanguageToolResponse>()
            .map_err(|error| format!("invalid local LanguageTool response: {error}"))?;
        Ok(language_tool_findings(text, response, config))
    }
}

fn language_tool_findings(
    text: &str,
    response: LanguageToolResponse,
    config: &GrammarProofreadingConfig,
) -> Vec<ProofreadingFinding> {
    let mut findings = Vec::new();
    for matched in response.matches {
        // WIDE's existing Spell Check flow owns spelling diagnostics.
        if matched.rule.category.id.eq_ignore_ascii_case("TYPOS")
            || matched.rule.issue_type.eq_ignore_ascii_case("misspelling")
            || config.rule_overrides.get(&matched.rule.id) == Some(&false)
        {
            continue;
        }
        let setting = config
            .categories
            .get(&matched.rule.category.name)
            .or_else(|| config.categories.get(&matched.rule.category.id));
        if setting.is_some_and(|setting| !setting.enabled || setting.severity == "off") {
            continue;
        }
        let Some(byte_range) = utf16_span_to_utf8(text, matched.offset, matched.length) else {
            continue;
        };
        if config.excluded_terms.iter().any(|term| {
            text.get(byte_range.clone())
                .is_some_and(|actual| actual.trim().eq_ignore_ascii_case(term.trim()))
        }) {
            continue;
        }
        let category = if matched.rule.category.name.is_empty() {
            matched.rule.category.id
        } else {
            matched.rule.category.name
        };
        findings.push(ProofreadingFinding {
            byte_range,
            category,
            severity: setting
                .map_or_else(|| "suggestion".into(), |setting| setting.severity.clone()),
            message: matched.message,
            suggestions: matched
                .replacements
                .into_iter()
                .map(|replacement| replacement.value)
                .collect(),
        });
    }
    findings.sort_by_key(|finding| (finding.byte_range.start, finding.byte_range.end));
    findings
}

/// The embedded Harper implementation used by WIDE's Grammar Check workflow.
#[derive(Clone, Copy, Debug, Default)]
pub struct HarperGrammarProvider;

impl GrammarProvider for HarperGrammarProvider {
    fn capability(&self) -> GrammarCapability {
        GrammarCapability {
            engine: "Harper",
            supported_language_tags: &["en-GB", "en-US", "en-CA", "en-AU", "en-IN"],
            language_support_is_service_defined: false,
            offline: true,
            markup_aware: true,
        }
    }

    fn check(
        &self,
        text: &str,
        language: &str,
        config: &GrammarProofreadingConfig,
    ) -> Result<Vec<ProofreadingFinding>, String> {
        harper_grammar_check_with_config(text, language, config, &[])
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalizedGrammarFinding {
    pub language: String,
    pub finding: ProofreadingFinding,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrammarCheckReport {
    pub findings: Vec<LocalizedGrammarFinding>,
    pub unsupported_languages: Vec<String>,
}

pub fn grammar_capability() -> GrammarCapability {
    HarperGrammarProvider.capability()
}

/// Run Harper's curated offline English grammar and spelling rules over Markdown.
/// The caller supplies the effective BCP 47 language tag. Unsupported languages return
/// a clear error so the UI can offer spelling-only checking instead of silently using
/// British English rules on unrelated prose.
pub fn grammar_check(text: &str, language: &str) -> Result<Vec<ProofreadingFinding>, String> {
    grammar_check_with_config(text, language, &GrammarProofreadingConfig::default())
}

pub fn grammar_check_with_config(
    text: &str,
    language: &str,
    config: &GrammarProofreadingConfig,
) -> Result<Vec<ProofreadingFinding>, String> {
    match config.provider {
        GrammarProviderKind::Harper => HarperGrammarProvider.check(text, language, config),
        GrammarProviderKind::LanguageTool => {
            LanguageToolGrammarProvider::new(&config.language_tool_endpoint)?
                .check(text, language, config)
        }
    }
}

/// Check with optional custom Weirpacks. Each pack is parsed and compiled by
/// Harper, then its embedded rule tests must pass before its rules are used.
/// Packs are supplied as bytes so callers can enforce their own project/global
/// path and symlink policy before loading them.
pub fn grammar_check_with_weirpacks(
    text: &str,
    language: &str,
    config: &GrammarProofreadingConfig,
    weirpacks: &[&[u8]],
) -> Result<Vec<ProofreadingFinding>, String> {
    harper_grammar_check_with_config(text, language, config, weirpacks)
}

fn harper_grammar_check_with_config(
    text: &str,
    language: &str,
    config: &GrammarProofreadingConfig,
    weirpacks: &[&[u8]],
) -> Result<Vec<ProofreadingFinding>, String> {
    validate_grammar_config(config)?;
    let dialect = Dialect::try_from_bcp47(language).ok_or_else(|| {
        format!(
            "offline grammar checking does not support {language}; supported dialects: en-GB, en-US, en-CA, en-AU, en-IN"
        )
    })?;
    let document = Document::new_markdown_curated(text, MarkdownOptions::default());
    let mut group = LintGroup::new_curated(FstDictionary::curated(), dialect);
    for bytes in weirpacks {
        let pack = Weirpack::from_bytes(bytes)
            .map_err(|error| format!("invalid Harper Weirpack: {error}"))?;
        let failures = pack
            .run_tests()
            .map_err(|error| format!("could not validate Harper Weirpack rules: {error}"))?;
        if !failures.is_empty() {
            return Err(format!(
                "Harper Weirpack '{}' has failing embedded rule tests",
                pack.manifest.version().unwrap_or("unknown version")
            ));
        }
        let custom = pack
            .to_lint_group()
            .map_err(|error| format!("could not compile Harper Weirpack rules: {error}"))?;
        let collisions = custom
            .iter_keys()
            .filter(|name| group.contains_key(name))
            .collect::<Vec<_>>();
        if !collisions.is_empty() {
            return Err(format!(
                "Harper Weirpack rule name conflicts with an existing rule: {}",
                collisions.join(", ")
            ));
        }
        group.merge_from(custom);
    }
    let available_rules = group
        .iter_keys()
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    for (rule, enabled) in &config.rule_overrides {
        if !available_rules.contains(rule) {
            return Err(format!("unknown grammar rule: {rule}"));
        }
        group.config.set_rule_enabled(rule, *enabled);
    }
    let mut findings = group
        .lint(&document)
        .into_iter()
        .map(|lint| map_harper_finding(text, lint))
        .collect::<Result<Vec<_>, _>>()?;
    findings.retain_mut(|finding| {
        let Some(setting) = config.categories.get(&finding.category) else {
            return false;
        };
        if !setting.enabled || setting.severity == "off" {
            return false;
        }
        let matched = &text[finding.byte_range.clone()];
        if config
            .excluded_terms
            .iter()
            .any(|term| term.eq_ignore_ascii_case(matched.trim()))
        {
            return false;
        }
        finding.severity = setting.severity.clone();
        true
    });
    findings.sort_by_key(|finding| (finding.byte_range.start, finding.byte_range.end));
    Ok(findings)
}

fn validate_grammar_config(config: &GrammarProofreadingConfig) -> Result<(), String> {
    for (category, setting) in &config.categories {
        if !harper_category_names().contains(&category.as_str()) {
            return Err(format!("unknown grammar category: {category}"));
        }
        if !matches!(
            setting.severity.as_str(),
            "off" | "error" | "warning" | "information" | "suggestion"
        ) {
            return Err(format!("invalid grammar severity in category {category}"));
        }
    }
    if config
        .excluded_terms
        .iter()
        .any(|term| term.trim().is_empty())
    {
        return Err("grammar excluded terms cannot be empty".into());
    }
    if config
        .rule_overrides
        .keys()
        .any(|rule| rule.trim().is_empty())
    {
        return Err("grammar rule names cannot be empty".into());
    }
    if config.provider == GrammarProviderKind::LanguageTool {
        LanguageToolGrammarProvider::new(&config.language_tool_endpoint)?;
    }
    Ok(())
}

/// Check the untagged parts of a document using its effective language and check each
/// explicit language override independently. Unsupported overrides are returned for a
/// spelling-only fallback; they are never checked using the base language by mistake.
pub fn grammar_check_with_passage_languages(
    text: &str,
    base_language: &str,
    overrides: &[(std::ops::Range<usize>, String)],
) -> Result<GrammarCheckReport, String> {
    grammar_check_with_passage_languages_and_config(
        text,
        base_language,
        overrides,
        &GrammarProofreadingConfig::default(),
    )
}

pub fn grammar_check_with_passage_languages_and_config(
    text: &str,
    base_language: &str,
    overrides: &[(std::ops::Range<usize>, String)],
    config: &GrammarProofreadingConfig,
) -> Result<GrammarCheckReport, String> {
    validate_grammar_config(config)?;
    let mut overrides = overrides.to_vec();
    overrides.sort_by_key(|(range, _)| (range.start, range.end));
    let mut previous_end = 0;
    for (range, _) in &overrides {
        if range.start >= range.end
            || range.end > text.len()
            || !text.is_char_boundary(range.start)
            || !text.is_char_boundary(range.end)
            || range.start < previous_end
        {
            return Err(
                "passage language ranges must be valid, non-overlapping UTF-8 spans".into(),
            );
        }
        previous_end = range.end;
    }

    let mut report = GrammarCheckReport {
        findings: Vec::new(),
        unsupported_languages: Vec::new(),
    };
    let mut run_segment = |range: std::ops::Range<usize>, language: &str| {
        if range.is_empty() {
            return;
        }
        match grammar_check_with_config(&text[range.clone()], language, config) {
            Ok(findings) => report
                .findings
                .extend(findings.into_iter().map(|mut finding| {
                    finding.byte_range.start += range.start;
                    finding.byte_range.end += range.start;
                    LocalizedGrammarFinding {
                        language: language.to_owned(),
                        finding,
                    }
                })),
            Err(_) => {
                report.unsupported_languages.push(language.to_owned());
            }
        }
    };

    let mut cursor = 0;
    for (range, language) in overrides {
        run_segment(cursor..range.start, base_language);
        run_segment(range.clone(), &language);
        cursor = range.end;
    }
    run_segment(cursor..text.len(), base_language);
    report.findings.sort_by_key(|localized| {
        (
            localized.finding.byte_range.start,
            localized.finding.byte_range.end,
        )
    });
    report.unsupported_languages.sort();
    report.unsupported_languages.dedup();
    Ok(report)
}

fn map_harper_finding(text: &str, lint: Lint) -> Result<ProofreadingFinding, String> {
    let char_to_byte = text
        .char_indices()
        .map(|(byte, _)| byte)
        .chain(std::iter::once(text.len()))
        .collect::<Vec<_>>();
    let start = *char_to_byte
        .get(lint.span.start)
        .ok_or_else(|| "grammar engine returned an invalid character offset".to_owned())?;
    let end = *char_to_byte
        .get(lint.span.end)
        .ok_or_else(|| "grammar engine returned an invalid character range".to_owned())?;
    if start > end {
        return Err("grammar engine returned a reversed character range".into());
    }
    let original = &text[start..end];
    let suggestions = lint
        .suggestions
        .into_iter()
        .map(|suggestion| match suggestion {
            Suggestion::ReplaceWith(chars) => chars.into_iter().collect(),
            Suggestion::InsertAfter(chars) => {
                let mut value = original.to_owned();
                value.extend(chars);
                value
            }
            Suggestion::Remove => String::new(),
        })
        .collect();
    Ok(ProofreadingFinding {
        byte_range: start..end,
        category: lint.lint_kind.to_string(),
        severity: "suggestion".into(),
        message: lint.message,
        suggestions,
    })
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TypographySuggestion {
    pub byte_range: std::ops::Range<usize>,
    pub original: String,
    pub replacement: String,
    pub message: String,
}

/// Return optional, non-mutating typography suggestions for a document language.
/// Suggestions are byte-mapped to the original UTF-8 text and require explicit author action.
pub fn typography_suggestions(text: &str, language: &str) -> Vec<TypographySuggestion> {
    let primary = language
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let mut suggestions = Vec::new();

    if primary == "fr" {
        let chars = text.char_indices().collect::<Vec<_>>();
        for pair in chars.windows(2) {
            let (space_start, space) = pair[0];
            let (punctuation_start, punctuation) = pair[1];
            if matches!(space, ' ' | '\u{00a0}')
                && matches!(punctuation, ';' | ':' | '!' | '?')
                && space_start > 0
                && !text[..space_start]
                    .chars()
                    .next_back()
                    .is_some_and(char::is_whitespace)
            {
                let end = punctuation_start + punctuation.len_utf8();
                suggestions.push(TypographySuggestion {
                    byte_range: space_start..end,
                    original: text[space_start..end].to_owned(),
                    replacement: format!("\u{202f}{punctuation}"),
                    message: "French typography convention: use a narrow no-break space before this punctuation".into(),
                });
            }
        }
        let quote_offsets = text
            .char_indices()
            .filter_map(|(offset, character)| (character == '"').then_some(offset))
            .collect::<Vec<_>>();
        for pair in quote_offsets.as_chunks::<2>().0 {
            for (offset, replacement) in [(pair[0], "«\u{202f}"), (pair[1], "\u{202f}»")] {
                suggestions.push(TypographySuggestion {
                    byte_range: offset..offset + 1,
                    original: "\"".into(),
                    replacement: replacement.into(),
                    message: "French quotation style suggestion".into(),
                });
            }
        }
    } else if primary == "it" {
        let chars = text.char_indices().collect::<Vec<_>>();
        for (index, (offset, character)) in chars.iter().copied().enumerate() {
            if character == '\''
                && index > 0
                && index + 1 < chars.len()
                && chars[index - 1].1.is_alphabetic()
                && chars[index + 1].1.is_alphabetic()
            {
                suggestions.push(TypographySuggestion {
                    byte_range: offset..offset + character.len_utf8(),
                    original: "'".into(),
                    replacement: "’".into(),
                    message: "Italian typographic apostrophe suggestion".into(),
                });
            }
        }
        let quote_offsets = text
            .char_indices()
            .filter_map(|(offset, character)| (character == '"').then_some(offset))
            .collect::<Vec<_>>();
        for pair in quote_offsets.as_chunks::<2>().0 {
            for (offset, replacement) in [(pair[0], "“"), (pair[1], "”")] {
                suggestions.push(TypographySuggestion {
                    byte_range: offset..offset + 1,
                    original: "\"".into(),
                    replacement: replacement.into(),
                    message: "Italian quotation style suggestion".into(),
                });
            }
        }
    }
    suggestions.sort_by_key(|suggestion| (suggestion.byte_range.start, suggestion.byte_range.end));
    suggestions
}

#[cfg(test)]
mod proofread_tests {
    use super::{
        GrammarCategorySetting, GrammarProofreadingConfig, GrammarProvider, HarperGrammarProvider,
        LanguageToolGrammarProvider, ProofreadingConfig, ProofreadingPreset, ProofreadingRule,
        grammar_capability, grammar_check, grammar_check_with_config,
        grammar_check_with_passage_languages, grammar_check_with_weirpacks, harper_rule_names,
        proofread, proofread_with_config, typography_suggestions,
    };

    #[test]
    fn mechanical_findings_are_unicode_byte_mapped_and_non_mutating() {
        let text = "Élodie said said  hello !";
        let findings = proofread(text);
        assert_eq!(
            findings
                .iter()
                .map(|finding| finding.category.as_str())
                .collect::<Vec<_>>(),
            ["repeated-word", "double-space", "space-before-punctuation"]
        );
        for finding in findings {
            assert!(text.get(finding.byte_range).is_some());
        }
        assert_eq!(text, "Élodie said said  hello !");
    }

    #[test]
    fn configurable_regex_rules_round_trip_validate_and_report_utf8_offsets() {
        let mut config = ProofreadingConfig::default();
        config.rules.push(ProofreadingRule {
            id: "passive-voice-hint".into(),
            enabled: true,
            kind: "regex".into(),
            pattern: Some(r"\bwas\s+\w+ed\b".into()),
            severity: "warning".into(),
            message: "Review possible passive voice".into(),
        });
        let serialized = config.to_toml().unwrap();
        let parsed = ProofreadingConfig::from_toml(&serialized).unwrap();
        let text = "Élodie was followed.";
        let finding = proofread_with_config(text, &parsed)
            .unwrap()
            .into_iter()
            .find(|finding| finding.category == "passive-voice-hint")
            .unwrap();
        assert_eq!(&text[finding.byte_range.clone()], "was followed");
        assert_eq!(finding.severity, "warning");
        assert!(ProofreadingConfig::from_toml("version=1\n[[rules]]\nid='x'\nenabled=true\nkind='regex'\npattern='['\nseverity='warning'\nmessage='bad'").is_err());
    }

    #[test]
    fn diagnostic_presets_are_named_deterministic_and_keep_custom_rules_editable() {
        let drafting = ProofreadingConfig::preset(ProofreadingPreset::Drafting);
        let copyedit = ProofreadingConfig::preset(ProofreadingPreset::Copyedit);
        let publication = ProofreadingConfig::preset(ProofreadingPreset::Publication);
        assert_eq!(drafting.rules[0].severity, "warning");
        assert_eq!(drafting.rules[1].severity, "information");
        assert!(copyedit.rules.iter().all(|rule| rule.severity == "warning"));
        assert_eq!(publication.rules[0].severity, "error");
        assert_eq!(publication.rules[1].severity, "warning");
        let quiet = ProofreadingConfig::preset(ProofreadingPreset::Quiet);
        assert!(quiet.rules.iter().all(|rule| rule.severity == "off"));
        assert!(
            proofread_with_config("word word", &quiet)
                .unwrap()
                .is_empty()
        );
        let mut info_alias = drafting.clone();
        info_alias.rules[0].severity = "info".into();
        assert_eq!(
            proofread_with_config("word word", &info_alias).unwrap()[0].severity,
            "information"
        );
        assert_eq!(
            ProofreadingPreset::parse("standard"),
            Some(ProofreadingPreset::Drafting)
        );
        assert_eq!(
            ProofreadingPreset::parse("copyedit").unwrap().name(),
            "copyedit"
        );
        assert!(ProofreadingPreset::parse("unknown").is_none());
        for config in [drafting, copyedit, publication, quiet] {
            assert_eq!(
                ProofreadingConfig::from_toml(&config.to_toml().unwrap()).unwrap(),
                config
            );
        }
    }

    #[test]
    fn embedded_grammar_checker_is_offline_and_advertises_supported_dialects() {
        let capability = grammar_capability();
        assert_eq!(capability.engine, "Harper");
        assert!(capability.offline);
        assert!(capability.markup_aware);
        assert!(capability.supported_language_tags.contains(&"en-GB"));
        assert!(capability.supported_language_tags.contains(&"en-US"));
        assert!(grammar_check("Colour and organise the centre.", "en-GB").is_ok());
        assert!(grammar_check("Bonjour tout le monde.", "fr-FR").is_err());
        assert!(!GrammarProofreadingConfig::default().categories["Spelling"].enabled);
    }

    #[test]
    fn grammar_check_maps_unicode_markdown_spans_to_utf8_bytes() {
        let text = "Élodie said, \"They is ready.\"";
        let findings = grammar_check(text, "en-GB").unwrap();
        let finding = findings
            .iter()
            .find(|finding| finding.category == "Agreement")
            .expect("grammar issue after multibyte text");
        assert!(text.is_char_boundary(finding.byte_range.start));
        assert!(text.is_char_boundary(finding.byte_range.end));
        assert!(!finding.suggestions.is_empty());
        assert!(text[finding.byte_range.clone()].contains("is"));
    }

    #[test]
    fn grammar_check_respects_markdown_code_regions() {
        let findings =
            grammar_check("They is ready.\n\n```text\nThey is ready.\n```\n", "en-GB").unwrap();
        let text = "They is ready.\n\n```text\nThey is ready.\n```\n";
        let code_start = text.find("```").unwrap();
        assert!(
            findings
                .iter()
                .all(|finding| finding.byte_range.end <= code_start),
            "code block should not be linted: {findings:?}"
        );
    }

    #[test]
    fn grammar_configuration_filters_categories_exclusions_and_sets_severity() {
        let text = "They is ready.";
        let mut config = GrammarProofreadingConfig::default();
        let agreement = config.categories.get_mut("Agreement").unwrap();
        agreement.severity = "warning".into();
        let findings = grammar_check_with_config(text, "en-GB", &config).unwrap();
        assert!(
            findings
                .iter()
                .any(|finding| finding.category == "Agreement" && finding.severity == "warning")
        );

        config.categories.get_mut("Agreement").unwrap().enabled = false;
        assert!(
            grammar_check_with_config(text, "en-GB", &config)
                .unwrap()
                .iter()
                .all(|finding| finding.category != "Agreement")
        );

        config.categories.get_mut("Agreement").unwrap().enabled = true;
        config.excluded_terms.insert("They is".into());
        assert!(
            grammar_check_with_config(text, "en-GB", &config)
                .unwrap()
                .iter()
                .all(|finding| &text[finding.byte_range.clone()] != "They is")
        );
        config.categories.insert(
            "Unknown".into(),
            GrammarCategorySetting {
                enabled: true,
                severity: "warning".into(),
            },
        );
        assert!(grammar_check_with_config(text, "en-GB", &config).is_err());
    }

    #[test]
    fn individual_harper_rule_overrides_validate_rule_ids_and_disable_all_lints() {
        let mut config = GrammarProofreadingConfig::default();
        for name in harper_rule_names() {
            config.rule_overrides.insert(name, false);
        }
        assert!(
            grammar_check_with_config("They is ready.", "en-GB", &config)
                .unwrap()
                .is_empty()
        );
        config
            .rule_overrides
            .insert("not-a-harper-rule".into(), false);
        assert!(
            grammar_check_with_config("They is ready.", "en-GB", &config)
                .unwrap_err()
                .contains("unknown grammar rule")
        );
    }

    #[test]
    fn grammar_provider_boundary_exposes_harper_capability_and_same_findings() {
        let provider = HarperGrammarProvider;
        let config = GrammarProofreadingConfig::default();
        let text = "Élodie said, they is ready.";
        assert_eq!(provider.capability(), grammar_capability());
        assert_eq!(
            provider.check(text, "en-GB", &config).unwrap(),
            grammar_check_with_config(text, "en-GB", &config).unwrap()
        );
        assert_eq!(provider.capability().engine, "Harper");
        assert!(provider.capability().offline);
    }

    #[test]
    fn local_languagetool_maps_utf16_spans_and_drops_duplicate_spelling_findings() {
        let text = "😀 é They is wrong.";
        let config = GrammarProofreadingConfig::default();
        let response = serde_json::from_str::<super::LanguageToolResponse>(
            r#"{"matches":[{"offset":5,"length":7,"message":"Agreement","replacements":[{"value":"They are"}],"rule":{"id":"TEST_AGREEMENT","issueType":"grammar","category":{"id":"GRAMMAR","name":"Grammar"}}},{"offset":13,"length":5,"message":"Spelling","replacements":[{"value":"word"}],"rule":{"id":"MORFOLOGIK_RULE_EN_GB","issueType":"misspelling","category":{"id":"TYPOS","name":"Possible Typo"}}}]}"#,
        )
        .unwrap();
        let findings = super::language_tool_findings(text, response, &config);

        assert_eq!(
            findings.len(),
            1,
            "spelling remains in the Spell Check workflow"
        );
        assert_eq!(text.get(findings[0].byte_range.clone()), Some("They is"));
        assert_eq!(findings[0].suggestions, ["They are"]);
        assert_eq!(findings[0].category, "Grammar");
    }

    #[test]
    fn local_languagetool_provider_rejects_non_loopback_servers() {
        assert!(LanguageToolGrammarProvider::new("https://api.languagetool.org").is_err());
        assert!(LanguageToolGrammarProvider::new("http://example.com:8081").is_err());
        assert!(LanguageToolGrammarProvider::new("http://127.0.0.1:8081").is_ok());
    }

    #[test]
    fn local_languagetool_provider_sends_enabled_and_disabled_rule_overrides() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut chunk = [0_u8; 1024];
            let header_end = loop {
                let count = stream.read(&mut chunk).unwrap();
                assert!(count > 0, "client closed before sending the request");
                request.extend_from_slice(&chunk[..count]);
                if let Some(index) = request.windows(4).position(|window| window == b"\r\n\r\n") {
                    break index + 4;
                }
            };
            let headers = String::from_utf8_lossy(&request[..header_end]);
            let content_length = headers
                .lines()
                .find_map(|line| {
                    line.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .and_then(|value| value.trim().parse::<usize>().ok())
                })
                .unwrap();
            while request.len() < header_end + content_length {
                let count = stream.read(&mut chunk).unwrap();
                assert!(
                    count > 0,
                    "client closed before sending the full request body"
                );
                request.extend_from_slice(&chunk[..count]);
            }
            let body = String::from_utf8_lossy(&request[header_end..header_end + content_length]);
            let response = r#"{"matches":[]}"#;
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                response.len(),
                response
            )
            .unwrap();
            body.into_owned()
        });

        let provider = LanguageToolGrammarProvider::new(&format!("http://{address}")).unwrap();
        let mut config = GrammarProofreadingConfig::default();
        config
            .rule_overrides
            .insert("ALWAYS_ENABLE_TEST_RULE".into(), true);
        config
            .rule_overrides
            .insert("ALWAYS_DISABLE_TEST_RULE".into(), false);
        provider
            .check("A synthetic sentence.", "en-GB", &config)
            .unwrap();
        let body = server.join().unwrap();
        assert!(
            body.contains("enabledRules=ALWAYS_ENABLE_TEST_RULE"),
            "{body}"
        );
        assert!(
            body.contains("disabledRules=ALWAYS_DISABLE_TEST_RULE"),
            "{body}"
        );
        assert!(body.contains("language=en-GB"), "{body}");
    }

    #[test]
    fn local_languagetool_redirect_does_not_forward_manuscript_to_another_endpoint() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let destination = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        destination.set_nonblocking(true).unwrap();
        let destination_url = format!("http://{}", destination.local_addr().unwrap());
        let redirector = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let redirect_address = redirector.local_addr().unwrap();
        let redirect_server = std::thread::spawn(move || {
            let (mut stream, _) = redirector.accept().unwrap();
            let mut request = Vec::new();
            let mut chunk = [0u8; 1024];
            loop {
                let count = stream.read(&mut chunk).unwrap();
                assert!(count > 0);
                request.extend_from_slice(&chunk[..count]);
                if request.windows(4).any(|window| window == b"\r\n\r\n") {
                    break;
                }
            }
            assert!(String::from_utf8_lossy(&request).contains("SENTINEL+PRIVATE+MANUSCRIPT"));
            write!(
                stream,
                "HTTP/1.1 302 Found\r\nLocation: {destination_url}/collect\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
        });

        let provider =
            LanguageToolGrammarProvider::new(&format!("http://{redirect_address}")).unwrap();
        let result = provider.check(
            "SENTINEL PRIVATE MANUSCRIPT",
            "en-GB",
            &GrammarProofreadingConfig::default(),
        );
        assert!(result.unwrap_err().contains("redirect refused"));
        redirect_server.join().unwrap();
        assert!(
            matches!(destination.accept(), Err(error) if error.kind() == std::io::ErrorKind::WouldBlock)
        );
    }

    #[test]
    fn harper_comparison_covers_synthetic_british_fiction_and_nonfiction() {
        let config = GrammarProofreadingConfig::default();
        let samples = [
            (
                "fiction",
                "Élodie crossed the harbour. They is ready, she thought. 'I ain't going nowhere,' Tom said. The dialogue is intentionally colloquial.",
            ),
            (
                "nonfiction",
                "This guide explains how the coastal garden conserves water. The example sentence 'They is ready' shows subject-verb disagreement. The centre bed uses native plants.",
            ),
        ];
        for (kind, text) in samples {
            let harper = grammar_check_with_config(text, "en-GB", &config).unwrap();
            let mechanical = proofread(text);
            assert!(
                harper.iter().any(|finding| finding.category == "Agreement"),
                "Harper should identify the deliberately seeded agreement issue in {kind}: {harper:?}"
            );
            assert!(
                mechanical.is_empty(),
                "legacy mechanical rules should not be misrepresented as grammar checks: {mechanical:?}"
            );
            assert!(
                harper.iter().all(|finding| finding.category != "Spelling"),
                "dedicated WIDE Spell Check owns spelling findings: {harper:?}"
            );
            if kind == "fiction" {
                let dialogue = text.find("I ain't going nowhere").unwrap()
                    ..text.find("I ain't going nowhere").unwrap() + "I ain't going nowhere".len();
                assert!(
                    harper.iter().all(|finding| {
                        finding.byte_range.end <= dialogue.start
                            || finding.byte_range.start >= dialogue.end
                    }),
                    "intentional dialect dialogue should not be flagged: {harper:?}"
                );
            }
        }
    }

    #[test]
    fn validated_weirpack_rules_join_the_same_revision_safe_finding_model() {
        use harper_core::weirpack::{Weirpack, WeirpackManifest};

        let mut manifest = WeirpackManifest::new();
        manifest.set_author("WIDE synthetic regression");
        manifest.set_version("1.0.0");
        manifest.set_description("Synthetic style rule");
        manifest.set_license("MIT");
        let mut pack = Weirpack::new(manifest);
        pack.add_rule(
            "PreferUse",
            "expr main utilize\nlet message \"Prefer use.\"\nlet description \"Prefer the plain verb.\"\nlet kind \"Style\"\nlet becomes \"use\"\ntest \"We utilize tools.\" \"We use tools.\"",
        );
        let bytes = pack.to_bytes().unwrap();
        let mut config = GrammarProofreadingConfig::default();
        config.categories.get_mut("Style").unwrap().enabled = true;
        let findings =
            grammar_check_with_weirpacks("We utilize tools.", "en-GB", &config, &[&bytes]).unwrap();
        assert!(findings.iter().any(|finding| {
            finding.category == "Style"
                && finding.message == "Prefer use."
                && finding
                    .suggestions
                    .iter()
                    .any(|suggestion| suggestion == "use")
                && &"We utilize tools."[finding.byte_range.clone()] == "utilize"
        }));
        assert!(grammar_check_with_weirpacks("text", "en-GB", &config, &[b"not a zip"]).is_err());
    }

    #[test]
    #[ignore = "manual performance comparison; run with --ignored --nocapture"]
    fn grammar_provider_benchmark_synthetic_fiction_and_nonfiction() {
        use std::time::Instant;

        let samples = [
            (
                "fiction",
                "Élodie walked through the harbour as the rain softened. They is ready, she thought. In dialogue, Tom muttered, 'I ain't going nowhere.' The scene kept its deliberate fragments. Colour gathered on the wet stone.",
            ),
            (
                "nonfiction",
                "This field guide explains how coastal gardens conserve water. The example sentence 'They is ready' demonstrates subject-verb disagreement. The centre bed uses native plants. A second paragraph describes soil preparation, drainage, and seasonal maintenance for readers who are new to the method.",
            ),
        ];
        for (kind, sample) in samples {
            let sample_words = sample.split_whitespace().count();
            for target_words in [500usize, 5_000, 80_000] {
                let mut text = String::new();
                for _ in 0..target_words.div_ceil(sample_words) {
                    text.push_str(sample);
                    text.push_str("\n\n");
                }
                let started = Instant::now();
                let grammar = grammar_check(&text, "en-GB").unwrap();
                let grammar_elapsed = started.elapsed();
                let started = Instant::now();
                let mechanical = proofread(&text);
                let mechanical_elapsed = started.elapsed();
                eprintln!(
                    "sample={kind} words={} harper_ms={} harper_findings={} legacy_mechanical_ms={} legacy_findings={}",
                    text.split_whitespace().count(),
                    grammar_elapsed.as_millis(),
                    grammar.len(),
                    mechanical_elapsed.as_millis(),
                    mechanical.len()
                );
            }
        }
    }

    #[test]
    fn grammar_check_uses_passage_language_overrides_and_reports_fallbacks() {
        let text = "They is ready. Bonjour.";
        let french_start = text.find("Bonjour").unwrap();
        let report = grammar_check_with_passage_languages(
            text,
            "en-GB",
            &[(french_start..text.len(), "fr-FR".into())],
        )
        .unwrap();
        assert_eq!(report.unsupported_languages, ["fr-FR"]);
        assert!(
            report
                .findings
                .iter()
                .all(|finding| finding.language == "en-GB")
        );
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.finding.category == "Agreement")
        );
        assert!(
            report
                .findings
                .iter()
                .all(|finding| finding.finding.byte_range.end <= french_start)
        );
    }

    #[test]
    fn grammar_check_rejects_overlapping_or_non_boundary_language_ranges() {
        let text = "Élodie writes.";
        assert!(
            grammar_check_with_passage_languages(
                text,
                "en-GB",
                &[(0..7, "fr-FR".into()), (6..text.len(), "en-US".into())],
            )
            .is_err()
        );
        assert!(
            grammar_check_with_passage_languages(text, "en-GB", &[(1..3, "fr-FR".into())],)
                .is_err()
        );
    }

    #[test]
    fn typography_suggestions_are_language_scoped_non_mutating_and_utf8_mapped() {
        let french = "Déjà vu ! \"où ?\"";
        let suggestions = typography_suggestions(french, "fr-FR");
        assert_eq!(french, "Déjà vu ! \"où ?\"");
        assert!(suggestions.iter().any(|suggestion| {
            suggestion.original == " !"
                && suggestion.replacement == "\u{202f}!"
                && suggestion.byte_range.start > 0
        }));
        assert!(
            suggestions
                .iter()
                .any(|suggestion| suggestion.replacement == "«\u{202f}")
        );
        assert!(
            suggestions
                .iter()
                .any(|suggestion| suggestion.replacement == "\u{202f}»")
        );

        let italian = "L'amore è \"qui\".";
        let suggestions = typography_suggestions(italian, "it-IT");
        assert!(
            suggestions.iter().any(|suggestion| {
                suggestion.original == "'" && suggestion.replacement == "’"
            })
        );
        assert!(
            suggestions
                .iter()
                .any(|suggestion| suggestion.replacement == "“")
        );
        assert!(
            suggestions
                .iter()
                .any(|suggestion| suggestion.replacement == "”")
        );
        assert!(typography_suggestions("Where?", "en-GB").is_empty());
        assert!(typography_suggestions("안녕하세요?", "ko-KR").is_empty());
    }
}

/// Deterministic mechanical checks. These are suggestions and never edit manuscript text.
pub fn proofread(text: &str) -> Vec<ProofreadingFinding> {
    proofread_with_config(text, &ProofreadingConfig::default())
        .expect("default proofreader config is valid")
}

/// Runs deterministic advisory rules without modifying source text.
pub fn proofread_with_config(
    text: &str,
    config: &ProofreadingConfig,
) -> Result<Vec<ProofreadingFinding>, String> {
    config.validate()?;
    let mut findings = Vec::new();
    for rule in config
        .rules
        .iter()
        .filter(|rule| rule.enabled && rule.severity != "off")
    {
        match rule.kind.as_str() {
            "repeated-word" => {
                let words = text.unicode_word_indices().collect::<Vec<_>>();
                for pair in words.windows(2) {
                    let (a_start, a) = pair[0];
                    let (b_start, b) = pair[1];
                    let between = &text[a_start + a.len()..b_start];
                    if !between.is_empty()
                        && between.chars().all(char::is_whitespace)
                        && a.eq_ignore_ascii_case(b)
                    {
                        findings.push(finding(
                            rule,
                            b_start..b_start + b.len(),
                            format!("{}: {b}", rule.message),
                        ));
                    }
                }
            }
            "double-space" => {
                for (offset, _) in text.match_indices("  ") {
                    findings.push(finding(rule, offset..offset + 2, rule.message.clone()));
                }
            }
            "space-before-punctuation" => {
                let chars = text.char_indices().collect::<Vec<_>>();
                for pair in chars.windows(2) {
                    let (offset, ch) = pair[0];
                    let (next_offset, next) = pair[1];
                    if ch == ' ' && matches!(next, ',' | '.' | ';' | ':' | '!' | '?') {
                        findings.push(finding(
                            rule,
                            offset..next_offset + next.len_utf8(),
                            format!("{}: {next}", rule.message),
                        ));
                    }
                }
            }
            "regex" => {
                let regex =
                    regex::Regex::new(rule.pattern.as_deref().expect("validated regex rule"))
                        .map_err(|error| error.to_string())?;
                for matched in regex.find_iter(text) {
                    findings.push(finding(
                        rule,
                        matched.start()..matched.end(),
                        format!("{}: {}", rule.message, matched.as_str()),
                    ));
                }
            }
            _ => unreachable!("validated rule kind"),
        }
    }
    findings.sort_by_key(|finding| (finding.byte_range.start, finding.category.clone()));
    Ok(findings)
}

fn finding(
    rule: &ProofreadingRule,
    byte_range: std::ops::Range<usize>,
    message: String,
) -> ProofreadingFinding {
    ProofreadingFinding {
        byte_range,
        category: rule.id.clone(),
        severity: if rule.severity == "info" {
            "information".into()
        } else {
            rule.severity.clone()
        },
        message,
        suggestions: Vec::new(),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CharacterOnScene {
    pub id: String,
    pub name: String,
    pub role: ParticipationRole,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlotlineOnScene {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoryEntityOnScene {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct SceneAnalysisInput {
    pub scene_id: String,
    pub title: String,
    pub chapter_id: Option<String>,
    /// Structural ancestors from the Book's immediate children through the
    /// Scene's direct containing Section/Chapter, in manuscript order.
    pub structural_path: Vec<String>,
    pub actual_words: u32,
    pub target_words: Option<u64>,
    pub start_time: story_core::StoryTime,
    pub end_time: story_core::StoryTime,
    pub start_boundary: story_core::IntervalBoundary,
    pub end_boundary: story_core::IntervalBoundary,
    pub characters: Vec<CharacterOnScene>,
    pub plotlines: Vec<PlotlineOnScene>,
    pub locations: Vec<StoryEntityOnScene>,
    pub events: Vec<StoryEntityOnScene>,
}

fn scene_interval(scene: &SceneAnalysisInput) -> story_core::StoryInterval {
    story_core::StoryInterval {
        start: scene.start_time,
        end: scene.end_time,
        start_boundary: scene.start_boundary,
        end_boundary: scene.end_boundary,
    }
}

fn interval_point(
    time: story_core::StoryTime,
    boundary: story_core::IntervalBoundary,
) -> story_core::StoryInterval {
    story_core::StoryInterval {
        start: time,
        end: time,
        start_boundary: boundary,
        end_boundary: boundary,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeatmapRow {
    pub scene_id: String,
    pub scene_title: String,
    pub chapter_id: Option<String>,
    /// Character IDs present in this scene; role is retained for POV distinction.
    pub participants: Vec<(String, String, ParticipationRole)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CharacterInteraction {
    pub first_character: String,
    pub second_character: String,
    pub shared_scenes: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlotlineGap {
    pub plotline_id: String,
    pub plotline_name: String,
    pub from_scene_id: String,
    pub to_scene_id: String,
    pub intervening_scenes: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChronologyFinding {
    pub first_scene_id: String,
    pub second_scene_id: String,
    pub comparison: TimeOrdering,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CharacterChronologyStatus {
    DefiniteOverlap,
    PossibleOverlap,
    Unverified,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CharacterChronologyFinding {
    pub first_scene_id: String,
    pub second_scene_id: String,
    pub shared_character_ids: Vec<String>,
    pub status: CharacterChronologyStatus,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BudgetPreview {
    pub target_words: u64,
    pub fixed_words: u64,
    pub unallocated_words: u64,
    pub suggested_scene_targets: BTreeMap<String, u64>,
}

/// Explicit, read-only coverage expectations for story-planning reviews.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoverageRequirement {
    pub id: String,
    pub label: String,
    pub entity_id: String,
    pub dimension: CoverageDimension,
    pub minimum_scenes: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoverageDimension {
    Character,
    Plotline,
    Pov,
    Location,
    Event,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CoverageResult {
    pub requirement_id: String,
    pub label: String,
    pub matching_scene_ids: Vec<String>,
    pub minimum_scenes: usize,
    pub coverage_met: bool,
}

/// Evaluate author-defined coverage requirements without changing the manuscript.
pub fn evaluate_coverage(
    scenes: &[SceneAnalysisInput],
    requirements: &[CoverageRequirement],
) -> Vec<CoverageResult> {
    requirements
        .iter()
        .map(|requirement| {
            let matching = scenes
                .iter()
                .filter(|scene| match requirement.dimension {
                    CoverageDimension::Character => scene.characters.iter().any(|item| {
                        item.id == requirement.entity_id
                            && item.role != ParticipationRole::Mentioned
                    }),
                    CoverageDimension::Plotline => scene
                        .plotlines
                        .iter()
                        .any(|item| item.id == requirement.entity_id),
                    CoverageDimension::Pov => scene.characters.iter().any(|item| {
                        item.id == requirement.entity_id && item.role == ParticipationRole::Pov
                    }),
                    CoverageDimension::Location => scene
                        .locations
                        .iter()
                        .any(|item| item.id == requirement.entity_id),
                    CoverageDimension::Event => scene
                        .events
                        .iter()
                        .any(|item| item.id == requirement.entity_id),
                })
                .map(|scene| scene.scene_id.clone())
                .collect::<BTreeSet<_>>();
            CoverageResult {
                requirement_id: requirement.id.clone(),
                label: requirement.label.clone(),
                matching_scene_ids: matching.iter().cloned().collect(),
                minimum_scenes: requirement.minimum_scenes,
                coverage_met: matching.len() >= requirement.minimum_scenes,
            }
        })
        .collect()
}

/// A saved-query assertion is a declarative expectation over the current result set.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AssertionResult {
    pub passed: bool,
    pub actual: usize,
    pub expectation: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum InspectionStatus {
    Pass,
    Fail,
    Unknown,
    Skip,
}

/// Deterministic author assertions never infer success from absent records.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InspectionResult {
    pub status: InspectionStatus,
    pub assertion: String,
    pub evidence: Vec<String>,
}

/// Evaluate an explicitly recorded event-order assertion. Ambiguous intervals stay unknown.
pub fn evaluate_event_precedence(
    earlier_label: &str,
    later_label: &str,
    comparison: Option<TimeOrdering>,
) -> InspectionResult {
    let status = match comparison {
        Some(TimeOrdering::Before) => InspectionStatus::Pass,
        Some(TimeOrdering::After) => InspectionStatus::Fail,
        Some(TimeOrdering::Same | TimeOrdering::Ambiguous) | None => InspectionStatus::Unknown,
    };
    let evidence = comparison
        .map(|value| vec![format!("Recorded interval comparison: {value:?}")])
        .unwrap_or_else(|| vec!["One or both events have no usable recorded story time".into()]);
    InspectionResult {
        status,
        assertion: format!("{earlier_label} precedes {later_label}"),
        evidence,
    }
}

/// Evaluate knowledge only when the author has recorded whether the character knows the fact.
pub fn evaluate_recorded_knowledge(
    character: &str,
    claim: &str,
    recorded_knows: Option<bool>,
    check_enabled: bool,
    evidence: Vec<String>,
) -> InspectionResult {
    let status = if !check_enabled {
        InspectionStatus::Skip
    } else {
        match recorded_knows {
            Some(true) => InspectionStatus::Pass,
            Some(false) => InspectionStatus::Fail,
            None => InspectionStatus::Unknown,
        }
    };
    let evidence = if evidence.is_empty() && recorded_knows.is_none() {
        vec!["No author-approved knowledge record exists; this is unknown, not a pass".into()]
    } else {
        evidence
    };
    InspectionResult {
        status,
        assertion: format!("{character} knows {claim}"),
        evidence,
    }
}

pub fn evaluate_query_assertion(
    actual: usize,
    assertion: &story_core::QueryAssertion,
) -> AssertionResult {
    let actual_u64 = u64::try_from(actual).unwrap_or(u64::MAX);
    let (passed, expectation) = match assertion {
        story_core::QueryAssertion::AtLeast(n) => (actual_u64 >= *n, format!("at least {n}")),
        story_core::QueryAssertion::AtMost(n) => (actual_u64 <= *n, format!("at most {n}")),
        story_core::QueryAssertion::Exactly(n) => (actual_u64 == *n, format!("exactly {n}")),
        story_core::QueryAssertion::NonEmpty => (actual > 0, "non-empty".into()),
        story_core::QueryAssertion::Empty => (actual == 0, "empty".into()),
    };
    AssertionResult {
        passed,
        actual,
        expectation,
    }
}

#[cfg(test)]
mod inspection_tests {
    use super::*;

    #[test]
    fn recorded_story_assertions_never_turn_missing_or_ambiguous_facts_into_passes() {
        assert_eq!(
            evaluate_event_precedence("arrival", "departure", Some(TimeOrdering::Before)).status,
            InspectionStatus::Pass
        );
        assert_eq!(
            evaluate_event_precedence("arrival", "departure", Some(TimeOrdering::After)).status,
            InspectionStatus::Fail
        );
        assert_eq!(
            evaluate_event_precedence("arrival", "departure", Some(TimeOrdering::Ambiguous)).status,
            InspectionStatus::Unknown
        );
        let missing = evaluate_recorded_knowledge("Mara", "the secret", None, true, vec![]);
        assert_eq!(missing.status, InspectionStatus::Unknown);
        assert!(missing.evidence[0].contains("unknown, not a pass"));
        assert_eq!(
            evaluate_recorded_knowledge("Mara", "the secret", None, false, vec![]).status,
            InspectionStatus::Skip
        );
    }

    #[test]
    fn coverage_and_query_assertions_are_read_only_and_report_gaps() {
        let mut scenes = vec![SceneAnalysisInput {
            scene_id: "s1".into(),
            title: "One".into(),
            chapter_id: None,
            structural_path: Vec::new(),
            actual_words: 0,
            target_words: None,
            start_time: story_core::StoryTime::unknown(),
            end_time: story_core::StoryTime::unknown(),
            start_boundary: story_core::IntervalBoundary::Inclusive,
            end_boundary: story_core::IntervalBoundary::Inclusive,
            characters: vec![],
            plotlines: vec![],
            locations: vec![],
            events: vec![],
        }];
        scenes[0].characters.push(CharacterOnScene {
            id: "c1".into(),
            name: "Ada".into(),
            role: ParticipationRole::Major,
        });
        scenes[0].characters.push(CharacterOnScene {
            id: "c-pov".into(),
            name: "POV".into(),
            role: ParticipationRole::Pov,
        });
        scenes[0].locations.push(StoryEntityOnScene {
            id: "loc".into(),
            name: "Dock".into(),
        });
        scenes[0].events.push(StoryEntityOnScene {
            id: "event".into(),
            name: "Signal".into(),
        });
        scenes[0].characters.push(CharacterOnScene {
            id: "c-mentioned".into(),
            name: "Named only".into(),
            role: ParticipationRole::Mentioned,
        });
        let requirement = CoverageRequirement {
            id: "arc-a".into(),
            label: "Arc A appears".into(),
            entity_id: "c1".into(),
            dimension: CoverageDimension::Character,
            minimum_scenes: 2,
        };
        let coverage = evaluate_coverage(&scenes, &[requirement]);
        assert_eq!(coverage[0].matching_scene_ids, ["s1"]);
        assert!(!coverage[0].coverage_met);
        let mention_only = CoverageRequirement {
            id: "mention-only".into(),
            label: "Mention is not presence".into(),
            entity_id: "c-mentioned".into(),
            dimension: CoverageDimension::Character,
            minimum_scenes: 1,
        };
        assert!(!evaluate_coverage(&scenes, &[mention_only])[0].coverage_met);
        for (dimension, entity_id) in [
            (CoverageDimension::Pov, "c-pov"),
            (CoverageDimension::Location, "loc"),
            (CoverageDimension::Event, "event"),
        ] {
            let requirement = CoverageRequirement {
                id: entity_id.into(),
                label: entity_id.into(),
                entity_id: entity_id.into(),
                dimension,
                minimum_scenes: 1,
            };
            assert!(evaluate_coverage(&scenes, &[requirement])[0].coverage_met);
        }
        assert!(evaluate_query_assertion(1, &story_core::QueryAssertion::Exactly(1)).passed);
        assert!(!evaluate_query_assertion(0, &story_core::QueryAssertion::NonEmpty).passed);
    }
}

pub fn character_heatmap(scenes: &[SceneAnalysisInput]) -> Vec<HeatmapRow> {
    scenes
        .iter()
        .map(|s| HeatmapRow {
            scene_id: s.scene_id.clone(),
            scene_title: s.title.clone(),
            chapter_id: s.chapter_id.clone(),
            participants: s
                .characters
                .iter()
                .map(|c| (c.id.clone(), c.name.clone(), c.role))
                .collect(),
        })
        .collect()
}

pub fn character_interactions(scenes: &[SceneAnalysisInput]) -> Vec<CharacterInteraction> {
    let mut counts = BTreeMap::<(String, String), u32>::new();
    for scene in scenes {
        let ids: BTreeSet<_> = scene.characters.iter().map(|c| c.id.clone()).collect();
        let ids: Vec<_> = ids.into_iter().collect();
        for (i, first) in ids.iter().enumerate() {
            for second in ids.iter().skip(i + 1) {
                *counts.entry((first.clone(), second.clone())).or_default() += 1;
            }
        }
    }
    counts
        .into_iter()
        .map(
            |((first_character, second_character), shared_scenes)| CharacterInteraction {
                first_character,
                second_character,
                shared_scenes,
            },
        )
        .collect()
}

/// Reports long gaps measured in manuscript-order scenes. The threshold is caller-controlled.
pub fn subplot_gaps(scenes: &[SceneAnalysisInput], minimum_gap: usize) -> Vec<PlotlineGap> {
    let mut occurrences = BTreeMap::<(String, String), Vec<(usize, String)>>::new();
    for (index, scene) in scenes.iter().enumerate() {
        for plotline in &scene.plotlines {
            occurrences
                .entry((plotline.id.clone(), plotline.name.clone()))
                .or_default()
                .push((index, scene.scene_id.clone()));
        }
    }
    let mut gaps = Vec::new();
    for ((plotline_id, plotline_name), entries) in occurrences {
        for pair in entries.windows(2) {
            let intervening_scenes = pair[1].0.saturating_sub(pair[0].0 + 1);
            if intervening_scenes >= minimum_gap {
                gaps.push(PlotlineGap {
                    plotline_id: plotline_id.clone(),
                    plotline_name: plotline_name.clone(),
                    from_scene_id: pair[0].1.clone(),
                    to_scene_id: pair[1].1.clone(),
                    intervening_scenes,
                });
            }
        }
    }
    gaps
}

/// Generates a preview only: existing nonzero targets are fixed, while scenes without targets
/// share the remaining project budget. Remainders go to earliest manuscript-order scenes.
pub fn preview_budget_redistribution(
    target_words: u64,
    scenes: &[SceneAnalysisInput],
) -> BudgetPreview {
    let fixed_words = scenes
        .iter()
        .filter_map(|s| s.target_words)
        .fold(0_u64, u64::saturating_add);
    let unallocated_words = target_words.saturating_sub(fixed_words);
    let eligible: Vec<_> = scenes.iter().filter(|s| s.target_words.is_none()).collect();
    let mut suggested_scene_targets = BTreeMap::new();
    if !eligible.is_empty() {
        let base = unallocated_words / eligible.len() as u64;
        let remainder = unallocated_words % eligible.len() as u64;
        for (i, scene) in eligible.iter().enumerate() {
            suggested_scene_targets.insert(
                scene.scene_id.clone(),
                base + u64::from((i as u64) < remainder),
            );
        }
    }
    BudgetPreview {
        target_words,
        fixed_words,
        unallocated_words,
        suggested_scene_targets,
    }
}

/// Returns scene pairs whose uncertain story-time intervals overlap or cannot be ordered.
/// It deliberately does not infer a contradiction from missing or ambiguous values.
pub fn chronology_ambiguities(scenes: &[SceneAnalysisInput]) -> Vec<ChronologyFinding> {
    let mut findings = Vec::new();
    for (i, a) in scenes.iter().enumerate() {
        for b in scenes.iter().skip(i + 1) {
            let a_interval = scene_interval(a);
            let b_interval = scene_interval(b);
            let definitely_apart = matches!(a_interval.compare(b_interval), TimeOrdering::Before)
                || matches!(a_interval.compare(b_interval), TimeOrdering::After);
            if !definitely_apart {
                findings.push(ChronologyFinding {
                    first_scene_id: a.scene_id.clone(),
                    second_scene_id: b.scene_id.clone(),
                    comparison: TimeOrdering::Ambiguous,
                });
            }
        }
    }
    findings
}

/// Reports same-character scene intervals that may overlap without treating uncertainty as a
/// proven conflict. Touching end/start boundaries are considered adjacent, not overlapping.
pub fn character_chronology_findings(
    scenes: &[SceneAnalysisInput],
) -> Vec<CharacterChronologyFinding> {
    use CharacterChronologyStatus::*;
    use TimeOrdering::*;

    let mut findings = Vec::new();
    for (index, first) in scenes.iter().enumerate() {
        for second in scenes.iter().skip(index + 1) {
            let first_characters = first
                .characters
                .iter()
                .filter(|character| character.role != ParticipationRole::Mentioned)
                .map(|character| character.id.as_str())
                .collect::<BTreeSet<_>>();
            let shared_character_ids = second
                .characters
                .iter()
                .filter(|character| character.role != ParticipationRole::Mentioned)
                .filter(|character| first_characters.contains(character.id.as_str()))
                .map(|character| character.id.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            if shared_character_ids.is_empty() {
                continue;
            }

            let first_interval = scene_interval(first);
            let second_interval = scene_interval(second);
            let first_before_second = matches!(first_interval.compare(second_interval), Before);
            let second_before_first = matches!(first_interval.compare(second_interval), After);
            if first_before_second || second_before_first {
                continue;
            }

            let first_starts_before_second_ends =
                interval_point(first.start_time, first.start_boundary)
                    .compare(interval_point(second.end_time, second.end_boundary));
            let second_starts_before_first_ends =
                interval_point(second.start_time, second.start_boundary)
                    .compare(interval_point(first.end_time, first.end_boundary));
            let definite_overlap = matches!(first_starts_before_second_ends, Before | Same)
                && matches!(second_starts_before_first_ends, Before | Same);
            let has_unknown_endpoint = [
                first.start_time,
                first.end_time,
                second.start_time,
                second.end_time,
            ]
            .into_iter()
            .any(|time| time.precision == story_core::TimePrecision::Unknown);
            let status = if definite_overlap {
                DefiniteOverlap
            } else if has_unknown_endpoint {
                Unverified
            } else {
                PossibleOverlap
            };
            findings.push(CharacterChronologyFinding {
                first_scene_id: first.scene_id.clone(),
                second_scene_id: second.scene_id.clone(),
                shared_character_ids,
                status,
            });
        }
    }
    findings
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum LocationRuleFindingStatus {
    DefiniteConflict,
    PossibleConflict,
    Unverified,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LocationRuleFinding {
    pub rule_id: String,
    pub first_scene_id: String,
    pub second_scene_id: String,
    pub shared_character_ids: Vec<String>,
    pub status: LocationRuleFindingStatus,
    pub description: String,
}

/// Applies explicit author-defined incompatible-location rules to scenes with a
/// shared participant. Missing or unbounded chronology remains unverified.
pub fn location_incompatibility_findings(
    scenes: &[SceneAnalysisInput],
    rules: &[story_core::LocationIncompatibilityRule],
) -> Vec<LocationRuleFinding> {
    use LocationRuleFindingStatus::*;
    use TimeOrdering::*;
    let mut findings = Vec::new();
    for rule in rules.iter().filter(|rule| rule.enabled) {
        let first_location = rule.first_location.to_string();
        let second_location = rule.second_location.to_string();
        for (index, first) in scenes.iter().enumerate() {
            let first_has_a = first.locations.iter().any(|item| item.id == first_location);
            let first_has_b = first
                .locations
                .iter()
                .any(|item| item.id == second_location);
            for second in scenes.iter().skip(index + 1) {
                let second_has_a = second
                    .locations
                    .iter()
                    .any(|item| item.id == first_location);
                let second_has_b = second
                    .locations
                    .iter()
                    .any(|item| item.id == second_location);
                if !((first_has_a && second_has_b) || (first_has_b && second_has_a)) {
                    continue;
                }
                let first_chars = first
                    .characters
                    .iter()
                    .filter(|item| item.role != ParticipationRole::Mentioned)
                    .map(|item| item.id.as_str())
                    .collect::<BTreeSet<_>>();
                let shared = second
                    .characters
                    .iter()
                    .filter(|item| item.role != ParticipationRole::Mentioned)
                    .filter(|item| first_chars.contains(item.id.as_str()))
                    .map(|item| item.id.clone())
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect::<Vec<_>>();
                if shared.is_empty() {
                    continue;
                }
                let first_interval = scene_interval(first);
                let second_interval = scene_interval(second);
                if matches!(first_interval.compare(second_interval), Before | After) {
                    continue;
                }
                let bounded = [
                    first.start_time,
                    first.end_time,
                    second.start_time,
                    second.end_time,
                ]
                .into_iter()
                .all(|time| time.lower.is_some() && time.upper.is_some());
                let definite = matches!(
                    interval_point(first.start_time, first.start_boundary)
                        .compare(interval_point(second.end_time, second.end_boundary)),
                    Before | Same
                ) && matches!(
                    interval_point(second.start_time, second.start_boundary)
                        .compare(interval_point(first.end_time, first.end_boundary)),
                    Before | Same
                );
                let status = if definite {
                    DefiniteConflict
                } else if bounded {
                    PossibleConflict
                } else {
                    Unverified
                };
                findings.push(LocationRuleFinding {
                    rule_id: rule.id.to_string(),
                    first_scene_id: first.scene_id.clone(),
                    second_scene_id: second.scene_id.clone(),
                    shared_character_ids: shared,
                    status,
                    description: rule.description.clone(),
                });
            }
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(
        id: &str,
        target_words: Option<u64>,
        characters: &[&str],
        plotlines: &[&str],
    ) -> SceneAnalysisInput {
        SceneAnalysisInput {
            scene_id: id.into(),
            title: id.into(),
            chapter_id: Some("chapter".into()),
            structural_path: vec!["chapter".into()],
            actual_words: 10,
            target_words,
            start_time: story_core::StoryTime::unknown(),
            end_time: story_core::StoryTime::unknown(),
            start_boundary: story_core::IntervalBoundary::Inclusive,
            end_boundary: story_core::IntervalBoundary::Inclusive,
            characters: characters
                .iter()
                .map(|id| CharacterOnScene {
                    id: (*id).into(),
                    name: (*id).into(),
                    role: ParticipationRole::Major,
                })
                .collect(),
            plotlines: plotlines
                .iter()
                .map(|id| PlotlineOnScene {
                    id: (*id).into(),
                    name: (*id).into(),
                })
                .collect(),
            locations: vec![],
            events: vec![],
        }
    }

    #[test]
    fn interaction_matrix_counts_each_shared_scene_once() {
        let scenes = [
            scene("a", None, &["x", "y", "x"], &[]),
            scene("b", None, &["x", "y"], &[]),
        ];
        assert_eq!(
            character_interactions(&scenes),
            vec![CharacterInteraction {
                first_character: "x".into(),
                second_character: "y".into(),
                shared_scenes: 2
            }]
        );
    }

    #[test]
    fn budget_preview_never_mutates_and_distributes_remainder_deterministically() {
        let scenes = [
            scene("a", Some(3), &[], &[]),
            scene("b", None, &[], &[]),
            scene("c", None, &[], &[]),
        ];
        let preview = preview_budget_redistribution(10, &scenes);
        assert_eq!(preview.unallocated_words, 7);
        assert_eq!(preview.fixed_words, 3);
        assert_eq!(preview.suggested_scene_targets.get("b"), Some(&4));
        assert_eq!(preview.suggested_scene_targets.get("c"), Some(&3));
        assert!(scenes[1].target_words.is_none());
    }

    #[test]
    fn gaps_and_unknown_chronology_are_reported_as_provisional() {
        let scenes = [
            scene("a", None, &[], &["plot"]),
            scene("b", None, &[], &[]),
            scene("c", None, &[], &["plot"]),
        ];
        assert_eq!(subplot_gaps(&scenes, 1)[0].intervening_scenes, 1);
        assert_eq!(chronology_ambiguities(&scenes).len(), 3);
    }

    #[test]
    fn same_character_chronology_distinguishes_confirmed_possible_and_unverified_overlap() {
        let character = |id: &str| CharacterOnScene {
            id: id.into(),
            name: "Mara".into(),
            role: ParticipationRole::Major,
        };
        let mut first = scene("first", None, &["Mara"], &[]);
        first.characters = vec![character("mara-id")];
        first.start_time = story_core::StoryTime::exact(0);
        first.end_time = story_core::StoryTime::exact(10);
        let mut definite = scene("definite", None, &["Mara"], &[]);
        definite.characters = vec![character("mara-id")];
        definite.start_time = story_core::StoryTime::exact(5);
        definite.end_time = story_core::StoryTime::exact(20);
        let finding = character_chronology_findings(&[first.clone(), definite]).remove(0);
        assert_eq!(finding.status, CharacterChronologyStatus::DefiniteOverlap);
        assert_eq!(finding.shared_character_ids, vec!["mara-id"]);

        let mut possible = scene("possible", None, &["Mara"], &[]);
        possible.characters = vec![character("mara-id")];
        possible.start_time = story_core::StoryTime::new(
            None,
            Some(10),
            Some(14),
            story_core::TimePrecision::Bounded,
        )
        .unwrap();
        possible.end_time = story_core::StoryTime::exact(20);
        let mut uncertain_end = first.clone();
        uncertain_end.end_time =
            story_core::StoryTime::new(None, Some(8), Some(12), story_core::TimePrecision::Bounded)
                .unwrap();
        assert_eq!(
            character_chronology_findings(&[uncertain_end, possible])[0].status,
            CharacterChronologyStatus::PossibleOverlap
        );

        let mut unknown = scene("unknown", None, &["Mara"], &[]);
        unknown.characters = vec![character("mara-id")];
        assert_eq!(
            character_chronology_findings(&[first.clone(), unknown])[0].status,
            CharacterChronologyStatus::Unverified
        );

        let mut adjacent = scene("adjacent", None, &["Mara"], &[]);
        adjacent.characters = vec![character("mara-id")];
        adjacent.start_time = story_core::StoryTime::exact(10);
        adjacent.end_time = story_core::StoryTime::exact(15);
        adjacent.start_boundary = story_core::IntervalBoundary::Exclusive;
        assert!(character_chronology_findings(&[first.clone(), adjacent]).is_empty());

        let mut unrelated = scene("unrelated", None, &["Mara"], &[]);
        unrelated.characters = vec![character("different-id")];
        unrelated.start_time = story_core::StoryTime::exact(5);
        unrelated.end_time = story_core::StoryTime::exact(20);
        assert!(character_chronology_findings(&[first, unrelated]).is_empty());
    }

    #[test]
    fn mentioned_characters_do_not_count_as_scene_presence_for_chronology() {
        let mut first = scene("first", None, &["Mara"], &[]);
        let mut second = scene("second", None, &["Mara"], &[]);
        first.characters[0].role = ParticipationRole::Mentioned;
        second.start_time = story_core::StoryTime::exact(1);
        second.end_time = story_core::StoryTime::exact(2);
        assert!(character_chronology_findings(&[first, second]).is_empty());
    }

    #[test]
    fn location_incompatibility_rules_report_definite_possible_and_unknown_cases() {
        let location_a = story_core::LocationId::new();
        let location_b = story_core::LocationId::new();
        let rule = story_core::LocationIncompatibilityRule {
            id: story_core::ContinuityRuleId::new(),
            first_location: location_a,
            second_location: location_b,
            description: "The sealed room and the bridge are too far apart".into(),
            enabled: true,
        };
        let mut first = scene("first", None, &["Mara"], &[]);
        first.locations.push(StoryEntityOnScene {
            id: location_a.to_string(),
            name: "Sealed room".into(),
        });
        first.start_time = story_core::StoryTime::exact(0);
        first.end_time = story_core::StoryTime::exact(10);
        let mut definite = scene("definite", None, &["Mara"], &[]);
        definite.locations.push(StoryEntityOnScene {
            id: location_b.to_string(),
            name: "Bridge".into(),
        });
        definite.start_time = story_core::StoryTime::exact(5);
        definite.end_time = story_core::StoryTime::exact(15);
        assert_eq!(
            location_incompatibility_findings(
                &[first.clone(), definite],
                std::slice::from_ref(&rule)
            )[0]
            .status,
            LocationRuleFindingStatus::DefiniteConflict
        );

        let mut possible = scene("possible", None, &["Mara"], &[]);
        possible.locations.push(StoryEntityOnScene {
            id: location_b.to_string(),
            name: "Bridge".into(),
        });
        possible.start_time = story_core::StoryTime::new(
            Some(12),
            Some(8),
            Some(14),
            story_core::TimePrecision::Bounded,
        )
        .unwrap();
        possible.end_time = story_core::StoryTime::exact(20);
        assert_eq!(
            location_incompatibility_findings(
                &[first.clone(), possible],
                std::slice::from_ref(&rule)
            )[0]
            .status,
            LocationRuleFindingStatus::PossibleConflict
        );

        let mut unknown = scene("unknown", None, &["Mara"], &[]);
        unknown.locations.push(StoryEntityOnScene {
            id: location_b.to_string(),
            name: "Bridge".into(),
        });
        assert_eq!(
            location_incompatibility_findings(&[first, unknown], std::slice::from_ref(&rule))[0]
                .status,
            LocationRuleFindingStatus::Unverified
        );
        let disabled = story_core::LocationIncompatibilityRule {
            enabled: false,
            ..rule
        };
        assert!(location_incompatibility_findings(&[], &[disabled]).is_empty());
    }

    #[test]
    fn location_rules_respect_exclusive_touching_bounds_and_ignore_same_location() {
        let location_a = story_core::LocationId::new();
        let location_b = story_core::LocationId::new();
        let rule = story_core::LocationIncompatibilityRule {
            id: story_core::ContinuityRuleId::new(),
            first_location: location_a,
            second_location: location_b,
            description: "Cannot be at both places at once".into(),
            enabled: true,
        };
        let mut first = scene("first", None, &["Mara"], &[]);
        first.locations.push(StoryEntityOnScene {
            id: location_a.to_string(),
            name: "Harbour".into(),
        });
        first.start_time = story_core::StoryTime::exact(0);
        first.end_time = story_core::StoryTime::exact(10);
        let mut second = scene("second", None, &["Mara"], &[]);
        second.locations.push(StoryEntityOnScene {
            id: location_b.to_string(),
            name: "Palace".into(),
        });
        second.start_time = story_core::StoryTime::exact(10);
        second.end_time = story_core::StoryTime::exact(20);
        second.start_boundary = story_core::IntervalBoundary::Exclusive;
        assert!(
            location_incompatibility_findings(
                &[first.clone(), second.clone()],
                std::slice::from_ref(&rule)
            )
            .is_empty()
        );

        second.start_boundary = story_core::IntervalBoundary::Inclusive;
        assert_eq!(
            location_incompatibility_findings(
                &[first.clone(), second],
                std::slice::from_ref(&rule)
            )[0]
            .status,
            LocationRuleFindingStatus::DefiniteConflict
        );

        assert!(location_incompatibility_findings(&[first.clone(), first], &[rule]).is_empty());
    }
}
