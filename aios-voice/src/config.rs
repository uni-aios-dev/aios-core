//! Persistent assistant configuration for the voice pipeline.

use crate::capture::{CaptureConfig, CaptureMode};
use crate::stt::Language;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Default file name stored under `AIOS_DATA_DIR`.
pub const SETTINGS_FILE_NAME: &str = "voice_assistant.json";
/// Maximum characters accepted for assistant name and custom prompt fields.
pub const MAX_TEXT_FIELD_CHARS: usize = 512;
/// Maximum characters accepted for the extra system prompt.
pub const MAX_PROMPT_CHARS: usize = 4_096;
/// Maximum auto-approve capability entries accepted from API/config.
pub const MAX_AUTO_APPROVE_CAPABILITIES: usize = 16;

/// Preferred STT engine selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SttEnginePreference {
    /// Use local Whisper when available, otherwise configured cloud endpoint.
    #[default]
    Auto,
    /// Force local Whisper model; fail closed when unavailable.
    Local,
    /// Force cloud Whisper-compatible endpoint.
    Cloud,
    /// Disable speech recognition; voice input returns an explicit error.
    Disabled,
}

/// When the assistant should ask for confirmation before executing a script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ConfirmationMode {
    /// Always ask before executing generated scripts.
    Always,
    /// Ask only when the script requests capabilities (current default).
    #[default]
    WhenPrivileged,
    /// Never ask; dangerous and intended only for trusted local automation.
    Never,
}

/// Microphone capture settings exposed to UI/API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CaptureSettings {
    /// Capture arming mode.
    pub mode: CaptureMode,
    /// Silence duration that triggers automatic stop in toggle mode.
    pub vad_silence_ms: u64,
    /// RMS threshold below which audio counts as silence.
    pub vad_threshold_rms: f32,
    /// Hard cap on a single recording.
    pub max_duration_ms: u64,
}

impl Default for CaptureSettings {
    fn default() -> Self {
        let config = CaptureConfig::default();
        Self {
            mode: config.mode,
            vad_silence_ms: config.vad_silence_ms,
            vad_threshold_rms: config.vad_threshold_rms,
            max_duration_ms: config.max_duration_ms,
        }
    }
}

impl CaptureSettings {
    /// Convert to runtime capture config, clamping unsafe/out-of-range values.
    pub fn to_capture_config(&self) -> CaptureConfig {
        CaptureConfig {
            mode: self.mode,
            sample_rate: 16_000,
            vad_silence_ms: self.vad_silence_ms.clamp(200, 10_000),
            vad_threshold_rms: self.vad_threshold_rms.clamp(0.001, 0.5),
            max_duration_ms: self.max_duration_ms.clamp(1_000, 300_000),
        }
    }

    /// Validate user-provided values.
    pub fn validate(&self) -> Result<(), String> {
        if !(200..=10_000).contains(&self.vad_silence_ms) {
            return Err("capture.vad_silence_ms must be between 200 and 10000".into());
        }
        if !(0.001..=0.5).contains(&self.vad_threshold_rms) {
            return Err("capture.vad_threshold_rms must be between 0.001 and 0.5".into());
        }
        if !(1_000..=300_000).contains(&self.max_duration_ms) {
            return Err("capture.max_duration_ms must be between 1000 and 300000".into());
        }
        Ok(())
    }
}

/// Speech recognition settings. API keys are never stored here; use
/// `AIOS_STT_API_KEY` or the `stt` secret.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SttSettings {
    /// Engine selection strategy.
    pub engine: SttEnginePreference,
    /// Recognition language hint.
    pub language: Language,
    /// Optional local Whisper model directory; defaults to `AIOS_WHISPER_MODEL` or `models/whisper`.
    pub local_model_dir: Option<String>,
    /// Whisper-compatible HTTP endpoint for cloud recognition.
    pub cloud_url: String,
    /// Cloud model name.
    pub cloud_model: String,
    /// Cloud request timeout in milliseconds.
    pub cloud_timeout_ms: u64,
    /// Maximum audio upload sent to cloud STT.
    pub cloud_max_audio_bytes: usize,
}

impl Default for SttSettings {
    fn default() -> Self {
        Self {
            engine: SttEnginePreference::Auto,
            language: Language::Auto,
            local_model_dir: None,
            cloud_url: String::new(),
            cloud_model: "whisper-1".into(),
            cloud_timeout_ms: 30_000,
            cloud_max_audio_bytes: 10 * 1024 * 1024,
        }
    }
}

impl SttSettings {
    /// Validate user-provided values.
    pub fn validate(&self) -> Result<(), String> {
        if let Some(dir) = &self.local_model_dir {
            if dir.chars().count() > MAX_TEXT_FIELD_CHARS {
                return Err("stt.local_model_dir is too long".into());
            }
        }
        if self.cloud_url.chars().count() > MAX_TEXT_FIELD_CHARS {
            return Err("stt.cloud_url is too long".into());
        }
        if self.cloud_model.trim().is_empty() || self.cloud_model.chars().count() > 128 {
            return Err("stt.cloud_model must be between 1 and 128 characters".into());
        }
        if !(1_000..=120_000).contains(&self.cloud_timeout_ms) {
            return Err("stt.cloud_timeout_ms must be between 1000 and 120000".into());
        }
        if !(64 * 1024..=25 * 1024 * 1024).contains(&self.cloud_max_audio_bytes) {
            return Err("stt.cloud_max_audio_bytes must be between 65536 and 26214400".into());
        }
        if self.engine == SttEnginePreference::Cloud && self.cloud_url.trim().is_empty() {
            return Err("stt.cloud_url is required when stt.engine is cloud".into());
        }
        Ok(())
    }
}

/// Script generation and execution behavior.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BehaviorSettings {
    /// Confirmation policy before executing generated scripts.
    pub confirmation_mode: ConfirmationMode,
    /// Capabilities that may be auto-approved when confirmation mode is `when_privileged`.
    /// Values use canonical `CAP_*` names or short aliases accepted by `Capability::from_name`.
    pub auto_approve_capabilities: Vec<String>,
    /// Persist generated `.easy/.wasm/.meta.json` workflow artifacts.
    pub save_workflows: bool,
    /// Maximum LLM generation attempts before failing closed.
    pub max_generation_attempts: usize,
}

impl Default for BehaviorSettings {
    fn default() -> Self {
        Self {
            confirmation_mode: ConfirmationMode::WhenPrivileged,
            auto_approve_capabilities: Vec::new(),
            save_workflows: true,
            max_generation_attempts: 2,
        }
    }
}

impl BehaviorSettings {
    /// Validate user-provided values.
    pub fn validate(&self) -> Result<(), String> {
        if self.auto_approve_capabilities.len() > MAX_AUTO_APPROVE_CAPABILITIES {
            return Err("behavior.auto_approve_capabilities has too many entries".into());
        }
        for cap in &self.auto_approve_capabilities {
            if aios_security::capability::Capability::from_name(cap).is_none() {
                return Err(format!(
                    "behavior.auto_approve_capabilities contains unknown capability: {cap}"
                ));
            }
        }
        if !(1..=5).contains(&self.max_generation_attempts) {
            return Err("behavior.max_generation_attempts must be between 1 and 5".into());
        }
        Ok(())
    }
}

/// Assistant identity and prompt customization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PersonaSettings {
    /// Display name shown in UI surfaces.
    pub assistant_name: String,
    /// Extra system-prompt instructions appended after the built-in EasyLang rules.
    pub extra_system_prompt: String,
}

impl Default for PersonaSettings {
    fn default() -> Self {
        Self {
            assistant_name: "AIOS Voice".into(),
            extra_system_prompt: String::new(),
        }
    }
}

impl PersonaSettings {
    /// Validate user-provided values.
    pub fn validate(&self) -> Result<(), String> {
        let name = self.assistant_name.trim();
        if name.is_empty() || name.chars().count() > MAX_TEXT_FIELD_CHARS {
            return Err("persona.assistant_name must be between 1 and 512 characters".into());
        }
        if self.extra_system_prompt.chars().count() > MAX_PROMPT_CHARS {
            return Err("persona.extra_system_prompt is too long".into());
        }
        Ok(())
    }
}

/// Top-level voice assistant configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssistantSettings {
    /// Master enable switch for voice features.
    pub enabled: bool,
    /// Capture/VAD settings.
    pub capture: CaptureSettings,
    /// Speech recognition settings.
    pub stt: SttSettings,
    /// Execution/confirmation settings.
    pub behavior: BehaviorSettings,
    /// Assistant identity and prompt customization.
    pub persona: PersonaSettings,
}

impl Default for AssistantSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            capture: CaptureSettings::default(),
            stt: SttSettings::default(),
            behavior: BehaviorSettings::default(),
            persona: PersonaSettings::default(),
        }
    }
}

impl AssistantSettings {
    /// Validate and normalize settings. Returns normalized settings on success.
    pub fn validated(mut self) -> Result<Self, String> {
        self.persona.assistant_name = self.persona.assistant_name.trim().to_string();
        self.persona.extra_system_prompt = self.persona.extra_system_prompt.trim().to_string();
        self.stt.cloud_url = self.stt.cloud_url.trim().to_string();
        self.stt.cloud_model = self.stt.cloud_model.trim().to_string();
        self.stt.local_model_dir = self
            .stt
            .local_model_dir
            .as_ref()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        self.capture.validate()?;
        self.stt.validate()?;
        self.behavior.validate()?;
        self.persona.validate()?;
        Ok(self)
    }

    /// Default settings file path under `AIOS_DATA_DIR` or current directory.
    pub fn default_path() -> PathBuf {
        let base = std::env::var_os("AIOS_DATA_DIR")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join(SETTINGS_FILE_NAME)
    }

    /// Load settings from a JSON file, returning defaults when the file is missing.
    pub fn load(path: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(path) {
            Ok(data) => {
                let settings: Self = serde_json::from_str(&data)
                    .map_err(|e| format!("failed to parse {}: {e}", path.display()))?;
                settings.validated()
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("failed to read {}: {e}", path.display())),
        }
    }

    /// Save settings atomically as pretty JSON.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let settings = self.clone().validated()?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
            }
        }
        let json = serde_json::to_string_pretty(&settings)
            .map_err(|e| format!("failed to serialize voice settings: {e}"))?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json)
            .map_err(|e| format!("failed to write {}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, path)
            .map_err(|e| format!("failed to rename {}: {e}", path.display()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        let settings = AssistantSettings::default();
        let validated = settings
            .clone()
            .validated()
            .expect("defaults should be valid");
        assert_eq!(validated.persona.assistant_name, "AIOS Voice");
        assert_eq!(
            validated.behavior.confirmation_mode,
            ConfirmationMode::WhenPrivileged
        );
        assert_eq!(settings, validated);
    }

    #[test]
    fn capture_settings_convert_to_runtime_config() {
        let settings = CaptureSettings {
            mode: CaptureMode::PushToTalk,
            vad_silence_ms: 50,
            vad_threshold_rms: 10.0,
            max_duration_ms: 999_999,
        };
        let config = settings.to_capture_config();
        assert_eq!(config.mode, CaptureMode::PushToTalk);
        assert_eq!(config.sample_rate, 16_000);
        assert_eq!(config.vad_silence_ms, 200);
        assert_eq!(config.vad_threshold_rms, 0.5);
        assert_eq!(config.max_duration_ms, 300_000);
    }

    #[test]
    fn validation_rejects_unknown_capability() {
        let mut settings = AssistantSettings::default();
        settings.behavior.auto_approve_capabilities = vec!["NOT_A_CAP".into()];
        assert!(settings.validated().is_err());
    }

    #[test]
    fn validation_accepts_capability_aliases() {
        let mut settings = AssistantSettings::default();
        settings.behavior.auto_approve_capabilities =
            vec!["NetConnect".into(), "CAP_FS_READ".into()];
        assert!(settings.validated().is_ok());
    }

    #[test]
    fn settings_roundtrip_json() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join(SETTINGS_FILE_NAME);
        let mut settings = AssistantSettings::default();
        settings.persona.assistant_name = "Jarvis".into();
        settings.stt.language = Language::English;
        settings.save(&path).expect("save settings");
        let loaded = AssistantSettings::load(&path).expect("load settings");
        assert_eq!(loaded.persona.assistant_name, "Jarvis");
        assert_eq!(loaded.stt.language, Language::English);
    }

    #[test]
    fn load_missing_returns_defaults() {
        let dir = tempfile::tempdir().expect("tempdir");
        let loaded = AssistantSettings::load(&dir.path().join("missing.json")).expect("load");
        assert_eq!(loaded, AssistantSettings::default());
    }
}
