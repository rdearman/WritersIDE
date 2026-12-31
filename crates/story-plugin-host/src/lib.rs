//! Stable external-process plugin contracts for WIDE.
//!
//! This crate validates manifests and grants, prepares scoped JSON requests,
//! executes one bounded child invocation, and validates typed proposals. It
//! never opens a WIDE project database or applies a proposal itself. The
//! application must revalidate captured identities/revisions and apply every
//! accepted proposal through canonical application services.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
#[cfg(unix)]
use std::{fs::OpenOptions, os::fd::AsRawFd};
use thiserror::Error;

pub const HOST_API_VERSION: u32 = 1;
pub const MANIFEST_NAME: &str = "plugin.toml";
pub const MAX_REQUEST_BYTES: usize = 256 * 1024;
pub const DEFAULT_MAX_RESPONSE_BYTES: usize = 1024 * 1024;
const MAX_MANIFEST_BYTES: usize = 256 * 1024;

#[derive(Debug, Error)]
pub enum PluginError {
    #[error("plugin I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("plugin manifest: {0}")]
    Manifest(String),
    #[error("plugin state: {0}")]
    State(String),
    #[error("plugin protocol: {0}")]
    Protocol(String),
    #[error("plugin permission denied: {0}")]
    Permission(String),
    #[error("plugin invocation timed out")]
    Timeout,
    #[error("plugin invocation cancelled")]
    Cancelled,
    #[error("plugin output exceeded the configured limit")]
    OutputLimit,
    #[error("plugin exited with status {0}")]
    Exit(String),
    #[error("sandbox is required but unavailable: {0}")]
    SandboxUnavailable(String),
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PluginManifest {
    pub plugin: PluginIdentity,
    #[serde(default)]
    pub commands: Vec<PluginCommand>,
    #[serde(default)]
    pub permissions: Vec<PermissionRequest>,
    #[serde(default = "empty_object")]
    pub configuration_schema: serde_json::Value,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct PluginIdentity {
    pub id: String,
    pub name: String,
    pub version: String,
    pub api_version: u32,
    /// Additional host protocol versions this plugin can speak. The host
    /// selects its current version when listed here; existing manifests that
    /// declare only `api_version` remain valid.
    #[serde(default)]
    pub compatible_api_versions: Vec<u32>,
    /// `python3` launches `entrypoint` with the Python runtime. `executable`
    /// launches `entrypoint` directly.
    pub runtime: PluginRuntime,
    pub entrypoint: PathBuf,
    #[serde(default)]
    pub arguments: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PluginRuntime {
    Python3,
    Executable,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct PluginCommand {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub contexts: Vec<String>,
    /// Optional flat host menu placement. Supported values are the existing
    /// WIDE menu IDs (for example `insert`, `review`, or `characters`). The
    /// Plugins menu and command search remain available regardless.
    #[serde(default)]
    pub menu: Option<String>,
    /// Optional author-editable defaults. The host validates and registers
    /// these through WIDE's ordinary contextual keybinding resolver.
    #[serde(default)]
    pub default_shortcuts: Vec<String>,
    /// Requests direct use of the controlling terminal, for plugins that are
    /// themselves terminal applications. Enabling this command requires the
    /// author to trust the plugin for unsandboxed execution.
    #[serde(default)]
    pub terminal_access: bool,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub parameters: Vec<PluginParameter>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct PluginParameter {
    pub id: String,
    pub label: String,
    pub kind: ParameterKind,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub default: Option<serde_json::Value>,
    #[serde(default)]
    pub choices: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ParameterKind {
    Text,
    Integer,
    Number,
    Boolean,
    Choice,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct PermissionRequest {
    pub capability: String,
    pub scope: String,
    pub reason: String,
}

#[derive(Clone, Debug)]
pub struct InstalledPlugin {
    pub root: PathBuf,
    pub manifest: PluginManifest,
    pub manifest_fingerprint: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct PluginState {
    pub version: u32,
    #[serde(default)]
    pub plugins: BTreeMap<String, PluginSettings>,
    /// Removed integrations remain discoverable for explicit reinstall, but
    /// have no active grants or commands. Source and plugin-owned data stay
    /// untouched.
    #[serde(default)]
    pub uninstalled_plugins: BTreeSet<String>,
    /// Author-selected default model for the shared local AI broker. This is
    /// WIDE-owned preference state, not a plugin capability or credential.
    #[serde(default)]
    pub local_ai_model: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PluginSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub trusted_unsandboxed: bool,
    #[serde(default)]
    pub grants: BTreeSet<PermissionRequest>,
    /// Manifest snapshot whose expanded capabilities the author reviewed.
    #[serde(default)]
    pub reviewed_manifest_fingerprint: String,
    #[serde(default = "empty_object")]
    pub configuration: serde_json::Value,
    #[serde(default)]
    pub command_shortcuts: BTreeMap<String, String>,
}

impl Default for PluginSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            trusted_unsandboxed: false,
            grants: BTreeSet::new(),
            reviewed_manifest_fingerprint: String::new(),
            configuration: empty_object(),
            command_shortcuts: BTreeMap::new(),
        }
    }
}

fn empty_object() -> serde_json::Value {
    serde_json::Value::Object(serde_json::Map::new())
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PluginInvocation {
    pub api_version: u32,
    pub invocation_id: String,
    pub command_id: String,
    pub parameters: serde_json::Value,
    #[serde(default = "empty_object")]
    pub configuration: serde_json::Value,
    /// The host sends only data covered by explicit grants. This object must
    /// contain stable IDs and revisions, never project paths or DB handles.
    pub context: ScopedContext,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct ScopedContext {
    #[serde(default)]
    pub values: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub project_id: Option<String>,
    /// Opaque revision issued by WIDE for this project snapshot. Plugins may
    /// echo it but must never calculate or replace it.
    #[serde(default)]
    pub project_revision: Option<String>,
    #[serde(default)]
    pub scene_id: Option<String>,
    #[serde(default)]
    pub buffer_id: Option<String>,
    #[serde(default)]
    pub document_revision: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PluginResponse {
    pub api_version: u32,
    pub status: PluginResponseStatus,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub proposals: Vec<PluginProposal>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PluginResponseStatus {
    Ok,
    Cancelled,
    Error,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PluginProposal {
    /// Request bounded inference through a provider owned and selected by
    /// WIDE. Plugins supply a prompt and source, never an endpoint, credential
    /// or network permission. WIDE brokers local Ollama and asks the author
    /// before sending the source.
    AiGenerate {
        model: String,
        instruction: String,
        source_text: String,
    },
    InsertText {
        project_id: String,
        expected_project_revision: String,
        buffer_id: String,
        expected_revision: String,
        byte_offset: usize,
        text: String,
    },
    ReplaceText {
        project_id: String,
        expected_project_revision: String,
        buffer_id: String,
        expected_revision: String,
        start_byte: usize,
        end_byte: usize,
        text: String,
    },
    CreateCharacter {
        project_id: String,
        expected_project_revision: String,
        name: String,
        fields: BTreeMap<String, serde_json::Value>,
    },
    UpdateCharacter {
        project_id: String,
        expected_project_revision: String,
        character_id: String,
        fields: BTreeMap<String, serde_json::Value>,
    },
    SetCustomMetadata {
        project_id: String,
        expected_project_revision: String,
        owner_kind: String,
        owner_id: String,
        field_id: String,
        value: Option<serde_json::Value>,
    },
    AssociateCharacter {
        project_id: String,
        expected_project_revision: String,
        scene_id: String,
        character_id: String,
    },
    AssociateCharacters {
        project_id: String,
        expected_project_revision: String,
        scene_id: String,
        character_ids: Vec<String>,
    },
    SetCharacterRelationship {
        project_id: String,
        expected_project_revision: String,
        source_character_id: String,
        target_character_id: String,
        public_relationship: String,
        private_attitude: String,
        hidden_agenda: String,
        leverage: String,
        trust: Option<i32>,
        notes: String,
    },
    CreateOutlineItem {
        project_id: String,
        expected_project_revision: String,
        parent_id: String,
        kind: String,
        title: String,
        synopsis: Option<String>,
    },
    MoveOutlineSelection {
        project_id: String,
        expected_project_revision: String,
        item_id: String,
        direction: String,
    },
    DuplicateOutlineSelection {
        project_id: String,
        expected_project_revision: String,
        item_id: String,
    },
    ConvertOutlineSelection {
        project_id: String,
        expected_project_revision: String,
        item_id: String,
        target_kind: String,
    },
}

#[derive(Clone, Debug)]
pub struct DiscoveryReport {
    pub plugins: Vec<InstalledPlugin>,
    pub errors: Vec<DiscoveryError>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryError {
    pub path: PathBuf,
    pub message: String,
}

/// Host-owned lifecycle and policy manager. It contains no database handle;
/// WIDE supplies scoped context and applies returned proposals through its
/// application-service transaction boundary.
#[derive(Clone, Debug)]
pub struct PluginHost {
    roots: Vec<PathBuf>,
    state_path: PathBuf,
    plugin_data_root: PathBuf,
    state: PluginState,
    plugins: BTreeMap<String, InstalledPlugin>,
    errors: Vec<DiscoveryError>,
}

impl PluginHost {
    pub fn open(
        roots: Vec<PathBuf>,
        state_path: PathBuf,
        plugin_data_root: PathBuf,
    ) -> Result<Self, PluginError> {
        reject_symlink_path(&state_path, "plugin state")?;
        let state = if state_path.exists() {
            load_state(&state_path)?
        } else {
            PluginState {
                version: 1,
                ..PluginState::default()
            }
        };
        let mut host = Self {
            roots,
            state_path,
            plugin_data_root,
            state,
            plugins: BTreeMap::new(),
            errors: Vec::new(),
        };
        host.refresh()?;
        Ok(host)
    }

    pub fn refresh(&mut self) -> Result<(), PluginError> {
        self.plugins.clear();
        self.errors.clear();
        for root in &self.roots {
            if !root.exists() {
                continue;
            }
            match discover_plugins(root) {
                Ok(report) => {
                    self.errors.extend(report.errors);
                    for plugin in report.plugins {
                        let id = plugin.manifest.plugin.id.clone();
                        match self.plugins.entry(id) {
                            std::collections::btree_map::Entry::Vacant(entry) => {
                                entry.insert(plugin);
                            }
                            std::collections::btree_map::Entry::Occupied(entry) => {
                                self.errors.push(DiscoveryError {
                                    path: plugin.root.clone(),
                                    message: format!(
                                        "duplicate plugin ID {} across plugin roots",
                                        entry.key()
                                    ),
                                });
                            }
                        }
                    }
                }
                Err(error) => self.errors.push(DiscoveryError {
                    path: root.clone(),
                    message: error.to_string(),
                }),
            }
        }
        Ok(())
    }

    pub fn plugins(&self) -> impl Iterator<Item = &InstalledPlugin> {
        self.plugins.values()
    }

    pub fn discovery_errors(&self) -> &[DiscoveryError] {
        &self.errors
    }

    pub fn settings(&self, plugin_id: &str) -> Option<&PluginSettings> {
        self.state.plugins.get(plugin_id)
    }

    pub fn is_uninstalled(&self, plugin_id: &str) -> bool {
        self.state.uninstalled_plugins.contains(plugin_id)
    }

    /// Return the author's WIDE-level model preference for the local AI
    /// broker. A plugin may suggest a model in a request, but this preference
    /// takes precedence when present.
    pub fn local_ai_model(&self) -> Option<&str> {
        self.state.local_ai_model.as_deref()
    }

    /// Persist or clear the model used by WIDE's shared local AI broker.
    /// Model identifiers are opaque provider labels; endpoints and
    /// credentials are never accepted here.
    pub fn set_local_ai_model(&mut self, model: Option<String>) -> Result<(), PluginError> {
        if model.as_ref().is_some_and(|model| {
            model.trim().is_empty() || model.len() > 128 || model.chars().any(char::is_control)
        }) {
            return Err(PluginError::State(
                "local AI model must contain 1–128 printable bytes".into(),
            ));
        }
        self.update_state(|state| state.local_ai_model = model)
    }

    /// Record an author's explicit permission review. Passing an empty list
    /// can enable a plugin that requests no capabilities. All requested
    /// capabilities are otherwise denied unless selected here.
    pub fn review_permissions(
        &mut self,
        plugin_id: &str,
        approved: &BTreeSet<PermissionRequest>,
        trusted_unsandboxed: bool,
    ) -> Result<(), PluginError> {
        let plugin = self.plugin(plugin_id)?;
        let declared_permissions = plugin.manifest.permissions.clone();
        let reviewed_manifest_fingerprint = plugin.manifest_fingerprint.clone();
        if approved
            .iter()
            .any(|permission| !declared_permissions.contains(permission))
        {
            return Err(PluginError::Permission(
                "permission review contains an undeclared capability".into(),
            ));
        }
        self.update_state(|state| {
            state.uninstalled_plugins.remove(plugin_id);
            let settings = state.plugins.entry(plugin_id.into()).or_default();
            settings.grants = approved.clone();
            settings.trusted_unsandboxed = trusted_unsandboxed;
            settings.reviewed_manifest_fingerprint = reviewed_manifest_fingerprint;
            settings.enabled = true;
        })
    }

    pub fn disable(&mut self, plugin_id: &str) -> Result<(), PluginError> {
        if !self.state.plugins.contains_key(plugin_id) {
            return Err(PluginError::Manifest(format!(
                "unknown plugin '{plugin_id}'"
            )));
        }
        self.update_state(|state| {
            if let Some(settings) = state.plugins.get_mut(plugin_id) {
                settings.enabled = false;
            }
        })
    }

    /// Remove a discovered plugin from active WIDE integration without
    /// deleting its source files, configuration or private plugin data. A
    /// later explicit permission review installs it again.
    pub fn uninstall(&mut self, plugin_id: &str) -> Result<(), PluginError> {
        if !self.plugins.contains_key(plugin_id) {
            return Err(PluginError::Manifest(format!(
                "unknown plugin '{plugin_id}'"
            )));
        }
        self.update_state(|state| {
            state.uninstalled_plugins.insert(plugin_id.into());
            let settings = state.plugins.entry(plugin_id.into()).or_default();
            settings.enabled = false;
            settings.grants.clear();
            settings.trusted_unsandboxed = false;
            settings.reviewed_manifest_fingerprint.clear();
        })
    }

    /// Remove every reviewed capability and unsandboxed trust grant, then
    /// disable the plugin in the same persisted state update. This provides a
    /// fail-closed revocation path without changing plugin files or data.
    pub fn revoke_permissions(&mut self, plugin_id: &str) -> Result<(), PluginError> {
        if !self.plugins.contains_key(plugin_id) {
            return Err(PluginError::Manifest(format!(
                "unknown plugin '{plugin_id}'"
            )));
        }
        self.update_state(|state| {
            let settings = state.plugins.entry(plugin_id.into()).or_default();
            settings.grants.clear();
            settings.trusted_unsandboxed = false;
            settings.enabled = false;
            settings.reviewed_manifest_fingerprint.clear();
        })
    }

    pub fn set_configuration(
        &mut self,
        plugin_id: &str,
        configuration: serde_json::Value,
    ) -> Result<(), PluginError> {
        let plugin = self.plugin(plugin_id)?;
        validate_configuration(&plugin.manifest.configuration_schema, &configuration)?;
        self.update_state(|state| {
            state
                .plugins
                .entry(plugin_id.into())
                .or_default()
                .configuration = configuration;
        })
    }

    pub fn set_command_shortcut(
        &mut self,
        plugin_id: &str,
        command_id: &str,
        shortcut: Option<String>,
    ) -> Result<(), PluginError> {
        let plugin = self.plugin(plugin_id)?;
        if !plugin
            .manifest
            .commands
            .iter()
            .any(|command| command.id == command_id)
        {
            return Err(PluginError::Manifest(format!(
                "unknown command '{command_id}' for plugin '{plugin_id}'"
            )));
        }
        if shortcut.as_ref().is_some_and(|shortcut| {
            shortcut.is_empty() || shortcut.len() > 64 || shortcut.chars().any(char::is_control)
        }) {
            return Err(PluginError::Protocol(
                "plugin shortcut must be a non-empty printable key description".into(),
            ));
        }
        self.update_state(|state| {
            let settings = state.plugins.entry(plugin_id.into()).or_default();
            match shortcut {
                Some(shortcut) => {
                    settings
                        .command_shortcuts
                        .insert(command_id.to_owned(), shortcut);
                }
                None => {
                    settings.command_shortcuts.remove(command_id);
                }
            }
        })
    }

    pub fn invoke(
        &self,
        plugin_id: &str,
        command_id: &str,
        context_name: &str,
        invocation: &PluginInvocation,
        config: RunnerConfig,
        cancellation: &CancellationToken,
    ) -> Result<PluginExecution, PluginError> {
        let plugin = self.plugin(plugin_id)?;
        let command = validate_invocation(plugin, &self.state, command_id, context_name)?;
        if invocation.command_id != command_id || invocation.api_version != HOST_API_VERSION {
            return Err(PluginError::Protocol(
                "invocation identity or API version does not match the selected command".into(),
            ));
        }
        validate_parameters(command, &invocation.parameters)?;
        let data_dir = self.plugin_data_root.join(plugin_id);
        let settings = self
            .state
            .plugins
            .get(plugin_id)
            .ok_or_else(|| PluginError::Permission("plugin has not been reviewed".into()))?;
        validate_configuration(
            &plugin.manifest.configuration_schema,
            &settings.configuration,
        )?;
        let mut captured_invocation = invocation.clone();
        captured_invocation.configuration = settings.configuration.clone();
        let mut execution = run_plugin(
            plugin,
            settings,
            &captured_invocation,
            &data_dir,
            config,
            cancellation,
        )?;
        execution.response = validate_response(
            plugin,
            &self.state,
            command,
            context_name,
            &captured_invocation,
            execution.response,
        )?;
        Ok(execution)
    }

    /// Revalidate a completed response against the host's current persisted
    /// plugin state. Applications that run invocations asynchronously must
    /// call this on the UI thread before presenting or applying a proposal so
    /// a permission revocation, disable, or manifest rescan that occurred
    /// during execution takes effect immediately.
    pub fn revalidate_completed_response(
        &self,
        plugin_id: &str,
        command_id: &str,
        context_name: &str,
        invocation: &PluginInvocation,
        response: PluginResponse,
    ) -> Result<PluginResponse, PluginError> {
        let plugin = self.plugin(plugin_id)?;
        let command = validate_invocation(plugin, &self.state, command_id, context_name)?;
        validate_response(
            plugin,
            &self.state,
            command,
            context_name,
            invocation,
            response,
        )
    }

    fn plugin(&self, plugin_id: &str) -> Result<&InstalledPlugin, PluginError> {
        self.plugins
            .get(plugin_id)
            .ok_or_else(|| PluginError::Manifest(format!("plugin '{plugin_id}' is not installed")))
    }

    fn update_state(&mut self, update: impl FnOnce(&mut PluginState)) -> Result<(), PluginError> {
        let mut candidate = self.state.clone();
        update(&mut candidate);
        save_state(&self.state_path, &candidate)?;
        self.state = candidate;
        Ok(())
    }
}

pub fn load_manifest(plugin_root: &Path) -> Result<InstalledPlugin, PluginError> {
    let root_meta = fs::symlink_metadata(plugin_root)?;
    if root_meta.file_type().is_symlink() || !root_meta.is_dir() {
        return Err(PluginError::Manifest(
            "plugin root must be a regular directory, not a symlink".into(),
        ));
    }
    let root = plugin_root.canonicalize()?;
    let manifest_path = root.join(MANIFEST_NAME);
    let manifest_meta = fs::symlink_metadata(&manifest_path)?;
    if manifest_meta.file_type().is_symlink() || !manifest_meta.is_file() {
        return Err(PluginError::Manifest(
            "plugin.toml must be a regular file".into(),
        ));
    }
    let bytes = fs::read(&manifest_path)?;
    if bytes.len() > MAX_MANIFEST_BYTES {
        return Err(PluginError::Manifest(
            "plugin.toml exceeds the size limit".into(),
        ));
    }
    let text = std::str::from_utf8(&bytes)
        .map_err(|_| PluginError::Manifest("plugin.toml is not UTF-8".into()))?;
    let manifest: PluginManifest =
        toml::from_str(text).map_err(|error| PluginError::Manifest(error.to_string()))?;
    validate_manifest(&root, &manifest)?;
    let fingerprint = format!("{:x}", Sha256::digest(&bytes));
    Ok(InstalledPlugin {
        root,
        manifest,
        manifest_fingerprint: fingerprint,
    })
}

pub fn discover_plugins(root: &Path) -> Result<DiscoveryReport, PluginError> {
    let meta = fs::symlink_metadata(root)?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(PluginError::Manifest(
            "plugin discovery root must be a regular directory".into(),
        ));
    }
    let mut plugins = Vec::new();
    let mut errors = Vec::new();
    let mut ids = BTreeSet::new();
    let mut command_ids = BTreeSet::new();
    let mut entries = fs::read_dir(root)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(error) => {
                errors.push(DiscoveryError {
                    path,
                    message: error.to_string(),
                });
                continue;
            }
        };
        if meta.file_type().is_symlink() || !meta.is_dir() {
            continue;
        }
        if !path.join(MANIFEST_NAME).exists() {
            continue;
        }
        match load_manifest(&path) {
            Ok(plugin) => {
                if !ids.insert(plugin.manifest.plugin.id.clone()) {
                    errors.push(DiscoveryError {
                        path,
                        message: format!("duplicate plugin ID {}", plugin.manifest.plugin.id),
                    });
                    continue;
                }
                let duplicate = plugin.manifest.commands.iter().find(|command| {
                    !command_ids.insert(format!("{}.{}", plugin.manifest.plugin.id, command.id))
                });
                if let Some(command) = duplicate {
                    errors.push(DiscoveryError {
                        path,
                        message: format!("duplicate command ID {}", command.id),
                    });
                } else {
                    plugins.push(plugin);
                }
            }
            Err(error) => errors.push(DiscoveryError {
                path,
                message: error.to_string(),
            }),
        }
    }
    Ok(DiscoveryReport { plugins, errors })
}

pub fn validate_manifest(root: &Path, manifest: &PluginManifest) -> Result<(), PluginError> {
    let identity = &manifest.plugin;
    if !valid_id(&identity.id)
        || identity.name.trim().is_empty()
        || identity.version.trim().is_empty()
    {
        return Err(PluginError::Manifest(
            "plugin ID, name and version must be valid and non-empty".into(),
        ));
    }
    if identity.compatible_api_versions.len() > 8
        || identity.compatible_api_versions.contains(&0)
        || identity
            .compatible_api_versions
            .iter()
            .collect::<BTreeSet<_>>()
            .len()
            != identity.compatible_api_versions.len()
        || identity
            .compatible_api_versions
            .contains(&identity.api_version)
    {
        return Err(PluginError::Manifest(
            "compatible_api_versions must contain at most eight unique positive versions, excluding api_version".into(),
        ));
    }
    if identity.api_version != HOST_API_VERSION
        && !identity.compatible_api_versions.contains(&HOST_API_VERSION)
    {
        return Err(PluginError::Manifest(format!(
            "plugin targets API {} and does not declare compatibility with host API {}",
            identity.api_version, HOST_API_VERSION
        )));
    }
    if !manifest.configuration_schema.is_object() {
        return Err(PluginError::Manifest(
            "configuration_schema must be a JSON object".into(),
        ));
    }
    validate_relative_path(&identity.entrypoint)?;
    let entrypoint = root.join(&identity.entrypoint);
    let entry_meta = fs::symlink_metadata(&entrypoint)
        .map_err(|error| PluginError::Manifest(format!("entry point unavailable: {error}")))?;
    if entry_meta.file_type().is_symlink() || !entry_meta.is_file() {
        return Err(PluginError::Manifest(
            "entry point must be a regular file and may not be a symlink".into(),
        ));
    }
    let canonical_entry = entrypoint.canonicalize()?;
    if !canonical_entry.starts_with(root) {
        return Err(PluginError::Manifest(
            "entry point escapes the plugin directory".into(),
        ));
    }
    let mut command_ids = BTreeSet::new();
    for command in &manifest.commands {
        if !valid_id(&command.id)
            || command.label.trim().is_empty()
            || !command_ids.insert(command.id.as_str())
        {
            return Err(PluginError::Manifest(format!(
                "invalid or duplicate command ID '{}', or empty command label",
                command.id
            )));
        }
        if command.menu.as_deref().is_some_and(|menu| {
            !matches!(
                menu,
                "file"
                    | "edit"
                    | "insert"
                    | "format"
                    | "navigate"
                    | "view"
                    | "review"
                    | "publish"
                    | "tools"
                    | "help"
                    | "outline"
                    | "characters"
                    | "research"
                    | "buffer"
                    | "analysis"
                    | "plugins"
                    | "table"
            )
        }) {
            return Err(PluginError::Manifest(format!(
                "command '{}' declares an unknown flat menu location",
                command.id
            )));
        }
        for required in &command.requires {
            if !manifest
                .permissions
                .iter()
                .any(|permission| permission.capability == *required)
            {
                return Err(PluginError::Manifest(format!(
                    "command '{}' requires undeclared capability '{required}'",
                    command.id
                )));
            }
        }
        if command.default_shortcuts.iter().any(|shortcut| {
            shortcut.trim().is_empty() || shortcut.len() > 64 || shortcut.contains('\n')
        }) {
            return Err(PluginError::Manifest(format!(
                "command '{}' has an invalid default shortcut",
                command.id
            )));
        }
        for parameter in &command.parameters {
            if !valid_id(&parameter.id) || parameter.label.trim().is_empty() {
                return Err(PluginError::Manifest(format!(
                    "invalid parameter on command '{}'",
                    command.id
                )));
            }
            if parameter.kind == ParameterKind::Choice && parameter.choices.is_empty() {
                return Err(PluginError::Manifest(format!(
                    "choice parameter '{}' has no choices",
                    parameter.id
                )));
            }
        }
    }
    let mut permissions = BTreeSet::new();
    for permission in &manifest.permissions {
        if !valid_capability(&permission.capability)
            || !valid_scope(&permission.scope)
            || permission.reason.trim().is_empty()
            || !permissions.insert(permission)
        {
            return Err(PluginError::Manifest(format!(
                "invalid or duplicate permission request '{} / {}'",
                permission.capability, permission.scope
            )));
        }
    }
    Ok(())
}

/// Validate the deliberately small, deterministic configuration schema used
/// by the author-facing terminal editor. An empty schema is an opaque object
/// for API compatibility; declared properties use JSON Schema scalar types,
/// optional enum values and required-field names.
pub fn validate_configuration(
    schema: &serde_json::Value,
    configuration: &serde_json::Value,
) -> Result<(), PluginError> {
    let object = configuration.as_object().ok_or_else(|| {
        PluginError::Protocol("plugin configuration must be a JSON object".into())
    })?;
    let Some(properties) = schema
        .get("properties")
        .and_then(serde_json::Value::as_object)
    else {
        if schema.as_object().is_some_and(serde_json::Map::is_empty) {
            return Ok(());
        }
        return Err(PluginError::Manifest(
            "configuration_schema.properties must be an object".into(),
        ));
    };
    if object.keys().any(|key| !properties.contains_key(key)) {
        return Err(PluginError::Protocol(
            "plugin configuration contains an undeclared field".into(),
        ));
    }
    if let Some(required) = schema.get("required").and_then(serde_json::Value::as_array) {
        for field in required {
            let field = field.as_str().ok_or_else(|| {
                PluginError::Manifest("configuration_schema.required values must be strings".into())
            })?;
            if !object.contains_key(field) {
                return Err(PluginError::Protocol(format!(
                    "required plugin configuration field '{field}' is missing"
                )));
            }
        }
    }
    for (field, value) in object {
        let property = properties
            .get(field)
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| {
                PluginError::Manifest(format!(
                    "configuration property '{field}' must be an object"
                ))
            })?;
        let kind = property.get("type").and_then(serde_json::Value::as_str);
        let valid_type = match kind {
            Some("string") => value.is_string(),
            Some("integer") => value.as_i64().is_some() || value.as_u64().is_some(),
            Some("number") => value.is_number(),
            Some("boolean") => value.is_boolean(),
            Some(other) => {
                return Err(PluginError::Manifest(format!(
                    "configuration property '{field}' uses unsupported type '{other}'"
                )));
            }
            None => true,
        };
        if !valid_type {
            return Err(PluginError::Protocol(format!(
                "plugin configuration field '{field}' has the wrong type"
            )));
        }
        if let Some(choices) = property.get("enum").and_then(serde_json::Value::as_array)
            && !choices.contains(value)
        {
            return Err(PluginError::Protocol(format!(
                "plugin configuration field '{field}' is not an allowed choice"
            )));
        }
    }
    Ok(())
}

pub fn validate_invocation<'a>(
    plugin: &'a InstalledPlugin,
    state: &PluginState,
    command_id: &str,
    context_name: &str,
) -> Result<&'a PluginCommand, PluginError> {
    if state
        .uninstalled_plugins
        .contains(&plugin.manifest.plugin.id)
    {
        return Err(PluginError::Permission(
            "plugin was removed from WIDE; review permissions to install it again".into(),
        ));
    }
    let settings = state
        .plugins
        .get(&plugin.manifest.plugin.id)
        .ok_or_else(|| PluginError::Permission("plugin has not been enabled".into()))?;
    if !settings.enabled {
        return Err(PluginError::Permission("plugin is disabled".into()));
    }
    if settings.reviewed_manifest_fingerprint != plugin.manifest_fingerprint {
        return Err(PluginError::Permission(
            "plugin manifest changed; review its permissions before invoking commands".into(),
        ));
    }
    let command = plugin
        .manifest
        .commands
        .iter()
        .find(|command| command.id == command_id)
        .ok_or_else(|| PluginError::Manifest(format!("unknown command '{command_id}'")))?;
    if command_id.len() > 128 || context_name.len() > 64 {
        return Err(PluginError::Protocol(
            "command or context name exceeds limits".into(),
        ));
    }
    if !command.contexts.is_empty() && !command.contexts.iter().any(|c| c == context_name) {
        return Err(PluginError::Permission(format!(
            "command is unavailable in context '{context_name}'"
        )));
    }
    for capability in &command.requires {
        let requested = plugin
            .manifest
            .permissions
            .iter()
            .filter(|permission| permission.capability == *capability);
        if !requested
            .into_iter()
            .any(|permission| settings.grants.contains(permission))
        {
            return Err(PluginError::Permission(format!(
                "missing grant for capability '{capability}'"
            )));
        }
    }
    Ok(command)
}

pub fn validate_parameters(
    command: &PluginCommand,
    parameters: &serde_json::Value,
) -> Result<(), PluginError> {
    let object = parameters
        .as_object()
        .ok_or_else(|| PluginError::Protocol("command parameters must be a JSON object".into()))?;
    for parameter in &command.parameters {
        let Some(value) = object.get(&parameter.id) else {
            if parameter.required {
                return Err(PluginError::Protocol(format!(
                    "required parameter '{}' is missing",
                    parameter.id
                )));
            }
            continue;
        };
        let valid = match parameter.kind {
            ParameterKind::Text => value.is_string(),
            ParameterKind::Integer => value.as_i64().is_some(),
            ParameterKind::Number => value.as_f64().is_some(),
            ParameterKind::Boolean => value.is_boolean(),
            ParameterKind::Choice => value
                .as_str()
                .is_some_and(|choice| parameter.choices.iter().any(|allowed| allowed == choice)),
        };
        if !valid {
            return Err(PluginError::Protocol(format!(
                "parameter '{}' does not match its declared type or choices",
                parameter.id
            )));
        }
    }
    if object
        .keys()
        .any(|key| !command.parameters.iter().any(|item| item.id == *key))
    {
        return Err(PluginError::Protocol(
            "unknown command parameter supplied".into(),
        ));
    }
    Ok(())
}

pub fn validate_response(
    plugin: &InstalledPlugin,
    state: &PluginState,
    command: &PluginCommand,
    context_name: &str,
    invocation: &PluginInvocation,
    response: PluginResponse,
) -> Result<PluginResponse, PluginError> {
    if response.api_version != HOST_API_VERSION {
        return Err(PluginError::Protocol(format!(
            "response API {} does not match host API {}",
            response.api_version, HOST_API_VERSION
        )));
    }
    let registered_command = validate_invocation(plugin, state, &command.id, context_name)?;
    if registered_command != command || invocation.command_id != command.id {
        return Err(PluginError::Protocol(
            "response does not match the registered command invocation".into(),
        ));
    }
    validate_parameters(command, &invocation.parameters)?;
    if response.status != PluginResponseStatus::Ok && !response.proposals.is_empty() {
        return Err(PluginError::Protocol(
            "non-success response may not contain proposals".into(),
        ));
    }
    let settings = state
        .plugins
        .get(&plugin.manifest.plugin.id)
        .ok_or_else(|| PluginError::Permission("plugin has not been enabled".into()))?;
    if response
        .proposals
        .iter()
        .any(|proposal| matches!(proposal, PluginProposal::AiGenerate { .. }))
        && (response.proposals.len() != 1
            || !matches!(&response.proposals[0], PluginProposal::AiGenerate { .. }))
    {
        return Err(PluginError::Protocol(
            "one local AI request must be returned alone per plugin invocation".into(),
        ));
    }
    for proposal in &response.proposals {
        let capability = proposal.capability();
        if !command.requires.contains(&capability)
            || !plugin.manifest.permissions.iter().any(|permission| {
                permission.capability == capability && settings.grants.contains(permission)
            })
        {
            return Err(PluginError::Permission(format!(
                "command is not granted capability '{capability}'"
            )));
        }
        if let PluginProposal::AiGenerate {
            model,
            instruction,
            source_text,
        } = proposal
        {
            if model.trim().is_empty() || model.len() > 128 || model.contains('\0') {
                return Err(PluginError::Protocol(
                    "AI model name must contain 1–128 bytes and no NUL".into(),
                ));
            }
            if instruction.trim().is_empty()
                || instruction.len() > 16 * 1024
                || instruction.contains('\0')
            {
                return Err(PluginError::Protocol(
                    "AI instruction must contain 1–16384 bytes and no NUL".into(),
                ));
            }
            if source_text.len() > 192 * 1024 || source_text.contains('\0') {
                return Err(PluginError::Protocol(
                    "AI source must be at most 192 KiB and contain no NUL".into(),
                ));
            }
            continue;
        }
        let (project_id, expected_project_revision) = match proposal {
            PluginProposal::AiGenerate { .. } => unreachable!("AI requests are validated above"),
            PluginProposal::InsertText {
                project_id,
                expected_project_revision,
                ..
            }
            | PluginProposal::ReplaceText {
                project_id,
                expected_project_revision,
                ..
            }
            | PluginProposal::CreateCharacter {
                project_id,
                expected_project_revision,
                ..
            }
            | PluginProposal::UpdateCharacter {
                project_id,
                expected_project_revision,
                ..
            }
            | PluginProposal::SetCustomMetadata {
                project_id,
                expected_project_revision,
                ..
            }
            | PluginProposal::AssociateCharacter {
                project_id,
                expected_project_revision,
                ..
            }
            | PluginProposal::AssociateCharacters {
                project_id,
                expected_project_revision,
                ..
            }
            | PluginProposal::SetCharacterRelationship {
                project_id,
                expected_project_revision,
                ..
            }
            | PluginProposal::CreateOutlineItem {
                project_id,
                expected_project_revision,
                ..
            }
            | PluginProposal::MoveOutlineSelection {
                project_id,
                expected_project_revision,
                ..
            }
            | PluginProposal::DuplicateOutlineSelection {
                project_id,
                expected_project_revision,
                ..
            }
            | PluginProposal::ConvertOutlineSelection {
                project_id,
                expected_project_revision,
                ..
            } => (project_id, expected_project_revision),
        };
        if invocation.context.project_id.as_deref() != Some(project_id)
            || invocation.context.project_revision.as_deref() != Some(expected_project_revision)
        {
            return Err(PluginError::Protocol(
                "proposal does not target the captured project revision".into(),
            ));
        }
        if let PluginProposal::AssociateCharacter { scene_id, .. } = proposal
            && invocation.context.scene_id.as_deref() != Some(scene_id)
        {
            return Err(PluginError::Protocol(
                "association proposal does not target the captured scene".into(),
            ));
        }
        if let PluginProposal::AssociateCharacters {
            scene_id,
            character_ids,
            ..
        } = proposal
        {
            if invocation.context.scene_id.as_deref() != Some(scene_id) {
                return Err(PluginError::Protocol(
                    "association batch does not target the captured Scene".into(),
                ));
            }
            let mut ids = BTreeSet::new();
            if character_ids.is_empty()
                || character_ids.len() > 100
                || !character_ids.iter().all(|id| ids.insert(id))
            {
                return Err(PluginError::Protocol(
                    "Character association batches must contain 1–100 unique Character IDs".into(),
                ));
            }
        }
        if let PluginProposal::UpdateCharacter { character_id, .. } = proposal
            && invocation
                .context
                .values
                .get("character_id")
                .and_then(serde_json::Value::as_str)
                != Some(character_id)
        {
            return Err(PluginError::Protocol(
                "Character update proposal does not target the captured Character".into(),
            ));
        }
        if let PluginProposal::SetCustomMetadata {
            owner_kind,
            owner_id,
            field_id,
            value,
            ..
        } = proposal
        {
            if !matches!(
                owner_kind.as_str(),
                "book" | "section" | "chapter" | "scene" | "character"
            ) {
                return Err(PluginError::Protocol(
                    "metadata owner kind is not supported".into(),
                ));
            }
            for (label, identity) in [("owner", owner_id), ("field", field_id)] {
                uuid::Uuid::parse_str(identity).map_err(|_| {
                    PluginError::Protocol(format!("metadata {label} identity must be a WIDE UUID"))
                })?;
            }
            if invocation
                .context
                .values
                .get("metadata_owner_kind")
                .and_then(serde_json::Value::as_str)
                != Some(owner_kind)
                || invocation
                    .context
                    .values
                    .get("metadata_owner_id")
                    .and_then(serde_json::Value::as_str)
                    != Some(owner_id)
            {
                return Err(PluginError::Protocol(
                    "custom metadata proposal does not target the captured selected entity".into(),
                ));
            }
            if value.as_ref().is_some_and(|value| {
                serde_json::to_vec(value).map_or(true, |encoded| encoded.len() > 16 * 1024)
            }) {
                return Err(PluginError::Protocol(
                    "custom metadata value exceeds 16 KiB".into(),
                ));
            }
        }
        if let PluginProposal::CreateCharacter { name, fields, .. } = proposal {
            validate_character_proposal(name, fields)?;
        }
        if let PluginProposal::UpdateCharacter {
            character_id,
            fields,
            ..
        } = proposal
        {
            uuid::Uuid::parse_str(character_id).map_err(|_| {
                PluginError::Protocol(
                    "Character update target must be a WIDE Character UUID".into(),
                )
            })?;
            if fields.is_empty() {
                return Err(PluginError::Protocol(
                    "Character update must contain at least one field".into(),
                ));
            }
            validate_character_proposal("Existing Character", fields)?;
        }
        if let PluginProposal::CreateOutlineItem {
            kind,
            title,
            synopsis,
            ..
        } = proposal
        {
            if !matches!(kind.as_str(), "section" | "chapter") {
                return Err(PluginError::Protocol(
                    "outline proposal kind must be section or chapter".into(),
                ));
            }
            if title.trim().is_empty() || title.trim().len() > 256 || title.contains('\0') {
                return Err(PluginError::Protocol(
                    "outline proposal title must contain 1–256 bytes and no NUL".into(),
                ));
            }
            if synopsis
                .as_ref()
                .is_some_and(|value| value.len() > 64 * 1024 || value.contains('\0'))
            {
                return Err(PluginError::Protocol(
                    "outline proposal synopsis exceeds 64 KiB or contains NUL".into(),
                ));
            }
        }
        if let PluginProposal::SetCharacterRelationship {
            source_character_id,
            target_character_id,
            public_relationship,
            private_attitude,
            hidden_agenda,
            leverage,
            trust,
            notes,
            ..
        } = proposal
        {
            let source = uuid::Uuid::parse_str(source_character_id).map_err(|_| {
                PluginError::Protocol("relationship source must be a Character UUID".into())
            })?;
            let target = uuid::Uuid::parse_str(target_character_id).map_err(|_| {
                PluginError::Protocol("relationship target must be a Character UUID".into())
            })?;
            if source == target {
                return Err(PluginError::Protocol(
                    "a Character cannot have a relationship with itself".into(),
                ));
            }
            if trust.is_some_and(|value| !(-100..=100).contains(&value)) {
                return Err(PluginError::Protocol(
                    "relationship trust must be between -100 and 100".into(),
                ));
            }
            for field in [
                public_relationship,
                private_attitude,
                hidden_agenda,
                leverage,
                notes,
            ] {
                if field.len() > 64 * 1024 || field.contains('\0') {
                    return Err(PluginError::Protocol(
                        "relationship fields must not exceed 64 KiB or contain NUL".into(),
                    ));
                }
            }
        }
        if let PluginProposal::ReplaceText {
            start_byte,
            end_byte,
            ..
        } = proposal
        {
            let captured_start = invocation
                .context
                .values
                .get("selection_start_byte")
                .and_then(serde_json::Value::as_u64)
                .and_then(|value| usize::try_from(value).ok());
            let captured_end = invocation
                .context
                .values
                .get("selection_end_byte")
                .and_then(serde_json::Value::as_u64)
                .and_then(|value| usize::try_from(value).ok());
            if captured_start != Some(*start_byte)
                || captured_end != Some(*end_byte)
                || start_byte >= end_byte
            {
                return Err(PluginError::Protocol(
                    "replacement proposal does not match the captured non-empty selection".into(),
                ));
            }
        }
        if let PluginProposal::CreateOutlineItem { parent_id, .. } = proposal
            && invocation
                .context
                .values
                .get("outline_parent_id")
                .and_then(serde_json::Value::as_str)
                != Some(parent_id)
        {
            return Err(PluginError::Protocol(
                "outline proposal does not target the captured parent".into(),
            ));
        }
        if let PluginProposal::MoveOutlineSelection {
            item_id, direction, ..
        } = proposal
        {
            let selected = invocation
                .context
                .values
                .get("outline_selected_item_id")
                .and_then(serde_json::Value::as_str);
            if selected != Some(item_id.as_str())
                || !matches!(direction.as_str(), "earlier" | "later")
            {
                return Err(PluginError::Protocol(
                    "Outline movement must target the captured selection and use earlier or later direction".into(),
                ));
            }
            let (kind, identity) = item_id.split_once(':').ok_or_else(|| {
                PluginError::Protocol("Outline movement target is malformed".into())
            })?;
            if !matches!(kind, "section" | "chapter" | "scene")
                || uuid::Uuid::parse_str(identity).is_err()
            {
                return Err(PluginError::Protocol(
                    "Outline movement target must be an active Section, Chapter, or Scene identity"
                        .into(),
                ));
            }
        }
        if let PluginProposal::DuplicateOutlineSelection { item_id, .. } = proposal {
            let selected = invocation
                .context
                .values
                .get("outline_selected_item_id")
                .and_then(serde_json::Value::as_str);
            if selected != Some(item_id.as_str()) {
                return Err(PluginError::Protocol(
                    "Outline duplication must target the captured selection".into(),
                ));
            }
            let (kind, identity) = item_id.split_once(':').ok_or_else(|| {
                PluginError::Protocol("Outline duplication target is malformed".into())
            })?;
            if !matches!(kind, "section" | "chapter") || uuid::Uuid::parse_str(identity).is_err() {
                return Err(PluginError::Protocol(
                    "Outline duplication requires an active Section or Chapter identity".into(),
                ));
            }
        }
        if let PluginProposal::ConvertOutlineSelection {
            item_id,
            target_kind,
            ..
        } = proposal
        {
            let selected = invocation
                .context
                .values
                .get("outline_selected_item_id")
                .and_then(serde_json::Value::as_str);
            if selected != Some(item_id.as_str()) {
                return Err(PluginError::Protocol(
                    "Outline conversion must target the captured selection".into(),
                ));
            }
            let (kind, identity) = item_id.split_once(':').ok_or_else(|| {
                PluginError::Protocol("Outline conversion target is malformed".into())
            })?;
            if !matches!(kind, "section" | "chapter")
                || !matches!(target_kind.as_str(), "section" | "chapter")
                || kind == target_kind
                || uuid::Uuid::parse_str(identity).is_err()
            {
                return Err(PluginError::Protocol(
                    "Outline conversion requires a selected Section or Chapter and a different Section/Chapter target kind".into(),
                ));
            }
        }
        if let PluginProposal::InsertText {
            buffer_id,
            expected_revision,
            byte_offset: _,
            text,
            ..
        }
        | PluginProposal::ReplaceText {
            buffer_id,
            expected_revision,
            start_byte: _,
            end_byte: _,
            text,
            ..
        } = proposal
        {
            if invocation.context.buffer_id.as_deref() != Some(buffer_id)
                || invocation.context.document_revision.as_deref() != Some(expected_revision)
            {
                return Err(PluginError::Protocol(
                    "manuscript proposal does not target the invocation buffer revision".into(),
                ));
            }
            if text.len() > 256 * 1024 || text.contains('\0') {
                return Err(PluginError::Protocol(
                    "manuscript proposal exceeds limits or contains NUL".into(),
                ));
            }
        }
    }
    if response.proposals.len() > 1 {
        match response.proposals.first() {
            Some(PluginProposal::CreateOutlineItem {
                project_id,
                expected_project_revision,
                parent_id,
                ..
            }) => {
                if response.proposals.len() > 100
                    || !response.proposals.iter().all(|proposal| {
                        matches!(
                            proposal,
                            PluginProposal::CreateOutlineItem {
                                project_id: proposal_project_id,
                                expected_project_revision: proposal_revision,
                                parent_id: proposal_parent_id,
                                ..
                            } if proposal_project_id == project_id
                                && proposal_revision == expected_project_revision
                                && proposal_parent_id == parent_id
                        )
                    })
                {
                    return Err(PluginError::Protocol(
                        "outline batches must contain at most 100 items with the same project revision and parent".into(),
                    ));
                }
            }
            Some(PluginProposal::CreateCharacter {
                project_id,
                expected_project_revision,
                ..
            }) => {
                let mut names = BTreeSet::new();
                if response.proposals.len() > 100
                    || !response.proposals.iter().all(|proposal| {
                        if let PluginProposal::CreateCharacter {
                            project_id: proposal_project_id,
                            expected_project_revision: proposal_revision,
                            name,
                            ..
                        } = proposal
                        {
                            project_id == proposal_project_id
                                && expected_project_revision == proposal_revision
                                && names.insert(name.trim().to_lowercase())
                        } else {
                            false
                        }
                    })
                {
                    return Err(PluginError::Protocol(
                        "Character batches must contain at most 100 unique names at one captured project revision".into(),
                    ));
                }
            }
            Some(PluginProposal::AssociateCharacters {
                project_id,
                expected_project_revision,
                scene_id,
                ..
            }) => {
                let mut ids = BTreeSet::new();
                let total_ids = response
                    .proposals
                    .iter()
                    .filter_map(|proposal| match proposal {
                        PluginProposal::AssociateCharacters { character_ids, .. } => {
                            Some(character_ids.len())
                        }
                        _ => None,
                    })
                    .sum::<usize>();
                if response.proposals.len() > 100
                    || total_ids > 100
                    || !response.proposals.iter().all(|proposal| {
                        if let PluginProposal::AssociateCharacters {
                            project_id: proposal_project_id,
                            expected_project_revision: proposal_revision,
                            scene_id: proposal_scene_id,
                            character_ids,
                        } = proposal
                        {
                            project_id == proposal_project_id
                                && expected_project_revision == proposal_revision
                                && scene_id == proposal_scene_id
                                && !character_ids.is_empty()
                                && character_ids.iter().all(|id| ids.insert(id))
                        } else {
                            false
                        }
                    })
                {
                    return Err(PluginError::Protocol(
                        "association batches must contain at most 100 unique Characters for one Scene and project revision".into(),
                    ));
                }
            }
            Some(PluginProposal::SetCharacterRelationship {
                project_id,
                expected_project_revision,
                ..
            }) => {
                let mut pairs = BTreeSet::new();
                if response.proposals.len() > 100
                    || !response.proposals.iter().all(|proposal| {
                        if let PluginProposal::SetCharacterRelationship {
                            project_id: proposal_project_id,
                            expected_project_revision: proposal_revision,
                            source_character_id,
                            target_character_id,
                            ..
                        } = proposal
                        {
                            project_id == proposal_project_id
                                && expected_project_revision == proposal_revision
                                && pairs.insert((source_character_id, target_character_id))
                        } else {
                            false
                        }
                    })
                {
                    return Err(PluginError::Protocol(
                        "relationship batches must contain at most 100 unique directed pairs at one captured project revision".into(),
                    ));
                }
            }
            _ => {
                return Err(PluginError::Protocol(
                    "multi-item responses must be a homogeneous Character, association, relationship, or outline batch".into(),
                ));
            }
        }
    }
    Ok(response)
}

impl PluginProposal {
    pub fn capability(&self) -> String {
        match self {
            Self::AiGenerate { .. } => "ai.generate".into(),
            Self::InsertText { .. } => "manuscript.insert".into(),
            Self::ReplaceText { .. } => "manuscript.replace".into(),
            Self::CreateCharacter { .. } => "character.create".into(),
            Self::UpdateCharacter { .. } => "character.update".into(),
            Self::SetCustomMetadata { .. } => "metadata.write".into(),
            Self::AssociateCharacter { .. } => "association.create".into(),
            Self::AssociateCharacters { .. } => "association.create".into(),
            Self::CreateOutlineItem { .. } => "outline.create".into(),
            Self::MoveOutlineSelection { .. } => "outline.move".into(),
            Self::DuplicateOutlineSelection { .. } => "outline.duplicate".into(),
            Self::ConvertOutlineSelection { .. } => "outline.convert".into(),
            Self::SetCharacterRelationship { .. } => "character.relationship.write".into(),
        }
    }
}

fn validate_character_proposal(
    name: &str,
    fields: &BTreeMap<String, serde_json::Value>,
) -> Result<(), PluginError> {
    if name.trim().is_empty() || name.trim().len() > 256 {
        return Err(PluginError::Protocol(
            "Character proposal name must contain 1–256 bytes".into(),
        ));
    }
    if fields.len() > 24 {
        return Err(PluginError::Protocol(
            "Character proposal has too many fields".into(),
        ));
    }
    const TEXT_FIELDS: &[&str] = &[
        "preferred_name",
        "description",
        "background",
        "goals",
        "motivations",
        "secrets",
        "internal_conflict",
        "external_conflict",
        "status",
        "role",
        "public_mask",
        "vulnerability",
        "moral_boundary",
        "notes",
        "primary_plotline_id",
    ];
    for (key, value) in fields {
        if key == "aliases" {
            let Some(aliases) = value.as_array() else {
                return Err(PluginError::Protocol(
                    "Character aliases must be a list of strings".into(),
                ));
            };
            if aliases.len() > 64
                || aliases.iter().any(|alias| {
                    alias
                        .as_str()
                        .is_none_or(|text| text.trim().is_empty() || text.len() > 256)
                })
            {
                return Err(PluginError::Protocol(
                    "Character aliases must contain at most 64 non-empty strings of 256 bytes or fewer".into(),
                ));
            }
            continue;
        }
        if !TEXT_FIELDS.contains(&key.as_str()) {
            return Err(PluginError::Protocol(format!(
                "unsupported Character proposal field '{key}'"
            )));
        }
        if key == "primary_plotline_id" && value.is_null() {
            continue;
        }
        let Some(text) = value.as_str() else {
            return Err(PluginError::Protocol(format!(
                "Character field '{key}' must be a string"
            )));
        };
        if text.len() > 16 * 1024 || text.contains('\0') {
            return Err(PluginError::Protocol(format!(
                "Character field '{key}' exceeds limits or contains NUL"
            )));
        }
    }
    if let Some(role) = fields.get("role").and_then(serde_json::Value::as_str)
        && !matches!(role, "major" | "supporting" | "walk_on")
    {
        return Err(PluginError::Protocol(
            "Character role must be major, supporting, or walk_on".into(),
        ));
    }
    if let Some(plotline) = fields
        .get("primary_plotline_id")
        .and_then(serde_json::Value::as_str)
        && uuid::Uuid::parse_str(plotline).is_err()
    {
        return Err(PluginError::Protocol(
            "primary_plotline_id must be a WIDE plotline identity".into(),
        ));
    }
    Ok(())
}

pub fn run_plugin(
    plugin: &InstalledPlugin,
    settings: &PluginSettings,
    invocation: &PluginInvocation,
    plugin_data_dir: &Path,
    config: RunnerConfig,
    cancellation: &CancellationToken,
) -> Result<PluginExecution, PluginError> {
    if !settings.enabled {
        return Err(PluginError::Permission("plugin is disabled".into()));
    }
    if settings.reviewed_manifest_fingerprint != plugin.manifest_fingerprint {
        return Err(PluginError::Permission(
            "plugin manifest changed; review its permissions before invoking commands".into(),
        ));
    }
    if config.isolation == IsolationMode::TrustedUnsandboxed && !settings.trusted_unsandboxed {
        return Err(PluginError::Permission(
            "unsandboxed execution requires an explicit trust decision".into(),
        ));
    }
    if config.terminal_mode == PluginTerminalMode::ControllingTerminal
        && config.isolation != IsolationMode::TrustedUnsandboxed
    {
        return Err(PluginError::SandboxUnavailable(
            "interactive plugins need a controlling terminal and must be explicitly trusted for unsandboxed execution".into(),
        ));
    }
    if invocation.api_version != HOST_API_VERSION {
        return Err(PluginError::Protocol(
            "request API version is unsupported".into(),
        ));
    }
    let request =
        serde_json::to_vec(invocation).map_err(|error| PluginError::Protocol(error.to_string()))?;
    if request.len() > MAX_REQUEST_BYTES {
        return Err(PluginError::Protocol("request exceeds size limit".into()));
    }
    fs::create_dir_all(plugin_data_dir)?;
    reject_symlink_path(plugin_data_dir, "plugin data")?;
    let sandboxed = config.isolation == IsolationMode::Required;
    let mut command = build_command(plugin, plugin_data_dir, config.isolation)?;
    command
        .current_dir(&plugin.root)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("WIDE_PLUGIN_API_VERSION", HOST_API_VERSION.to_string())
        .env(
            "WIDE_PLUGIN_DATA_DIR",
            if sandboxed {
                "/plugin-data"
            } else {
                plugin_data_dir.to_str().ok_or_else(|| {
                    PluginError::State("plugin data path is not valid UTF-8".into())
                })?
            },
        )
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command.spawn()?;
    #[cfg(unix)]
    let _terminal_foreground = if config.terminal_mode == PluginTerminalMode::ControllingTerminal {
        match TerminalForeground::take(child.id() as libc::pid_t) {
            Ok(guard) => Some(guard),
            Err(error) => {
                terminate_child(&mut child);
                let _ = child.wait();
                return Err(PluginError::Io(error));
            }
        }
    } else {
        None
    };
    #[cfg(not(unix))]
    if config.terminal_mode == PluginTerminalMode::ControllingTerminal {
        terminate_child(&mut child);
        let _ = child.wait();
        return Err(PluginError::SandboxUnavailable(
            "controlling-terminal handoff is not implemented on this platform".into(),
        ));
    }
    let stdin = child
        .stdin
        .take()
        .ok_or_else(|| PluginError::Protocol("plugin stdin was unavailable".into()))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| PluginError::Protocol("plugin stdout was unavailable".into()))?;
    let mut stderr = child
        .stderr
        .take()
        .ok_or_else(|| PluginError::Protocol("plugin stderr was unavailable".into()))?;
    let writer = std::thread::spawn(move || {
        let mut stdin = stdin;
        let result = stdin.write_all(&request);
        let _ = stdin.write_all(b"\n");
        result
    });
    let limit = config.max_response_bytes;
    let stdout_reader = std::thread::spawn(move || read_limited(&mut stdout, limit));
    let stderr_reader =
        std::thread::spawn(move || read_limited(&mut stderr, config.max_stderr_bytes));
    let started = Instant::now();
    let status = loop {
        if cancellation.is_cancelled() {
            terminate_child(&mut child);
            let _ = child.wait();
            let _ = writer.join();
            let _ = stdout_reader.join();
            let _ = stderr_reader.join();
            return Err(PluginError::Cancelled);
        }
        if started.elapsed() >= config.timeout {
            terminate_child(&mut child);
            let _ = child.wait();
            let _ = writer.join();
            let _ = stdout_reader.join();
            let _ = stderr_reader.join();
            return Err(PluginError::Timeout);
        }
        if let Some(status) = child.try_wait()? {
            break status;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    // A plugin can leave descendants holding the protocol pipes after its
    // main process exits. They belong to the dedicated process group, so
    // close that group before joining readers.
    terminate_process_group(child.id());
    let write_result = writer
        .join()
        .map_err(|_| PluginError::Protocol("plugin request writer panicked".into()))?;
    if let Err(error) = write_result
        && status.success()
    {
        return Err(PluginError::Io(error));
    }
    let stdout = stdout_reader
        .join()
        .map_err(|_| PluginError::Protocol("plugin stdout reader panicked".into()))??;
    let stderr = stderr_reader
        .join()
        .map_err(|_| PluginError::Protocol("plugin stderr reader panicked".into()))??;
    if stdout.len() > config.max_response_bytes || stderr.len() > config.max_stderr_bytes {
        return Err(PluginError::OutputLimit);
    }
    if !status.success() {
        return Err(PluginError::Exit(status.to_string()));
    }
    let response = serde_json::from_slice::<PluginResponse>(&stdout)
        .map_err(|error| PluginError::Protocol(format!("invalid JSON response: {error}")))?;
    Ok(PluginExecution {
        response,
        diagnostic_stderr: String::from_utf8_lossy(&stderr).into_owned(),
        elapsed: started.elapsed(),
    })
}

#[derive(Clone, Debug)]
pub struct RunnerConfig {
    pub timeout: Duration,
    pub max_response_bytes: usize,
    pub max_stderr_bytes: usize,
    pub isolation: IsolationMode,
    pub terminal_mode: PluginTerminalMode,
}

impl Default for RunnerConfig {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(10),
            max_response_bytes: DEFAULT_MAX_RESPONSE_BYTES,
            max_stderr_bytes: 64 * 1024,
            isolation: IsolationMode::Required,
            terminal_mode: PluginTerminalMode::ProtocolOnly,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginTerminalMode {
    /// Plugin interaction is entirely through the versioned JSON protocol.
    ProtocolOnly,
    /// Temporarily place the child process group in the controlling terminal
    /// foreground. Plugins must still use the JSON pipes for IPC; interactive
    /// terminal applications may open `/dev/tty` for their own UI.
    ControllingTerminal,
}

#[cfg(unix)]
struct TerminalForeground {
    terminal: std::fs::File,
    previous_group: libc::pid_t,
}

#[cfg(unix)]
impl TerminalForeground {
    fn take(child_group: libc::pid_t) -> std::io::Result<Self> {
        let terminal = OpenOptions::new().read(true).write(true).open("/dev/tty")?;
        let descriptor = terminal.as_raw_fd();
        // SAFETY: tcgetpgrp only observes the foreground process group of the
        // open controlling terminal and does not retain the file descriptor.
        let previous_group = unsafe { libc::tcgetpgrp(descriptor) };
        if previous_group < 0 {
            return Err(std::io::Error::last_os_error());
        }
        set_terminal_foreground(descriptor, child_group)?;
        Ok(Self {
            terminal,
            previous_group,
        })
    }
}

#[cfg(unix)]
impl Drop for TerminalForeground {
    fn drop(&mut self) {
        let _ = set_terminal_foreground(self.terminal.as_raw_fd(), self.previous_group);
    }
}

#[cfg(unix)]
fn set_terminal_foreground(
    descriptor: libc::c_int,
    process_group: libc::pid_t,
) -> std::io::Result<()> {
    // tcsetpgrp raises SIGTTOU when its caller is in a background group. The
    // WIDE parent is intentionally backgrounded while the plugin owns the
    // terminal, so ignore and restore the prior disposition only around this
    // single controlling-terminal operation.
    // SAFETY: both sigaction structures are initialized before use and the
    // previous disposition is restored immediately after tcsetpgrp.
    unsafe {
        let mut ignore: libc::sigaction = std::mem::zeroed();
        ignore.sa_sigaction = libc::SIG_IGN;
        libc::sigemptyset(&mut ignore.sa_mask);
        let mut previous: libc::sigaction = std::mem::zeroed();
        if libc::sigaction(libc::SIGTTOU, &ignore, &mut previous) != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let result = libc::tcsetpgrp(descriptor, process_group);
        let operation_error = (result != 0).then(std::io::Error::last_os_error);
        let restore_result = libc::sigaction(libc::SIGTTOU, &previous, std::ptr::null_mut());
        if let Some(error) = operation_error {
            return Err(error);
        }
        if restore_result != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IsolationMode {
    Required,
    /// Only valid after an explicit author trust decision. The process has
    /// normal user OS access; IPC grants are not an OS sandbox.
    TrustedUnsandboxed,
}

#[derive(Clone, Debug)]
pub struct PluginExecution {
    pub response: PluginResponse,
    pub diagnostic_stderr: String,
    pub elapsed: Duration,
}

#[derive(Clone, Default)]
pub struct CancellationToken(Arc<AtomicBool>);

impl CancellationToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

pub fn save_state(path: &Path, state: &PluginState) -> Result<(), PluginError> {
    if state.version != 1 {
        return Err(PluginError::State(format!(
            "cannot save unsupported plugin-state version {}",
            state.version
        )));
    }
    reject_symlink_path(path, "plugin state")?;
    let parent = path
        .parent()
        .ok_or_else(|| PluginError::State("state path has no parent".into()))?;
    fs::create_dir_all(parent)?;
    let text =
        toml::to_string_pretty(state).map_err(|error| PluginError::State(error.to_string()))?;
    let temporary = parent.join(format!(".plugins-{}.tmp", uuid::Uuid::new_v4()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    let mut file = options.open(&temporary)?;
    if let Err(error) = (|| -> std::io::Result<()> {
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temporary, path)?;
        if let Ok(directory) = fs::File::open(parent) {
            let _ = directory.sync_all();
        }
        Ok(())
    })() {
        let _ = fs::remove_file(temporary);
        return Err(error.into());
    }
    Ok(())
}

pub fn load_state(path: &Path) -> Result<PluginState, PluginError> {
    reject_symlink_path(path, "plugin state")?;
    let text = fs::read_to_string(path)?;
    let state: PluginState =
        toml::from_str(&text).map_err(|error| PluginError::State(error.to_string()))?;
    if state.version != 1 {
        return Err(PluginError::State(format!(
            "unsupported plugin-state version {}",
            state.version
        )));
    }
    Ok(state)
}

fn reject_symlink_path(path: &Path, label: &str) -> Result<(), PluginError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(PluginError::State(format!(
            "{label} path may not be a symbolic link"
        ))),
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn build_command(
    plugin: &InstalledPlugin,
    plugin_data_dir: &Path,
    isolation: IsolationMode,
) -> Result<Command, PluginError> {
    let entrypoint = plugin.root.join(&plugin.manifest.plugin.entrypoint);
    match isolation {
        IsolationMode::TrustedUnsandboxed => Ok(runtime_command(plugin, &entrypoint)),
        IsolationMode::Required => {
            #[cfg(target_os = "linux")]
            {
                let bwrap = find_executable("bwrap").ok_or_else(|| {
                    PluginError::SandboxUnavailable("bubblewrap (bwrap) is not installed".into())
                })?;
                let mut command = Command::new(bwrap);
                command.args([
                    "--die-with-parent",
                    "--new-session",
                    "--unshare-all",
                    "--ro-bind",
                    "/usr",
                    "/usr",
                ]);
                for path in ["/bin", "/lib", "/lib64", "/etc"] {
                    if Path::new(path).exists() {
                        command.args(["--ro-bind", path, path]);
                    }
                }
                command.args(["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]);
                command.args(["--dir", "/plugin"]);
                command.args([
                    "--ro-bind",
                    plugin.root.to_str().ok_or_else(|| {
                        PluginError::Manifest("plugin path is not valid UTF-8".into())
                    })?,
                    "/plugin",
                ]);
                fs::create_dir_all(plugin_data_dir)?;
                command.arg("--dir").arg("/plugin-data");
                command.args([
                    "--bind",
                    plugin_data_dir.to_str().ok_or_else(|| {
                        PluginError::State("plugin data path is not valid UTF-8".into())
                    })?,
                    "/plugin-data",
                ]);
                command.arg("--chdir").arg("/plugin");
                command.arg("--");
                match plugin.manifest.plugin.runtime {
                    PluginRuntime::Python3 => {
                        command.arg("python3").arg(format!(
                            "/plugin/{}",
                            plugin.manifest.plugin.entrypoint.display()
                        ));
                    }
                    PluginRuntime::Executable => {
                        command.arg(format!(
                            "/plugin/{}",
                            plugin.manifest.plugin.entrypoint.display()
                        ));
                    }
                }
                command.args(&plugin.manifest.plugin.arguments);
                Ok(command)
            }
            #[cfg(not(target_os = "linux"))]
            {
                let _ = (plugin, plugin_data_dir, entrypoint);
                Err(PluginError::SandboxUnavailable(
                    "no supported OS sandbox runner is available on this platform".into(),
                ))
            }
        }
    }
}

fn runtime_command(plugin: &InstalledPlugin, entrypoint: &Path) -> Command {
    let mut command = match plugin.manifest.plugin.runtime {
        PluginRuntime::Python3 => {
            let mut command = Command::new("python3");
            command.arg(entrypoint);
            command
        }
        PluginRuntime::Executable => Command::new(entrypoint),
    };
    command.args(&plugin.manifest.plugin.arguments);
    command
}

fn read_limited(reader: &mut impl Read, limit: usize) -> Result<Vec<u8>, PluginError> {
    let limit = limit.saturating_add(1);
    let mut bytes = Vec::with_capacity(limit.min(16 * 1024));
    reader.take(limit as u64).read_to_end(&mut bytes)?;
    if bytes.len() > limit.saturating_sub(1) {
        return Err(PluginError::OutputLimit);
    }
    Ok(bytes)
}

fn terminate_child(child: &mut Child) {
    #[cfg(unix)]
    {
        terminate_process_group(child.id());
    }
    let _ = child.kill();
}

fn terminate_process_group(child_id: u32) {
    #[cfg(unix)]
    if let Ok(pid) = i32::try_from(child_id) {
        // The child is placed in a fresh process group before spawn so
        // descendants cannot outlive timeout/cancellation cleanup.
        unsafe { libc::kill(-pid, libc::SIGKILL) };
    }
    #[cfg(not(unix))]
    let _ = child_id;
}

fn validate_relative_path(path: &Path) -> Result<(), PluginError> {
    if path.as_os_str().is_empty()
        || path
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(PluginError::Manifest(
            "entry point must be a non-empty relative path without traversal".into(),
        ));
    }
    Ok(())
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 96
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || b".-_".contains(&byte)
        })
        && value.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
}

fn valid_capability(value: &str) -> bool {
    const NAMESPACES: &[&str] = &[
        "manuscript",
        "selection",
        "outline",
        "scene",
        "character",
        "relationship",
        "location",
        "plotline",
        "object",
        "chronology",
        "research",
        "metadata",
        "association",
        "attachment",
        "analytics",
        "ai",
        "project",
        "clipboard",
        "compile",
        "filesystem",
        "network",
        "ui",
    ];
    let mut parts = value.split('.');
    parts
        .next()
        .is_some_and(|namespace| NAMESPACES.contains(&namespace))
        && parts.all(valid_id)
        && value.contains('.')
}

fn valid_scope(value: &str) -> bool {
    matches!(
        value,
        "local_provider"
            | "selection"
            | "active_buffer"
            | "active_selection"
            | "active_scene"
            | "active_entity"
            | "selected_outline_parent"
            | "selected_outline_item"
            | "current_project"
            | "plugin_directory"
            | "plugin_data"
            | "user_selected_file"
    )
}

#[cfg(target_os = "linux")]
fn find_executable(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|directory| directory.join(name))
        .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest_text(entrypoint: &str) -> String {
        format!(
            r#"[plugin]
id = "example.writer"
name = "Example Writer"
version = "1.0.0"
api_version = 1
runtime = "python3"
entrypoint = "{entrypoint}"

[[commands]]
id = "insert-text"
label = "Insert Text"
contexts = ["manuscript"]
requires = ["manuscript.insert"]

[[permissions]]
capability = "manuscript.insert"
scope = "active_buffer"
reason = "Insert author-approved generated text"
"#
        )
    }

    fn synthetic_plugin(root: &Path, script: &str) -> InstalledPlugin {
        let directory = root.join("example-writer");
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join(MANIFEST_NAME), manifest_text("main.py")).unwrap();
        fs::write(directory.join("main.py"), script).unwrap();
        load_manifest(&directory).unwrap()
    }

    fn trusted_settings(plugin: &InstalledPlugin) -> PluginSettings {
        PluginSettings {
            enabled: true,
            trusted_unsandboxed: true,
            reviewed_manifest_fingerprint: plugin.manifest_fingerprint.clone(),
            ..PluginSettings::default()
        }
    }

    #[test]
    fn discovery_validates_api_and_does_not_execute_plugin_code() {
        let temp = tempfile::tempdir().unwrap();
        let plugin_dir = temp.path().join("plugins/example");
        fs::create_dir_all(&plugin_dir).unwrap();
        fs::write(plugin_dir.join("main.py"), "raise SystemExit(17)\n").unwrap();
        fs::write(plugin_dir.join(MANIFEST_NAME), manifest_text("main.py")).unwrap();
        let report = discover_plugins(plugin_dir.parent().unwrap()).unwrap();
        assert_eq!(report.plugins.len(), 1);
        assert!(report.errors.is_empty());
        let state_path = temp.path().join("plugins-state.toml");
        assert!(!state_path.exists());
    }

    #[test]
    fn api_v1_wire_types_keep_legacy_defaults_and_accept_additive_fields() {
        let invocation: PluginInvocation = serde_json::from_value(serde_json::json!({
            "api_version": 1,
            "invocation_id": "inv-1",
            "command_id": "read",
            "parameters": {},
            "context": {"values": {}, "future_context_field": true},
            "future_envelope_field": {"version": 2}
        }))
        .unwrap();
        assert_eq!(invocation.configuration, empty_object());
        assert!(invocation.context.project_id.is_none());

        let response: PluginResponse = serde_json::from_value(serde_json::json!({
            "api_version": 1,
            "status": "ok",
            "future_response_field": "safe-to-ignore"
        }))
        .unwrap();
        assert_eq!(response.status, PluginResponseStatus::Ok);
        assert_eq!(response.message, None);
        assert!(response.proposals.is_empty());
    }

    #[test]
    fn manifest_api_compatibility_selects_supported_host_version() {
        let temp = tempfile::tempdir().unwrap();
        let plugin_dir = temp.path().join("compatible");
        fs::create_dir_all(&plugin_dir).unwrap();
        fs::write(plugin_dir.join("main.py"), "pass\n").unwrap();
        let compatible = manifest_text("main.py").replace(
            "api_version = 1",
            "api_version = 2\ncompatible_api_versions = [1, 3]",
        );
        fs::write(plugin_dir.join(MANIFEST_NAME), compatible).unwrap();
        let plugin = load_manifest(&plugin_dir).unwrap();
        assert_eq!(plugin.manifest.plugin.api_version, 2);
        assert_eq!(plugin.manifest.plugin.compatible_api_versions, [1, 3]);

        let unsupported_dir = temp.path().join("unsupported");
        fs::create_dir_all(&unsupported_dir).unwrap();
        fs::write(unsupported_dir.join("main.py"), "pass\n").unwrap();
        fs::write(
            unsupported_dir.join(MANIFEST_NAME),
            manifest_text("main.py").replace("api_version = 1", "api_version = 2"),
        )
        .unwrap();
        assert!(load_manifest(&unsupported_dir).is_err());

        let duplicate_dir = temp.path().join("duplicate");
        fs::create_dir_all(&duplicate_dir).unwrap();
        fs::write(duplicate_dir.join("main.py"), "pass\n").unwrap();
        fs::write(
            duplicate_dir.join(MANIFEST_NAME),
            manifest_text("main.py").replace(
                "api_version = 1",
                "api_version = 2\ncompatible_api_versions = [1, 1]",
            ),
        )
        .unwrap();
        assert!(load_manifest(&duplicate_dir).is_err());
    }

    #[test]
    fn manifest_accepts_known_flat_menu_locations_and_rejects_unknown_ones() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("plugin");
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("main.py"), "pass\n").unwrap();
        let mut text = manifest_text("main.py");
        text = text.replace(
            "contexts = [\"manuscript\"]",
            "contexts = [\"manuscript\"]\nmenu = \"insert\"",
        );
        fs::write(directory.join(MANIFEST_NAME), &text).unwrap();
        let plugin = load_manifest(&directory).unwrap();
        assert_eq!(plugin.manifest.commands[0].menu.as_deref(), Some("insert"));

        fs::write(
            directory.join(MANIFEST_NAME),
            text.replace("menu = \"insert\"", "menu = \"unknown\""),
        )
        .unwrap();
        assert!(load_manifest(&directory).is_err());
    }

    #[test]
    fn documented_python_example_runs_read_and_validated_edit_through_host() {
        let temp = tempfile::tempdir().unwrap();
        let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/examples");
        let mut host = PluginHost::open(
            vec![examples],
            temp.path().join("config/plugins.toml"),
            temp.path().join("plugin-data"),
        )
        .unwrap();
        let permission = PermissionRequest {
            capability: "selection.read".into(),
            scope: "selection".into(),
            reason: "Count the passage selected by the author".into(),
        };
        let replace_permission = PermissionRequest {
            capability: "manuscript.replace".into(),
            scope: "active_selection".into(),
            reason: "Preview and propose changing the selected passage".into(),
        };
        host.review_permissions(
            "wide.example.selection-word-count",
            &BTreeSet::from([permission, replace_permission]),
            true,
        )
        .unwrap();
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "example-test".into(),
            command_id: "count-selection".into(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                values: BTreeMap::from([(
                    "selected_text".into(),
                    serde_json::json!("Four synthetic words here."),
                )]),
                ..ScopedContext::default()
            },
        };
        let result = host
            .invoke(
                "wide.example.selection-word-count",
                "count-selection",
                "manuscript",
                &invocation,
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            )
            .unwrap();
        assert_eq!(
            result.response.message.as_deref(),
            Some("Selected passage: 4 words")
        );
        assert!(result.response.proposals.is_empty());

        let selected = "Four synthetic words here.";
        let replacement_invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "example-replace-test".into(),
            command_id: "uppercase-selection".into(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                values: BTreeMap::from([
                    (
                        "selected_text".into(),
                        serde_json::Value::String(selected.into()),
                    ),
                    ("selection_start_byte".into(), serde_json::json!(7)),
                    (
                        "selection_end_byte".into(),
                        serde_json::json!(7 + selected.len()),
                    ),
                ]),
                project_id: Some("synthetic-project".into()),
                project_revision: Some("instance:12".into()),
                buffer_id: Some("synthetic-buffer".into()),
                document_revision: Some("7".into()),
                ..ScopedContext::default()
            },
        };
        let replacement = host
            .invoke(
                "wide.example.selection-word-count",
                "uppercase-selection",
                "manuscript",
                &replacement_invocation,
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            )
            .unwrap();
        let [
            PluginProposal::ReplaceText {
                project_id,
                expected_project_revision,
                buffer_id,
                expected_revision,
                start_byte,
                end_byte,
                text,
            },
        ] = replacement.response.proposals.as_slice()
        else {
            panic!("the example must return one validated replacement proposal")
        };
        assert_eq!(project_id, "synthetic-project");
        assert_eq!(expected_project_revision, "instance:12");
        assert_eq!(buffer_id, "synthetic-buffer");
        assert_eq!(expected_revision, "7");
        assert_eq!((*start_byte, *end_byte), (7, 7 + selected.len()));
        assert_eq!(text, "FOUR SYNTHETIC WORDS HERE.");
    }

    #[test]
    fn documented_character_dossier_example_runs_through_host() {
        let temp = tempfile::tempdir().unwrap();
        let example = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../plugins/examples/character-dossier-proposal");
        let plugin_root = temp.path().join("plugins/character-dossier-proposal");
        fs::create_dir_all(&plugin_root).unwrap();
        for file in ["plugin.toml", "main.py"] {
            fs::copy(example.join(file), plugin_root.join(file)).unwrap();
        }
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../plugins/sdk/python/wide_plugin_api.py"),
            plugin_root.join("wide_plugin_api.py"),
        )
        .unwrap();
        let mut host = PluginHost::open(
            vec![temp.path().join("plugins")],
            temp.path().join("config/plugins.toml"),
            temp.path().join("plugin-data"),
        )
        .unwrap();
        host.review_permissions(
            "wide.example.character-dossier-proposal",
            &BTreeSet::from([
                PermissionRequest {
                    capability: "character.create".into(),
                    scope: "current_project".into(),
                    reason: "Propose one new Character dossier for WIDE to validate and present"
                        .into(),
                },
                PermissionRequest {
                    capability: "character.read".into(),
                    scope: "current_project".into(),
                    reason: "Avoid proposing a duplicate canonical Character name".into(),
                },
                PermissionRequest {
                    capability: "plotline.read".into(),
                    scope: "current_project".into(),
                    reason: "Resolve an existing WIDE primary plotline by its display name".into(),
                },
            ]),
            true,
        )
        .unwrap();
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "character-dossier-example-test".into(),
            command_id: "prepare-character".into(),
            parameters: serde_json::json!({
                "name": "Mara Venn",
                "goal": "Find the missing survey",
                "primary_plotline": "The Crown"
            }),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("synthetic-project".into()),
                project_revision: Some("instance:23".into()),
                values: BTreeMap::from([
                    (
                        "characters".into(),
                        serde_json::json!([
                            {"id": "00000000-0000-0000-0000-000000000041", "full_name": "Ivo Sorn"}
                        ]),
                    ),
                    (
                        "plotlines".into(),
                        serde_json::json!({
                            "schema_version": 1,
                            "plotlines": [{"id": "00000000-0000-0000-0000-000000000042", "name": "The Crown", "scene_count": 3}]
                        }),
                    ),
                ]),
                ..ScopedContext::default()
            },
        };
        let result = host
            .invoke(
                "wide.example.character-dossier-proposal",
                "prepare-character",
                "characters",
                &invocation,
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            )
            .unwrap();

        assert_eq!(
            result.response.message.as_deref(),
            Some("Dossier prepared; WIDE will show it before any project change")
        );
        let [
            PluginProposal::CreateCharacter {
                project_id,
                expected_project_revision,
                name,
                fields,
            },
        ] = result.response.proposals.as_slice()
        else {
            panic!("the example must return one validated Character proposal")
        };
        assert_eq!(project_id, "synthetic-project");
        assert_eq!(expected_project_revision, "instance:23");
        assert_eq!(name, "Mara Venn");
        assert_eq!(
            fields.get("preferred_name"),
            Some(&serde_json::json!("Mara"))
        );
        assert_eq!(fields.get("role"), Some(&serde_json::json!("supporting")));
        assert_eq!(
            fields.get("goals"),
            Some(&serde_json::json!("Find the missing survey"))
        );
        assert_eq!(
            fields.get("primary_plotline_id"),
            Some(&serde_json::json!("00000000-0000-0000-0000-000000000042"))
        );

        let mut duplicate = invocation;
        duplicate.invocation_id = "character-dossier-example-duplicate-test".into();
        duplicate.parameters["name"] = serde_json::json!("Ivo Sorn");
        let duplicate_result = host
            .invoke(
                "wide.example.character-dossier-proposal",
                "prepare-character",
                "characters",
                &duplicate,
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            )
            .unwrap();
        assert_eq!(
            duplicate_result.response.status,
            PluginResponseStatus::Error
        );
        assert!(duplicate_result.response.proposals.is_empty());
        assert!(
            duplicate_result
                .response
                .message
                .as_deref()
                .is_some_and(|message| message.contains("already exists"))
        );
    }

    #[test]
    fn documented_local_ai_selection_example_uses_only_the_shared_broker() {
        let temp = tempfile::tempdir().unwrap();
        let example = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../plugins/examples/local-ai-selection-summary");
        let plugin_root = temp.path().join("plugins/local-ai-selection-summary");
        fs::create_dir_all(&plugin_root).unwrap();
        for file in ["plugin.toml", "main.py"] {
            fs::copy(example.join(file), plugin_root.join(file)).unwrap();
        }
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../plugins/sdk/python/wide_plugin_api.py"),
            plugin_root.join("wide_plugin_api.py"),
        )
        .unwrap();
        let mut host = PluginHost::open(
            vec![temp.path().join("plugins")],
            temp.path().join("config/plugins.toml"),
            temp.path().join("plugin-data"),
        )
        .unwrap();
        host.review_permissions(
            "wide.example.local-ai-selection-summary",
            &BTreeSet::from([
                PermissionRequest {
                    capability: "selection.read".into(),
                    scope: "selection".into(),
                    reason: "Prepare a summary of the passage explicitly selected by the author"
                        .into(),
                },
                PermissionRequest {
                    capability: "ai.generate".into(),
                    scope: "local_provider".into(),
                    reason: "Ask WIDE to broker an optional local-model summary after a second confirmation".into(),
                },
            ]),
            true,
        )
        .unwrap();
        let source = "A synthetic scene passage for the plugin contract test.";
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "local-ai-example-test".into(),
            command_id: "summarise-selection".into(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                values: BTreeMap::from([("selected_text".into(), source.into())]),
                ..ScopedContext::default()
            },
        };
        let result = host
            .invoke(
                "wide.example.local-ai-selection-summary",
                "summarise-selection",
                "manuscript",
                &invocation,
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            )
            .unwrap();
        assert_eq!(result.response.status, PluginResponseStatus::Ok);
        let [
            PluginProposal::AiGenerate {
                model,
                instruction,
                source_text,
            },
        ] = result.response.proposals.as_slice()
        else {
            panic!("the example must request exactly one WIDE-brokered AI operation")
        };
        assert_eq!(model, "local-default");
        assert!(instruction.contains("Summarise this passage"));
        assert_eq!(source_text, source);
        assert!(!result.response.proposals.iter().any(|proposal| {
            serde_json::to_value(proposal).is_ok_and(|value| value.to_string().contains("endpoint"))
        }));
    }

    #[test]
    fn discovery_rejects_entrypoint_traversal_and_duplicate_ids() {
        let temp = tempfile::tempdir().unwrap();
        let plugins = temp.path().join("plugins");
        fs::create_dir_all(plugins.join("first")).unwrap();
        fs::create_dir_all(plugins.join("second")).unwrap();
        for name in ["first", "second"] {
            fs::write(plugins.join(name).join("main.py"), "pass\n").unwrap();
            fs::write(
                plugins.join(name).join(MANIFEST_NAME),
                manifest_text("../outside.py"),
            )
            .unwrap();
        }
        let report = discover_plugins(&plugins).unwrap();
        assert!(report.plugins.is_empty());
        assert_eq!(report.errors.len(), 2);
        assert!(
            report
                .errors
                .iter()
                .all(|error| error.message.contains("relative path"))
        );
    }

    #[test]
    fn grants_are_default_deny_and_command_context_is_checked() {
        let temp = tempfile::tempdir().unwrap();
        let plugin = synthetic_plugin(temp.path(), "pass\n");
        let mut state = PluginState {
            version: 1,
            ..PluginState::default()
        };
        state.plugins.insert(
            plugin.manifest.plugin.id.clone(),
            PluginSettings {
                enabled: true,
                ..PluginSettings::default()
            },
        );
        assert!(validate_invocation(&plugin, &state, "insert-text", "manuscript").is_err());
        state
            .plugins
            .get_mut(&plugin.manifest.plugin.id)
            .unwrap()
            .grants
            .insert(plugin.manifest.permissions[0].clone());
        state
            .plugins
            .get_mut(&plugin.manifest.plugin.id)
            .unwrap()
            .reviewed_manifest_fingerprint = plugin.manifest_fingerprint.clone();
        assert!(validate_invocation(&plugin, &state, "insert-text", "characters").is_err());
        assert!(validate_invocation(&plugin, &state, "insert-text", "manuscript").is_ok());
    }

    #[test]
    fn response_actions_must_use_granted_capabilities_and_captured_buffer_revision() {
        let temp = tempfile::tempdir().unwrap();
        let plugin = synthetic_plugin(temp.path(), "pass\n");
        let mut state = PluginState {
            version: 1,
            ..PluginState::default()
        };
        state.plugins.insert(
            plugin.manifest.plugin.id.clone(),
            PluginSettings {
                enabled: true,
                grants: [plugin.manifest.permissions[0].clone()].into(),
                reviewed_manifest_fingerprint: plugin.manifest_fingerprint.clone(),
                ..PluginSettings::default()
            },
        );
        let command = &plugin.manifest.commands[0];
        let invocation = PluginInvocation {
            api_version: 1,
            invocation_id: "invoke-1".into(),
            command_id: command.id.clone(),
            parameters: serde_json::json!({}),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("project-a".into()),
                project_revision: Some("project-r1".into()),
                buffer_id: Some("buffer-a".into()),
                document_revision: Some("revision-3".into()),
                ..ScopedContext::default()
            },
        };
        let proposal = PluginProposal::InsertText {
            project_id: "project-a".into(),
            expected_project_revision: "project-r1".into(),
            buffer_id: "buffer-a".into(),
            expected_revision: "revision-3".into(),
            byte_offset: 4,
            text: "inserted".into(),
        };
        let response = PluginResponse {
            api_version: 1,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals: vec![proposal.clone()],
        };
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                response
            )
            .is_ok()
        );
        let stale = PluginResponse {
            api_version: 1,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals: vec![PluginProposal::InsertText {
                project_id: "project-a".into(),
                expected_project_revision: "project-r1".into(),
                buffer_id: "buffer-b".into(),
                expected_revision: "revision-3".into(),
                byte_offset: 4,
                text: "wrong buffer".into(),
            }],
        };
        assert!(
            validate_response(&plugin, &state, command, "manuscript", &invocation, stale).is_err()
        );
    }

    #[test]
    fn completed_async_response_is_rejected_after_plugin_permissions_are_revoked() {
        let temp = tempfile::tempdir().unwrap();
        let plugins_root = temp.path().join("plugins");
        let plugin_dir = plugins_root.join("example-writer");
        fs::create_dir_all(&plugin_dir).unwrap();
        fs::write(
            plugin_dir.join("main.py"),
            "import json\nprint(json.dumps({'api_version': 1, 'status': 'ok', 'proposals': [{'type': 'insert_text', 'project_id': 'project-a', 'expected_project_revision': 'r1', 'buffer_id': 'buffer-a', 'expected_revision': 'd1', 'byte_offset': 0, 'text': 'safe'}]}))\n",
        )
        .unwrap();
        fs::write(plugin_dir.join(MANIFEST_NAME), manifest_text("main.py")).unwrap();
        let mut host = PluginHost::open(
            vec![plugins_root],
            temp.path().join("config/plugins.toml"),
            temp.path().join("plugin-data"),
        )
        .unwrap();
        let plugin = host.plugin("example.writer").unwrap().clone();
        host.review_permissions(
            "example.writer",
            &BTreeSet::from([plugin.manifest.permissions[0].clone()]),
            true,
        )
        .unwrap();
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "revocation-race".into(),
            command_id: "insert-text".into(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("project-a".into()),
                project_revision: Some("r1".into()),
                buffer_id: Some("buffer-a".into()),
                document_revision: Some("d1".into()),
                ..ScopedContext::default()
            },
        };
        let execution = host
            .invoke(
                "example.writer",
                "insert-text",
                "manuscript",
                &invocation,
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            )
            .unwrap();
        assert_eq!(execution.response.proposals.len(), 1);

        host.revoke_permissions("example.writer").unwrap();
        let error = host
            .revalidate_completed_response(
                "example.writer",
                "insert-text",
                "manuscript",
                &invocation,
                execution.response,
            )
            .unwrap_err();
        assert!(matches!(error, PluginError::Permission(_)));
    }

    #[test]
    fn ai_generation_requires_separate_local_provider_grant_and_is_bounded() {
        let temp = tempfile::tempdir().unwrap();
        let mut plugin = synthetic_plugin(temp.path(), "pass\\n");
        let permission = PermissionRequest {
            capability: "ai.generate".into(),
            scope: "local_provider".into(),
            reason: "Generate a provisional local suggestion for the author".into(),
        };
        plugin.manifest.permissions = vec![permission.clone()];
        plugin.manifest.commands[0].requires = vec![permission.capability.clone()];
        let state = PluginState {
            version: 1,
            local_ai_model: None,
            uninstalled_plugins: BTreeSet::new(),
            plugins: [(
                plugin.manifest.plugin.id.clone(),
                PluginSettings {
                    enabled: true,
                    grants: [permission].into(),
                    reviewed_manifest_fingerprint: plugin.manifest_fingerprint.clone(),
                    ..PluginSettings::default()
                },
            )]
            .into(),
        };
        let command = &plugin.manifest.commands[0];
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "ai-test".into(),
            command_id: command.id.clone(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext::default(),
        };
        let response = PluginResponse {
            api_version: HOST_API_VERSION,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals: vec![PluginProposal::AiGenerate {
                model: "author-model".into(),
                instruction: "Offer a provisional summary".into(),
                source_text: "Synthetic source only".into(),
            }],
        };
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                response.clone()
            )
            .is_ok()
        );
        let mut repeated = response.clone();
        repeated.proposals.push(response.proposals[0].clone());
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                repeated
            )
            .is_err()
        );
        let mut oversized = response;
        let PluginProposal::AiGenerate { source_text, .. } = &mut oversized.proposals[0] else {
            unreachable!();
        };
        source_text.push_str(&"x".repeat(192 * 1024));
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                oversized
            )
            .is_err()
        );
    }

    #[test]
    fn replacement_proposal_must_match_the_exact_captured_nonempty_selection() {
        let temp = tempfile::tempdir().unwrap();
        let mut plugin = synthetic_plugin(temp.path(), "pass\\n");
        let permission = PermissionRequest {
            capability: "manuscript.replace".into(),
            scope: "active_selection".into(),
            reason: "Replace the exact selected passage after review".into(),
        };
        plugin.manifest.permissions.push(permission.clone());
        plugin.manifest.commands[0]
            .requires
            .push("manuscript.replace".into());
        let mut settings = trusted_settings(&plugin);
        settings
            .grants
            .extend(plugin.manifest.permissions.iter().cloned());
        let mut state = PluginState {
            version: 1,
            ..PluginState::default()
        };
        state
            .plugins
            .insert(plugin.manifest.plugin.id.clone(), settings);
        let command = &plugin.manifest.commands[0];
        let invocation = PluginInvocation {
            api_version: 1,
            invocation_id: "replace-invoke".into(),
            command_id: command.id.clone(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("project-a".into()),
                project_revision: Some("project-r1".into()),
                buffer_id: Some("buffer-a".into()),
                document_revision: Some("revision-3".into()),
                values: BTreeMap::from([
                    ("selection_start_byte".into(), serde_json::json!(4)),
                    ("selection_end_byte".into(), serde_json::json!(10)),
                ]),
                ..ScopedContext::default()
            },
        };
        let proposal = PluginProposal::ReplaceText {
            project_id: "project-a".into(),
            expected_project_revision: "project-r1".into(),
            buffer_id: "buffer-a".into(),
            expected_revision: "revision-3".into(),
            start_byte: 4,
            end_byte: 10,
            text: "new phrase".into(),
        };
        let response = PluginResponse {
            api_version: HOST_API_VERSION,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals: vec![proposal.clone()],
        };
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                response.clone()
            )
            .is_ok()
        );
        let mut stale_range = response;
        if let PluginProposal::ReplaceText { end_byte, .. } = &mut stale_range.proposals[0] {
            *end_byte = 11;
        }
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                stale_range
            )
            .is_err()
        );
    }

    #[test]
    fn directional_relationship_proposals_validate_capability_identity_and_trust() {
        let temp = tempfile::tempdir().unwrap();
        let mut plugin = synthetic_plugin(temp.path(), "pass\\n");
        let permission = PermissionRequest {
            capability: "character.relationship.write".into(),
            scope: "current_project".into(),
            reason: "Propose a directional relationship edit".into(),
        };
        plugin.manifest.permissions.push(permission.clone());
        plugin.manifest.commands[0]
            .requires
            .push("character.relationship.write".into());
        let mut state = PluginState {
            version: 1,
            ..PluginState::default()
        };
        let mut settings = trusted_settings(&plugin);
        settings
            .grants
            .extend(plugin.manifest.permissions.iter().cloned());
        state
            .plugins
            .insert(plugin.manifest.plugin.id.clone(), settings);
        let command = &plugin.manifest.commands[0];
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "relationship-invoke".into(),
            command_id: command.id.clone(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("project-a".into()),
                project_revision: Some("project-r1".into()),
                ..ScopedContext::default()
            },
        };
        let proposal = PluginProposal::SetCharacterRelationship {
            project_id: "project-a".into(),
            expected_project_revision: "project-r1".into(),
            source_character_id: "00000000-0000-0000-0000-000000000001".into(),
            target_character_id: "00000000-0000-0000-0000-000000000002".into(),
            public_relationship: "allies".into(),
            private_attitude: "trusts".into(),
            hidden_agenda: String::new(),
            leverage: String::new(),
            trust: Some(25),
            notes: String::new(),
        };
        let response = PluginResponse {
            api_version: HOST_API_VERSION,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals: vec![proposal.clone()],
        };
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                response
            )
            .is_ok()
        );

        let mut invalid = proposal;
        if let PluginProposal::SetCharacterRelationship { trust, .. } = &mut invalid {
            *trust = Some(101);
        }
        let response = PluginResponse {
            api_version: HOST_API_VERSION,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals: vec![invalid],
        };
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                response
            )
            .is_err()
        );
    }

    #[test]
    fn character_update_proposal_is_bound_to_granted_project_revision_and_target() {
        let temp = tempfile::tempdir().unwrap();
        let mut plugin = synthetic_plugin(temp.path(), "pass\\n");
        let permission = PermissionRequest {
            capability: "character.update".into(),
            scope: "current_project".into(),
            reason: "Update selected Character dossier fields through WIDE".into(),
        };
        plugin.manifest.permissions.push(permission.clone());
        plugin.manifest.commands[0].contexts = vec!["characters".into()];
        plugin.manifest.commands[0].requires = vec!["character.update".into()];
        let mut settings = trusted_settings(&plugin);
        settings.grants.insert(permission);
        let mut state = PluginState {
            version: 1,
            ..PluginState::default()
        };
        state
            .plugins
            .insert(plugin.manifest.plugin.id.clone(), settings);
        let command = &plugin.manifest.commands[0];
        let target = "00000000-0000-0000-0000-000000000001";
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "character-update-invoke".into(),
            command_id: command.id.clone(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("project-a".into()),
                project_revision: Some("project-r1".into()),
                values: BTreeMap::from([(
                    "character_id".into(),
                    serde_json::Value::String(target.into()),
                )]),
                ..ScopedContext::default()
            },
        };
        let proposal = PluginProposal::UpdateCharacter {
            project_id: "project-a".into(),
            expected_project_revision: "project-r1".into(),
            character_id: target.into(),
            fields: BTreeMap::from([
                ("goals".into(), serde_json::json!("Find the hidden ledger")),
                ("primary_plotline_id".into(), serde_json::Value::Null),
            ]),
        };
        let response = PluginResponse {
            api_version: HOST_API_VERSION,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals: vec![proposal.clone()],
        };
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "characters",
                &invocation,
                response.clone()
            )
            .is_ok()
        );

        let mut wrong_target = response.clone();
        if let PluginProposal::UpdateCharacter { character_id, .. } = &mut wrong_target.proposals[0]
        {
            *character_id = "00000000-0000-0000-0000-000000000002".into();
        }
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "characters",
                &invocation,
                wrong_target
            )
            .is_err()
        );

        let mut stale_revision = response;
        if let PluginProposal::UpdateCharacter {
            expected_project_revision,
            ..
        } = &mut stale_revision.proposals[0]
        {
            *expected_project_revision = "project-r2".into();
        }
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "characters",
                &invocation,
                stale_revision
            )
            .is_err()
        );
    }

    #[test]
    fn custom_metadata_proposal_is_bound_to_selected_owner_and_bounded_value() {
        let temp = tempfile::tempdir().unwrap();
        let mut plugin = synthetic_plugin(temp.path(), "pass\\n");
        let permission = PermissionRequest {
            capability: "metadata.write".into(),
            scope: "active_entity".into(),
            reason: "Update typed metadata for the selected item through WIDE".into(),
        };
        plugin.manifest.permissions.push(permission.clone());
        plugin.manifest.commands[0].requires = vec!["metadata.write".into()];
        let mut settings = trusted_settings(&plugin);
        settings.grants.insert(permission);
        let mut state = PluginState {
            version: 1,
            ..PluginState::default()
        };
        state
            .plugins
            .insert(plugin.manifest.plugin.id.clone(), settings);
        let command = &plugin.manifest.commands[0];
        let owner = "00000000-0000-0000-0000-000000000001";
        let field = "00000000-0000-0000-0000-000000000002";
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "metadata-write-invoke".into(),
            command_id: command.id.clone(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("project-a".into()),
                project_revision: Some("project-r1".into()),
                values: BTreeMap::from([
                    ("metadata_owner_kind".into(), serde_json::json!("character")),
                    ("metadata_owner_id".into(), serde_json::json!(owner)),
                ]),
                ..ScopedContext::default()
            },
        };
        let proposal = PluginProposal::SetCustomMetadata {
            project_id: "project-a".into(),
            expected_project_revision: "project-r1".into(),
            owner_kind: "character".into(),
            owner_id: owner.into(),
            field_id: field.into(),
            value: Some(serde_json::json!({"Text": "Harbour Office"})),
        };
        let make_response = |proposal| PluginResponse {
            api_version: HOST_API_VERSION,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals: vec![proposal],
        };
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                make_response(proposal.clone())
            )
            .is_ok()
        );

        let mut wrong_owner = proposal.clone();
        if let PluginProposal::SetCustomMetadata { owner_id, .. } = &mut wrong_owner {
            *owner_id = "00000000-0000-0000-0000-000000000003".into();
        }
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                make_response(wrong_owner)
            )
            .is_err()
        );

        let mut oversized = proposal;
        if let PluginProposal::SetCustomMetadata { value, .. } = &mut oversized {
            *value = Some(serde_json::json!({"Text": "x".repeat(17 * 1024)}));
        }
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                make_response(oversized)
            )
            .is_err()
        );
    }

    #[test]
    fn outline_move_proposal_is_bound_to_selected_item_and_direction() {
        let temp = tempfile::tempdir().unwrap();
        let mut plugin = synthetic_plugin(temp.path(), "pass\\n");
        plugin.manifest.commands[0].contexts = vec!["outline".into()];
        let permission = PermissionRequest {
            capability: "outline.move".into(),
            scope: "selected_outline_item".into(),
            reason: "Move the selected Outline item one position".into(),
        };
        plugin.manifest.permissions.push(permission.clone());
        plugin.manifest.commands[0].requires = vec!["outline.move".into()];
        let mut settings = trusted_settings(&plugin);
        settings.grants.insert(permission);
        let mut state = PluginState {
            version: 1,
            ..PluginState::default()
        };
        state
            .plugins
            .insert(plugin.manifest.plugin.id.clone(), settings);
        let command = &plugin.manifest.commands[0];
        let item_id = "chapter:00000000-0000-0000-0000-000000000001";
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "outline-move".into(),
            command_id: command.id.clone(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("project-a".into()),
                project_revision: Some("revision-1".into()),
                values: BTreeMap::from([(
                    "outline_selected_item_id".into(),
                    serde_json::json!(item_id),
                )]),
                ..ScopedContext::default()
            },
        };
        let proposal = PluginProposal::MoveOutlineSelection {
            project_id: "project-a".into(),
            expected_project_revision: "revision-1".into(),
            item_id: item_id.into(),
            direction: "later".into(),
        };
        let response = |proposal| PluginResponse {
            api_version: HOST_API_VERSION,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals: vec![proposal],
        };
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(proposal.clone())
            )
            .is_ok()
        );

        let mut stale_revision = proposal.clone();
        if let PluginProposal::MoveOutlineSelection {
            expected_project_revision,
            ..
        } = &mut stale_revision
        {
            *expected_project_revision = "revision-2".into();
        }
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(stale_revision),
            )
            .is_err()
        );

        let mut wrong_target = proposal.clone();
        if let PluginProposal::MoveOutlineSelection { item_id, .. } = &mut wrong_target {
            *item_id = "chapter:00000000-0000-0000-0000-000000000002".into();
        }
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(wrong_target)
            )
            .is_err()
        );

        let mut invalid_direction = proposal;
        if let PluginProposal::MoveOutlineSelection { direction, .. } = &mut invalid_direction {
            *direction = "up-ish".into();
        }
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(invalid_direction)
            )
            .is_err()
        );
    }

    #[test]
    fn outline_duplicate_proposal_requires_the_captured_structural_selection() {
        let temp = tempfile::tempdir().unwrap();
        let mut plugin = synthetic_plugin(temp.path(), "pass\\n");
        plugin.manifest.commands[0].contexts = vec!["outline".into()];
        let permission = PermissionRequest {
            capability: "outline.duplicate".into(),
            scope: "selected_outline_item".into(),
            reason: "Duplicate the selected Section or Chapter subtree".into(),
        };
        plugin.manifest.permissions.push(permission.clone());
        plugin.manifest.commands[0].requires = vec!["outline.duplicate".into()];
        let mut settings = trusted_settings(&plugin);
        settings.grants.insert(permission);
        let mut state = PluginState {
            version: 1,
            ..PluginState::default()
        };
        state
            .plugins
            .insert(plugin.manifest.plugin.id.clone(), settings);
        let command = &plugin.manifest.commands[0];
        let item_id = "chapter:00000000-0000-0000-0000-000000000001";
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "outline-duplicate".into(),
            command_id: command.id.clone(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("project-a".into()),
                project_revision: Some("revision-1".into()),
                values: BTreeMap::from([(
                    "outline_selected_item_id".into(),
                    serde_json::json!(item_id),
                )]),
                ..ScopedContext::default()
            },
        };
        let proposal = PluginProposal::DuplicateOutlineSelection {
            project_id: "project-a".into(),
            expected_project_revision: "revision-1".into(),
            item_id: item_id.into(),
        };
        let response = |proposal| PluginResponse {
            api_version: HOST_API_VERSION,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals: vec![proposal],
        };
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(proposal.clone()),
            )
            .is_ok()
        );

        let mut wrong_target = proposal.clone();
        if let PluginProposal::DuplicateOutlineSelection { item_id, .. } = &mut wrong_target {
            *item_id = "chapter:00000000-0000-0000-0000-000000000002".into();
        }
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(wrong_target),
            )
            .is_err()
        );

        let mut scene_target = proposal;
        if let PluginProposal::DuplicateOutlineSelection { item_id, .. } = &mut scene_target {
            *item_id = "scene:00000000-0000-0000-0000-000000000001".into();
        }
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(scene_target),
            )
            .is_err()
        );
    }

    #[test]
    fn outline_conversion_proposal_requires_a_different_captured_structural_kind() {
        let temp = tempfile::tempdir().unwrap();
        let mut plugin = synthetic_plugin(temp.path(), "pass\n");
        plugin.manifest.commands[0].contexts = vec!["outline".into()];
        let permission = PermissionRequest {
            capability: "outline.convert".into(),
            scope: "selected_outline_item".into(),
            reason: "Convert the selected Section or Chapter subtree".into(),
        };
        plugin.manifest.permissions.push(permission.clone());
        plugin.manifest.commands[0].requires = vec!["outline.convert".into()];
        let mut settings = trusted_settings(&plugin);
        settings.grants.insert(permission);
        let mut state = PluginState {
            version: 1,
            ..PluginState::default()
        };
        state
            .plugins
            .insert(plugin.manifest.plugin.id.clone(), settings);
        let command = &plugin.manifest.commands[0];
        let item_id = "section:00000000-0000-0000-0000-000000000001";
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "outline-convert".into(),
            command_id: command.id.clone(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("project-a".into()),
                project_revision: Some("revision-1".into()),
                values: BTreeMap::from([(
                    "outline_selected_item_id".into(),
                    serde_json::json!(item_id),
                )]),
                ..ScopedContext::default()
            },
        };
        let response = |proposal| PluginResponse {
            api_version: HOST_API_VERSION,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals: vec![proposal],
        };
        let proposal = PluginProposal::ConvertOutlineSelection {
            project_id: "project-a".into(),
            expected_project_revision: "revision-1".into(),
            item_id: item_id.into(),
            target_kind: "chapter".into(),
        };
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(proposal.clone())
            )
            .is_ok()
        );

        let mut same_kind = proposal.clone();
        if let PluginProposal::ConvertOutlineSelection { target_kind, .. } = &mut same_kind {
            *target_kind = "section".into();
        }
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(same_kind)
            )
            .is_err()
        );

        let mut scene_target = proposal.clone();
        if let PluginProposal::ConvertOutlineSelection { item_id, .. } = &mut scene_target {
            *item_id = "scene:00000000-0000-0000-0000-000000000001".into();
        }
        let mut scene_invocation = invocation.clone();
        scene_invocation.context.values.insert(
            "outline_selected_item_id".into(),
            serde_json::json!("scene:00000000-0000-0000-0000-000000000001"),
        );
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &scene_invocation,
                response(scene_target)
            )
            .is_err()
        );

        let mut stale_revision = proposal;
        if let PluginProposal::ConvertOutlineSelection {
            expected_project_revision,
            ..
        } = &mut stale_revision
        {
            *expected_project_revision = "revision-2".into();
        }
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(stale_revision)
            )
            .is_err()
        );
    }

    #[test]
    fn outline_batches_allow_mixed_sibling_types_but_require_one_parent_and_revision() {
        let temp = tempfile::tempdir().unwrap();
        let mut plugin = synthetic_plugin(temp.path(), "pass\\n");
        let permission = PermissionRequest {
            capability: "outline.create".into(),
            scope: "selected_outline_parent".into(),
            reason: "Create an author-approved outline batch".into(),
        };
        plugin.manifest.permissions.push(permission.clone());
        plugin.manifest.commands[0].contexts = vec!["outline".into()];
        plugin.manifest.commands[0].requires =
            vec!["outline.create".into(), "manuscript.insert".into()];
        let mut settings = trusted_settings(&plugin);
        settings.grants.insert(permission);
        settings
            .grants
            .insert(plugin.manifest.permissions[0].clone());
        let mut state = PluginState {
            version: 1,
            ..PluginState::default()
        };
        state
            .plugins
            .insert(plugin.manifest.plugin.id.clone(), settings);
        let command = &plugin.manifest.commands[0];
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "outline-batch".into(),
            command_id: command.id.clone(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("project-a".into()),
                project_revision: Some("revision-1".into()),
                values: BTreeMap::from([(
                    "outline_parent_id".into(),
                    serde_json::json!("chapter-a"),
                )]),
                ..ScopedContext::default()
            },
        };
        let proposal =
            |title: &str, parent_id: &str, kind: &str| PluginProposal::CreateOutlineItem {
                project_id: "project-a".into(),
                expected_project_revision: "revision-1".into(),
                parent_id: parent_id.into(),
                kind: kind.into(),
                title: title.into(),
                synopsis: None,
            };
        let response = |proposals| PluginResponse {
            api_version: HOST_API_VERSION,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals,
        };
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(vec![
                    proposal("Part One", "chapter-a", "section"),
                    proposal("Part Two", "chapter-a", "section"),
                ]),
            )
            .is_ok()
        );
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(vec![
                    proposal("Part One", "chapter-a", "section"),
                    proposal("Wrong parent", "chapter-b", "section"),
                ]),
            )
            .is_err()
        );
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(vec![
                    proposal("Part One", "chapter-a", "section"),
                    proposal("Chapter One", "chapter-a", "chapter"),
                ]),
            )
            .is_ok()
        );
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(vec![
                    proposal("Part One", "chapter-a", "section"),
                    PluginProposal::InsertText {
                        project_id: "project-a".into(),
                        expected_project_revision: "revision-1".into(),
                        buffer_id: "buffer-a".into(),
                        expected_revision: "document-1".into(),
                        byte_offset: 0,
                        text: "mixed proposal".into(),
                    },
                ]),
            )
            .is_err()
        );
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "outline",
                &invocation,
                response(
                    (0..101)
                        .map(|index| {
                            proposal(&format!("Section {index}"), "chapter-a", "section")
                        })
                        .collect(),
                ),
            )
            .is_err()
        );
    }

    #[test]
    fn character_creation_batches_share_one_revision_and_reject_duplicates() {
        let temp = tempfile::tempdir().unwrap();
        let mut plugin = synthetic_plugin(temp.path(), "pass\\n");
        let permission = PermissionRequest {
            capability: "character.create".into(),
            scope: "current_project".into(),
            reason: "Import a generated cast through WIDE's validated transaction".into(),
        };
        plugin.manifest.permissions.push(permission.clone());
        plugin.manifest.commands[0].contexts = vec!["characters".into()];
        plugin.manifest.commands[0].requires = vec!["character.create".into()];
        let mut settings = trusted_settings(&plugin);
        settings.grants.insert(permission);
        let mut state = PluginState {
            version: 1,
            ..PluginState::default()
        };
        state
            .plugins
            .insert(plugin.manifest.plugin.id.clone(), settings);
        let command = &plugin.manifest.commands[0];
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "character-cast-import".into(),
            command_id: command.id.clone(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("project-a".into()),
                project_revision: Some("revision-1".into()),
                ..ScopedContext::default()
            },
        };
        let proposal = |name: &str, revision: &str| PluginProposal::CreateCharacter {
            project_id: "project-a".into(),
            expected_project_revision: revision.into(),
            name: name.into(),
            fields: BTreeMap::from([("role".into(), serde_json::json!("supporting"))]),
        };
        let response = |proposals| PluginResponse {
            api_version: HOST_API_VERSION,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals,
        };
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "characters",
                &invocation,
                response(vec![
                    proposal("Mara Venn", "revision-1"),
                    proposal("Ivo Sorn", "revision-1"),
                ]),
            )
            .is_ok()
        );
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "characters",
                &invocation,
                response(vec![
                    proposal("Mara Venn", "revision-1"),
                    proposal("Mara Venn", "revision-1"),
                ]),
            )
            .is_err()
        );
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "characters",
                &invocation,
                response(vec![
                    proposal("Mara Venn", "revision-1"),
                    proposal("Ivo Sorn", "revision-2"),
                ]),
            )
            .is_err()
        );
    }

    #[test]
    fn directed_relationship_batches_share_a_revision_and_reject_duplicate_edges() {
        let temp = tempfile::tempdir().unwrap();
        let mut plugin = synthetic_plugin(temp.path(), "pass\\n");
        let permission = PermissionRequest {
            capability: "character.relationship.write".into(),
            scope: "current_project".into(),
            reason: "Import directed relationships through WIDE's transactional service".into(),
        };
        plugin.manifest.permissions.push(permission.clone());
        plugin.manifest.commands[0].contexts = vec!["characters".into()];
        plugin.manifest.commands[0].requires = vec!["character.relationship.write".into()];
        let mut settings = trusted_settings(&plugin);
        settings.grants.insert(permission);
        let mut state = PluginState {
            version: 1,
            ..PluginState::default()
        };
        state
            .plugins
            .insert(plugin.manifest.plugin.id.clone(), settings);
        let command = &plugin.manifest.commands[0];
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "relationship-batch".into(),
            command_id: command.id.clone(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("project-a".into()),
                project_revision: Some("revision-1".into()),
                ..ScopedContext::default()
            },
        };
        let proposal =
            |source: &str, target: &str, revision: &str| PluginProposal::SetCharacterRelationship {
                project_id: "project-a".into(),
                expected_project_revision: revision.into(),
                source_character_id: source.into(),
                target_character_id: target.into(),
                public_relationship: "allies".into(),
                private_attitude: "trusts".into(),
                hidden_agenda: String::new(),
                leverage: String::new(),
                trust: Some(25),
                notes: String::new(),
            };
        let response = |proposals| PluginResponse {
            api_version: HOST_API_VERSION,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals,
        };
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "characters",
                &invocation,
                response(vec![
                    proposal(
                        "00000000-0000-0000-0000-000000000001",
                        "00000000-0000-0000-0000-000000000002",
                        "revision-1"
                    ),
                    proposal(
                        "00000000-0000-0000-0000-000000000002",
                        "00000000-0000-0000-0000-000000000001",
                        "revision-1"
                    ),
                ]),
            )
            .is_ok()
        );
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "characters",
                &invocation,
                response(vec![
                    proposal(
                        "00000000-0000-0000-0000-000000000001",
                        "00000000-0000-0000-0000-000000000002",
                        "revision-1"
                    ),
                    proposal(
                        "00000000-0000-0000-0000-000000000001",
                        "00000000-0000-0000-0000-000000000002",
                        "revision-1"
                    ),
                ]),
            )
            .is_err()
        );
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "characters",
                &invocation,
                response(vec![
                    proposal(
                        "00000000-0000-0000-0000-000000000001",
                        "00000000-0000-0000-0000-000000000002",
                        "revision-1"
                    ),
                    proposal(
                        "00000000-0000-0000-0000-000000000002",
                        "00000000-0000-0000-0000-000000000001",
                        "revision-2"
                    ),
                ]),
            )
            .is_err()
        );
    }

    #[test]
    fn character_association_batch_is_bound_to_the_active_scene() {
        let temp = tempfile::tempdir().unwrap();
        let mut plugin = synthetic_plugin(temp.path(), "pass\\n");
        let permission = PermissionRequest {
            capability: "association.create".into(),
            scope: "current_project".into(),
            reason: "Associate imported Characters with the active Scene".into(),
        };
        plugin.manifest.permissions.push(permission.clone());
        plugin.manifest.commands[0].contexts = vec!["manuscript".into()];
        plugin.manifest.commands[0].requires = vec!["association.create".into()];
        let mut settings = trusted_settings(&plugin);
        settings.grants.insert(permission);
        let mut state = PluginState {
            version: 1,
            ..PluginState::default()
        };
        state
            .plugins
            .insert(plugin.manifest.plugin.id.clone(), settings);
        let command = &plugin.manifest.commands[0];
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "associate-cast".into(),
            command_id: command.id.clone(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext {
                project_id: Some("project-a".into()),
                project_revision: Some("revision-1".into()),
                scene_id: Some("scene-a".into()),
                ..ScopedContext::default()
            },
        };
        let proposal =
            |scene_id: &str, character_ids: Vec<&str>| PluginProposal::AssociateCharacters {
                project_id: "project-a".into(),
                expected_project_revision: "revision-1".into(),
                scene_id: scene_id.into(),
                character_ids: character_ids.into_iter().map(str::to_owned).collect(),
            };
        let response = |proposals| PluginResponse {
            api_version: HOST_API_VERSION,
            status: PluginResponseStatus::Ok,
            message: None,
            proposals,
        };
        let first = "00000000-0000-0000-0000-000000000001";
        let second = "00000000-0000-0000-0000-000000000002";
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                response(vec![proposal("scene-a", vec![first, second])]),
            )
            .is_ok()
        );
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                response(vec![proposal("scene-a", vec![first, first])]),
            )
            .is_err()
        );
        assert!(
            validate_response(
                &plugin,
                &state,
                command,
                "manuscript",
                &invocation,
                response(vec![proposal("scene-other", vec![first])]),
            )
            .is_err()
        );
    }

    #[test]
    fn character_proposals_reject_unknown_fields_and_invalid_roles() {
        let wire = r#"{"api_version":1,"status":"ok","proposals":[{"type":"create_character","project_id":"project-a","expected_project_revision":"r1","name":"Nadia Vale","fields":{"preferred_name":"Nadia","aliases":["The Keeper"]}}]}"#;
        let parsed: PluginResponse = serde_json::from_str(wire).unwrap();
        assert_eq!(parsed.proposals.len(), 1);
        let valid = BTreeMap::from([
            (
                "goals".into(),
                serde_json::Value::String("Find the ledger".into()),
            ),
            (
                "aliases".into(),
                serde_json::json!(["The Keeper", "Nadia Vale"]),
            ),
        ]);
        assert!(validate_character_proposal("Nadia Vale", &valid).is_ok());
        assert!(validate_character_proposal("  ", &valid).is_err());
        assert!(
            validate_character_proposal(
                "Nadia Vale",
                &BTreeMap::from([("role".into(), serde_json::json!("invented role"))])
            )
            .is_err()
        );
        assert!(
            validate_character_proposal(
                "Nadia Vale",
                &BTreeMap::from([("sqlite".into(), serde_json::json!("raw access"))])
            )
            .is_err()
        );
    }

    #[test]
    fn state_round_trips_atomically_with_enablement_and_scoped_grants() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("config/plugins.toml");
        let state = PluginState {
            version: 1,
            local_ai_model: Some("llama3.2:latest".into()),
            uninstalled_plugins: BTreeSet::new(),
            plugins: [(
                "example.writer".into(),
                PluginSettings {
                    enabled: true,
                    grants: [PermissionRequest {
                        capability: "character.read".into(),
                        scope: "current_project".into(),
                        reason: "Avoid duplicate generated names".into(),
                    }]
                    .into(),
                    configuration: serde_json::json!({"locale":"en-GB"}),
                    ..PluginSettings::default()
                },
            )]
            .into(),
        };
        save_state(&path, &state).unwrap();
        assert_eq!(load_state(&path).unwrap(), state);
    }

    #[test]
    fn local_ai_model_preference_persists_validates_and_reads_legacy_state() {
        let temp = tempfile::tempdir().unwrap();
        let state_path = temp.path().join("config/plugins.toml");
        let mut host =
            PluginHost::open(Vec::new(), state_path.clone(), temp.path().join("data")).unwrap();
        assert_eq!(host.local_ai_model(), None);
        host.set_local_ai_model(Some("qwen2.5:14b".into())).unwrap();
        assert_eq!(host.local_ai_model(), Some("qwen2.5:14b"));
        let reopened =
            PluginHost::open(Vec::new(), state_path.clone(), temp.path().join("data")).unwrap();
        assert_eq!(reopened.local_ai_model(), Some("qwen2.5:14b"));

        assert!(host.set_local_ai_model(Some("  ".into())).is_err());
        assert!(host.set_local_ai_model(Some("m\0del".into())).is_err());
        assert!(host.set_local_ai_model(Some("m".repeat(129))).is_err());
        assert_eq!(host.local_ai_model(), Some("qwen2.5:14b"));
        host.set_local_ai_model(None).unwrap();
        assert_eq!(host.local_ai_model(), None);

        fs::write(&state_path, "version = 1\n\n[plugins]\n").unwrap();
        let legacy = load_state(&state_path).unwrap();
        assert_eq!(legacy.local_ai_model, None);
    }

    #[test]
    fn external_python_command_is_bounded_and_returns_json_response() {
        let temp = tempfile::tempdir().unwrap();
        let plugin = synthetic_plugin(
            temp.path(),
            "import json, sys\nrequest=json.loads(sys.stdin.readline())\nprint(json.dumps({'api_version':1,'status':'ok','message':request['command_id'],'proposals':[]}))\n",
        );
        let invocation = PluginInvocation {
            api_version: 1,
            invocation_id: "invoke-2".into(),
            command_id: "insert-text".into(),
            parameters: serde_json::json!({}),
            configuration: empty_object(),
            context: ScopedContext::default(),
        };
        let result = run_plugin(
            &plugin,
            &trusted_settings(&plugin),
            &invocation,
            &temp.path().join("data"),
            RunnerConfig {
                isolation: IsolationMode::TrustedUnsandboxed,
                ..RunnerConfig::default()
            },
            &CancellationToken::default(),
        )
        .unwrap();
        assert_eq!(result.response.message.as_deref(), Some("insert-text"));
    }

    #[cfg(unix)]
    #[test]
    fn external_executable_plugin_uses_the_same_versioned_protocol() {
        use std::os::unix::fs::PermissionsExt;

        let temp = tempfile::tempdir().unwrap();
        let plugins_root = temp.path().join("plugins");
        let plugin_dir = plugins_root.join("executable-example");
        fs::create_dir_all(&plugin_dir).unwrap();
        let manifest = manifest_text("main.sh")
            .replace("runtime = \"python3\"", "runtime = \"executable\"")
            .replace("requires = [\"manuscript.insert\"]", "requires = []");
        fs::write(plugin_dir.join(MANIFEST_NAME), manifest).unwrap();
        let entrypoint = plugin_dir.join("main.sh");
        fs::write(
            &entrypoint,
            "#!/bin/sh\nIFS= read -r request\nprintf '%s\\n' '{\"api_version\":1,\"status\":\"ok\",\"message\":\"Executable protocol reached\"}'\n",
        )
        .unwrap();
        fs::set_permissions(&entrypoint, fs::Permissions::from_mode(0o755)).unwrap();

        let mut host = PluginHost::open(
            vec![plugins_root],
            temp.path().join("config/plugins.toml"),
            temp.path().join("plugin-data"),
        )
        .unwrap();
        host.review_permissions("example.writer", &BTreeSet::new(), true)
            .unwrap();
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "executable-protocol".into(),
            command_id: "insert-text".into(),
            parameters: empty_object(),
            configuration: empty_object(),
            context: ScopedContext::default(),
        };
        let execution = host
            .invoke(
                "example.writer",
                "insert-text",
                "manuscript",
                &invocation,
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            )
            .unwrap();
        assert_eq!(execution.response.status, PluginResponseStatus::Ok);
        assert_eq!(
            execution.response.message.as_deref(),
            Some("Executable protocol reached")
        );
        assert!(execution.response.proposals.is_empty());
    }

    #[test]
    fn external_python_command_timeout_kills_and_reaps_the_process() {
        let temp = tempfile::tempdir().unwrap();
        let plugin = synthetic_plugin(temp.path(), "import time\ntime.sleep(2)\n");
        let result = run_plugin(
            &plugin,
            &trusted_settings(&plugin),
            &PluginInvocation {
                api_version: 1,
                invocation_id: "invoke-3".into(),
                command_id: "insert-text".into(),
                parameters: serde_json::json!({}),
                configuration: empty_object(),
                context: ScopedContext::default(),
            },
            &temp.path().join("data"),
            RunnerConfig {
                timeout: Duration::from_millis(40),
                isolation: IsolationMode::TrustedUnsandboxed,
                ..RunnerConfig::default()
            },
            &CancellationToken::default(),
        );
        assert!(matches!(result, Err(PluginError::Timeout)));
    }

    #[test]
    fn executable_plugin_rejects_symlinked_entrypoint() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("plugin");
        fs::create_dir_all(&directory).unwrap();
        fs::write(temp.path().join("outside.py"), "pass\n").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(temp.path().join("outside.py"), directory.join("main.py"))
            .unwrap();
        fs::write(directory.join(MANIFEST_NAME), manifest_text("main.py")).unwrap();
        assert!(load_manifest(&directory).is_err());
    }

    #[test]
    fn plugin_data_is_not_project_context_or_a_database_path() {
        let context = ScopedContext {
            project_id: Some("project-stable-id".into()),
            project_revision: Some("project-revision".into()),
            scene_id: Some("scene-stable-id".into()),
            buffer_id: Some("buffer-stable-id".into()),
            document_revision: Some("revision-10".into()),
            values: [("selected_text".into(), serde_json::json!("only with grant"))].into(),
        };
        let serialized = serde_json::to_string(&context).unwrap();
        assert!(!serialized.contains("story.db"));
        assert!(!serialized.contains("/home/"));
    }

    #[test]
    fn plugin_data_directory_is_created_before_external_invocation() {
        let temp = tempfile::tempdir().unwrap();
        let plugin = synthetic_plugin(
            temp.path(),
            "import json\nprint(json.dumps({'api_version':1,'status':'ok','proposals':[]}))\n",
        );
        let data = temp.path().join("private/plugin-data");
        let _ = run_plugin(
            &plugin,
            &trusted_settings(&plugin),
            &PluginInvocation {
                api_version: 1,
                invocation_id: "invoke-4".into(),
                command_id: "insert-text".into(),
                parameters: serde_json::json!({}),
                configuration: empty_object(),
                context: ScopedContext::default(),
            },
            &data,
            RunnerConfig {
                isolation: IsolationMode::TrustedUnsandboxed,
                ..RunnerConfig::default()
            },
            &CancellationToken::default(),
        );
        assert!(data.is_dir());
    }

    #[test]
    fn external_plugin_receives_the_reviewed_persisted_configuration() {
        let temp = tempfile::tempdir().unwrap();
        let plugins = temp.path().join("plugins");
        let plugin = synthetic_plugin(
            &plugins,
            "import json,sys\nrequest=json.load(sys.stdin)\nprint(json.dumps({'api_version':1,'status':'ok','message':request['configuration']['locale'],'proposals':[]}))\n",
        );
        let mut host = PluginHost::open(
            vec![plugins],
            temp.path().join("plugin-state.toml"),
            temp.path().join("plugin-data"),
        )
        .unwrap();
        let approved = plugin.manifest.permissions.iter().cloned().collect();
        host.review_permissions(&plugin.manifest.plugin.id, &approved, true)
            .unwrap();
        host.set_configuration(
            &plugin.manifest.plugin.id,
            serde_json::json!({"locale":"en-GB"}),
        )
        .unwrap();
        let execution = host
            .invoke(
                &plugin.manifest.plugin.id,
                &plugin.manifest.commands[0].id,
                "manuscript",
                &PluginInvocation {
                    api_version: HOST_API_VERSION,
                    invocation_id: "config-roundtrip".into(),
                    command_id: plugin.manifest.commands[0].id.clone(),
                    parameters: empty_object(),
                    configuration: empty_object(),
                    context: ScopedContext::default(),
                },
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            )
            .unwrap();
        assert_eq!(execution.response.message.as_deref(), Some("en-GB"));
    }

    #[test]
    fn plugin_entrypoint_with_parent_components_is_rejected() {
        let temp = tempfile::tempdir().unwrap();
        let result = validate_relative_path(Path::new("../outside.py"));
        assert!(result.is_err());
        assert!(valid_capability("character.create"));
        assert!(valid_capability("outline.create"));
        assert!(valid_capability("ai.generate"));
        assert!(valid_scope("selected_outline_parent"));
        assert!(valid_scope("selected_outline_item"));
        assert!(valid_scope("local_provider"));
        assert!(!valid_capability("database.write"));
        let _ = temp;
    }

    #[test]
    fn declared_parameters_are_validated_before_process_execution() {
        let command = PluginCommand {
            id: "configure".into(),
            label: "Configure".into(),
            contexts: vec![],
            menu: None,
            requires: vec![],
            default_shortcuts: vec![],
            terminal_access: false,
            parameters: vec![PluginParameter {
                id: "mode".into(),
                label: "Mode".into(),
                kind: ParameterKind::Choice,
                required: true,
                default: None,
                choices: vec!["short".into(), "long".into()],
            }],
        };
        assert!(validate_parameters(&command, &serde_json::json!({"mode":"short"})).is_ok());
        assert!(validate_parameters(&command, &serde_json::json!({"mode":"arbitrary"})).is_err());
        assert!(validate_parameters(&command, &serde_json::json!({})).is_err());
        assert!(
            validate_parameters(&command, &serde_json::json!({"mode":"short","other":1})).is_err()
        );
    }

    #[test]
    fn manifest_change_and_untrusted_unsandboxed_mode_fail_closed() {
        let temp = tempfile::tempdir().unwrap();
        let plugin = synthetic_plugin(temp.path(), "raise SystemExit(99)\n");
        let mut settings = trusted_settings(&plugin);
        settings.trusted_unsandboxed = false;
        let result = run_plugin(
            &plugin,
            &settings,
            &PluginInvocation {
                api_version: HOST_API_VERSION,
                invocation_id: "trust-test".into(),
                command_id: "insert-text".into(),
                parameters: serde_json::json!({}),
                configuration: empty_object(),
                context: ScopedContext::default(),
            },
            &temp.path().join("data"),
            RunnerConfig {
                isolation: IsolationMode::TrustedUnsandboxed,
                ..RunnerConfig::default()
            },
            &CancellationToken::default(),
        );
        assert!(matches!(result, Err(PluginError::Permission(_))));
    }

    #[test]
    fn host_lifecycle_requires_review_persists_configuration_and_disables_commands() {
        let temp = tempfile::tempdir().unwrap();
        let plugins_root = temp.path().join("plugins");
        let plugin = synthetic_plugin(
            &plugins_root,
            "import json, sys\nrequest=json.loads(sys.stdin.readline())\nprint(json.dumps({'api_version':1,'status':'ok','message':request['configuration'].get('locale','missing'),'proposals':[]}))\n",
        );
        let plugin_id = plugin.manifest.plugin.id.clone();
        let command_id = plugin.manifest.commands[0].id.clone();
        let host_state_path = temp.path().join("config/plugins.toml");
        let host_data_path = temp.path().join("plugin-data");
        let mut host = PluginHost::open(
            vec![plugins_root.clone()],
            host_state_path.clone(),
            host_data_path.clone(),
        )
        .unwrap();
        assert_eq!(host.plugins().count(), 1);
        let invocation = PluginInvocation {
            api_version: HOST_API_VERSION,
            invocation_id: "host-test".into(),
            command_id: command_id.clone(),
            parameters: serde_json::json!({}),
            configuration: empty_object(),
            context: ScopedContext::default(),
        };
        assert!(matches!(
            host.invoke(
                &plugin_id,
                &command_id,
                "manuscript",
                &invocation,
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            ),
            Err(PluginError::Permission(_))
        ));
        host.review_permissions(
            &plugin_id,
            &plugin.manifest.permissions.iter().cloned().collect(),
            true,
        )
        .unwrap();
        host.set_configuration(&plugin_id, serde_json::json!({"locale":"en-GB"}))
            .unwrap();
        host.set_command_shortcut(&plugin_id, &command_id, Some("Alt+W".into()))
            .unwrap();
        let execution = host
            .invoke(
                &plugin_id,
                &command_id,
                "manuscript",
                &invocation,
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            )
            .unwrap();
        assert_eq!(execution.response.status, PluginResponseStatus::Ok);
        assert_eq!(execution.response.message.as_deref(), Some("en-GB"));
        host.disable(&plugin_id).unwrap();
        assert!(matches!(
            host.invoke(
                &plugin_id,
                &command_id,
                "manuscript",
                &invocation,
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            ),
            Err(PluginError::Permission(_))
        ));
        drop(host);
        let reopened =
            PluginHost::open(vec![plugins_root], host_state_path, host_data_path).unwrap();
        assert!(!reopened.settings(&plugin_id).unwrap().enabled);
        assert_eq!(
            reopened.settings(&plugin_id).unwrap().configuration["locale"],
            "en-GB"
        );
        assert_eq!(
            reopened.settings(&plugin_id).unwrap().command_shortcuts[&command_id],
            "Alt+W"
        );
        let mut reopened = reopened;
        reopened.revoke_permissions(&plugin_id).unwrap();
        let settings = reopened.settings(&plugin_id).unwrap();
        assert!(!settings.enabled);
        assert!(settings.grants.is_empty());
        assert!(!settings.trusted_unsandboxed);
        assert!(matches!(
            reopened.invoke(
                &plugin_id,
                &command_id,
                "manuscript",
                &invocation,
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            ),
            Err(PluginError::Permission(_))
        ));
        drop(reopened);
        let mut reopened = PluginHost::open(
            vec![temp.path().join("plugins")],
            temp.path().join("config/plugins.toml"),
            temp.path().join("plugin-data"),
        )
        .unwrap();
        let settings = reopened.settings(&plugin_id).unwrap();
        assert!(!settings.enabled);
        assert!(settings.grants.is_empty());
        assert!(!settings.trusted_unsandboxed);
        reopened.uninstall(&plugin_id).unwrap();
        assert!(reopened.is_uninstalled(&plugin_id));
        assert_eq!(
            reopened.settings(&plugin_id).unwrap().configuration["locale"],
            "en-GB",
            "non-destructive removal keeps plugin configuration"
        );
        assert!(
            reopened
                .plugins()
                .next()
                .unwrap()
                .root
                .join("main.py")
                .is_file()
        );
        assert!(matches!(
            reopened.invoke(
                &plugin_id,
                &command_id,
                "manuscript",
                &invocation,
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            ),
            Err(PluginError::Permission(_))
        ));
        reopened
            .review_permissions(
                &plugin_id,
                &plugin.manifest.permissions.iter().cloned().collect(),
                true,
            )
            .unwrap();
        assert!(!reopened.is_uninstalled(&plugin_id));
        assert!(
            reopened
                .invoke(
                    &plugin_id,
                    &command_id,
                    "manuscript",
                    &invocation,
                    RunnerConfig {
                        isolation: IsolationMode::TrustedUnsandboxed,
                        ..RunnerConfig::default()
                    },
                    &CancellationToken::default(),
                )
                .is_ok()
        );
    }

    #[test]
    fn configuration_schema_validates_required_scalar_fields_and_choices() {
        let schema = serde_json::json!({
            "type": "object",
            "properties": {
                "locale": { "type": "string", "enum": ["en-GB", "fr-FR"] },
                "enabled": { "type": "boolean" }
            },
            "required": ["locale"]
        });
        assert!(
            validate_configuration(
                &schema,
                &serde_json::json!({ "locale": "en-GB", "enabled": true })
            )
            .is_ok()
        );
        assert!(validate_configuration(&schema, &empty_object()).is_err());
        assert!(
            validate_configuration(&schema, &serde_json::json!({ "locale": "not-supported" }))
                .is_err()
        );
        assert!(validate_configuration(&schema, &serde_json::json!({ "locale": false })).is_err());
        assert!(
            validate_configuration(
                &schema,
                &serde_json::json!({ "locale": "en-GB", "extra": 1 })
            )
            .is_err()
        );
    }

    #[cfg(unix)]
    #[test]
    fn plugin_state_and_data_paths_reject_symbolic_links() {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("author-owned.toml");
        fs::write(&target, "version = 1\n").unwrap();
        let state_link = temp.path().join("plugins.toml");
        std::os::unix::fs::symlink(&target, &state_link).unwrap();
        assert!(matches!(
            PluginHost::open(Vec::new(), state_link, temp.path().join("plugin-data"),),
            Err(PluginError::State(_))
        ));
        assert_eq!(fs::read_to_string(target).unwrap(), "version = 1\n");

        let data_target = temp.path().join("outside-data");
        fs::create_dir(&data_target).unwrap();
        let data_link = temp.path().join("plugin-data-link");
        std::os::unix::fs::symlink(&data_target, &data_link).unwrap();
        let plugin = synthetic_plugin(temp.path(), "pass\n");
        assert!(matches!(
            run_plugin(
                &plugin,
                &trusted_settings(&plugin),
                &PluginInvocation {
                    api_version: HOST_API_VERSION,
                    invocation_id: "symlink-test".into(),
                    command_id: "insert-text".into(),
                    parameters: serde_json::json!({}),
                    configuration: empty_object(),
                    context: ScopedContext::default(),
                },
                &data_link,
                RunnerConfig {
                    isolation: IsolationMode::TrustedUnsandboxed,
                    ..RunnerConfig::default()
                },
                &CancellationToken::default(),
            ),
            Err(PluginError::State(_))
        ));
        assert_eq!(fs::read_dir(data_target).unwrap().count(), 0);
    }
}
