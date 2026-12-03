use crate::crash_dialog::CrashDialogState;
use crate::desktop::{self, DesktopApp, StartAction};
use crate::desktop_settings::{self, DesktopSettings};
use crate::runtime::GuiRuntime;
use crate::tabs;
use crate::theme::AiosTheme;
use crate::voice::{self, VoiceControl};

use aios_block_mgr::loader::BlockLoader;
use aios_core::block::BlockId;
use aios_fm::commands::{Ack, Command};
use aios_fm::engine::FileManager;
use aios_fm::state::PanelSide;
use aios_hal::ai_tier::AiTier;
use aios_hal::hardware::HardwareProfile;
use aios_net_config::config::NetworkConfig;
use aios_net_config::store::NetworkConfigStore;
use aios_process_mgr::task::ProcessId;
use aios_store::ManifestInfo;
use aios_vfs::ai_preview::AiPreview;
use aios_vfs::security::AclContext;
use aios_vfs::vfs::{AiosVfs, VirtualFileSystem};
use tokio::sync::mpsc::UnboundedReceiver;

use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// One persisted chat entry of the AI Studio (same JSONL schema as the TUI).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AiMessage {
    pub role: String,
    pub text: String,
}

/// Number of RAM samples kept for the dashboard sparkline.
const RAM_HISTORY_LEN: usize = 60;

/// Preferred size of a desktop function window.
fn window_size(app: DesktopApp) -> egui::Vec2 {
    match app {
        DesktopApp::Dashboard => egui::vec2(720.0, 520.0),
        DesktopApp::Blocks => egui::vec2(660.0, 500.0),
        DesktopApp::AiStudio => egui::vec2(640.0, 560.0),
        DesktopApp::Store => egui::vec2(780.0, 540.0),
        DesktopApp::Network => egui::vec2(560.0, 460.0),
        DesktopApp::Deps => egui::vec2(720.0, 520.0),
        DesktopApp::Browser => egui::vec2(860.0, 620.0),
        DesktopApp::Wallet => egui::vec2(720.0, 560.0),
        DesktopApp::Files => egui::vec2(920.0, 600.0),
        DesktopApp::Hardware => egui::vec2(820.0, 600.0),
        DesktopApp::Settings => egui::vec2(760.0, 620.0),
    }
}

/// Initial window position; staggering can be disabled in desktop settings.
fn window_pos(id: u64, stagger: bool) -> egui::Pos2 {
    if !stagger {
        return egui::pos2(48.0, 36.0);
    }
    let offset = ((id % 6) * 28) as f32;
    egui::pos2(48.0 + offset, 36.0 + offset)
}

/// Default data directory used when `AIOS_DATA_DIR` is not set.
fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var("AIOS_DATA_DIR").unwrap_or_else(|_| "aios_data".into()))
}

fn chat_path() -> PathBuf {
    data_dir().join("chat.jsonl")
}

fn presets_path() -> PathBuf {
    data_dir().join("presets.json")
}

fn seed_presets() -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    m.insert("assistant".into(), "You are a helpful AI assistant.".into());
    m.insert(
        "code".into(),
        "You are an expert senior software engineer. Give concise, idiomatic \
         code with brief explanations. Prefer standard library solutions."
            .into(),
    );
    m.insert(
        "translator".into(),
        "You translate text between languages accurately, preserving meaning \
         and tone. Output only the translation."
            .into(),
    );
    m.insert(
        "explainer".into(),
        "You explain complex topics in simple terms with concrete examples.".into(),
    );
    m
}

/// Create the aios-autohal engine for a hardware snapshot and run the initial
/// provisioning pass so the Hardware & Drivers tab has data on first render.
fn init_hw_engine(
    hardware: &HardwareProfile,
) -> (
    Option<aios_autohal::AutohalEngine>,
    Vec<aios_autohal::DeviceView>,
    Vec<aios_autohal::Toast>,
) {
    let Ok(mut engine) = aios_autohal::AutohalEngine::new(aios_autohal::EngineConfig::default())
    else {
        log::warn!("AUTOHAL: engine init failed");
        return (None, Vec::new(), Vec::new());
    };
    engine.rescan(hardware);
    let toasts = engine.pop_toasts(16);
    let views = engine.device_views();
    (Some(engine), views, toasts)
}

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u64,
    pub name: String,
    pub priority: String,
    pub state: String,
    pub ram_mb: u64,
    pub cpu_ms: u64,
    pub crashes: u32,
}

#[derive(Debug, Clone)]
pub struct BlockInfo {
    pub id: u32,
    pub name: String,
    pub version: String,
    pub state: String,
    pub size: usize,
    pub deps: Vec<String>,
    pub dependents: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct MarketplaceEntry {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub status: String,
    pub tags: Vec<String>,
    pub downloads: u64,
}

pub struct AiosApp {
    pub ai_tier: AiTier,
    pub hardware: HardwareProfile,
    pub ram_used: u64,
    pub ram_total: u64,
    pub ram_history: Vec<f32>,
    pub processes: Vec<ProcessInfo>,
    pub blocks: Vec<BlockInfo>,
    pub watchdog_state: u8,
    pub log_messages: Vec<String>,

    /// Desktop shell state: the Start menu and open function windows.
    pub desktop: desktop::DesktopState,
    /// Persisted desktop appearance and behavior settings.
    pub desktop_settings: DesktopSettings,
    /// Live palette derived from `desktop_settings.accent`.
    pub theme: AiosTheme,
    /// Status line of the Settings window.
    pub settings_status: Option<String>,
    /// True while `desktop_settings` changed but was not written to disk.
    settings_dirty: bool,
    /// Apply the persisted zoom factor on the next frame.
    zoom_pending: bool,
    pub selected_process_idx: Option<usize>,
    pub selected_block_idx: Option<usize>,
    pub selected_marketplace_idx: Option<usize>,

    pub show_load_dialog: bool,
    pub load_name_buf: String,
    pub load_version_buf: String,
    pub load_step: u8,

    pub marketplace_search: String,
    pub marketplace_entries: Vec<MarketplaceEntry>,
    pub marketplace_status: Option<String>,

    pub dep_blocks: Vec<String>,
    pub dep_load_order: Vec<String>,
    pub dep_edges: Vec<(String, String)>,

    #[cfg(feature = "webview")]
    pub browser: Option<aios_webview::WebBrowser>,
    #[cfg(feature = "webview")]
    pub browser_addr: String,
    #[cfg(feature = "webview")]
    pub browser_status: Option<String>,
    /// True while a background thread is still creating the native window, so
    /// repeated clicks do not spawn a second browser.
    #[cfg(feature = "webview")]
    pub browser_opening: bool,
    #[cfg(feature = "webview")]
    pending_browser: Arc<Mutex<Option<aios_webview::WebBrowser>>>,
    #[cfg(feature = "webview")]
    pending_browser_error: Arc<Mutex<Option<String>>>,
    /// Load the Web3 test page once a background browser open completes.
    #[cfg(feature = "webview")]
    pending_web3_test: bool,
    /// Load the media test page once a background browser open completes.
    #[cfg(feature = "webview")]
    pending_media_test: bool,

    /// Shared Web3 host used by the wallet tab and native browser sessions.
    pub web3_host: Arc<aios_web3::Web3Host>,

    pub uptime_secs: u64,
    /// Wall-clock origin of the dashboard, used to derive `uptime_secs`.
    started_at: std::time::Instant,

    /// Interactive crash dialog state: surfaced when the scheduler freezes a
    /// faulted task, decisions are applied to the runtime's scheduler.
    pub crash: CrashDialogState,

    pub ai_config: aios_llm::LlmConfig,
    pub ai_input: String,
    pub ai_output: Vec<String>,
    pub ai_busy: bool,
    pub ai_status: String,
    pub ai_system_prompt: String,
    pub ai_presets: BTreeMap<String, String>,
    pub ai_log: Vec<AiMessage>,
    pub ai_stream: Arc<Mutex<String>>,
    pending_ai: Arc<Mutex<Option<Result<String, String>>>>,

    pub ipc_traffic: u64,

    /// Live kernel runtime: real scheduler, block registry, watchdog, IPC bus.
    pub runtime: GuiRuntime,
    /// Last instant the runtime was polled (drives the UI refresh rate).
    runtime_poll_at: std::time::Instant,
    /// Live-update forensics kept for the Blocks tab history view.
    pub swap_history: Vec<String>,

    pub net_config: NetworkConfig,
    pub net_status: Option<String>,

    /// File-manager engine (created with a dedicated tokio runtime).
    pub fm: Option<FileManager>,
    /// Runtime hosting the FM engine loop and background jobs.
    pub fm_rt: Option<tokio::runtime::Runtime>,
    /// Outbox for FM job acknowledgements.
    pub fm_ack: Option<UnboundedReceiver<Ack>>,
    /// AI preview of the currently viewed file (Files tab).
    pub fm_preview: Option<AiPreview>,
    /// Error message from the last FM operation, if any.
    pub fm_error: Option<String>,
    /// Modal input (mkdir / rename) state for the Files tab.
    pub fm_input: Option<FmInput>,
    /// Buffer for the active Files-tab modal input.
    pub fm_input_buf: String,

    /// Hardware auto-provisioning engine (aios-autohal), created at startup.
    pub hw_engine: Option<aios_autohal::AutohalEngine>,
    /// Latest `DeviceView` snapshots for the Hardware & Drivers tab (F9).
    pub hw_views: Vec<aios_autohal::DeviceView>,
    /// Recent provisioning toasts (hot-plug strip).
    pub hw_toasts: Vec<aios_autohal::Toast>,
    /// Live device hot-plug monitor, started alongside the engine.
    pub hw_hotplug: Option<aios_autohal::HotplugMonitor>,

    /// System-control hub: Wi-Fi / keyboard layout / battery-thermal state.
    pub sys_hub: Option<Arc<aios_sys_control::SysControlHub>>,
    /// Dedicated current-thread runtime hosting the hub's async internals.
    pub sys_rt: Option<tokio::runtime::Runtime>,
    /// Latest system snapshot rendered in the top bar.
    pub sys_snap: aios_sys_control::SysStatusSnapshot,
    /// Rate-limit gate for hub polls (one refresh per 2 seconds).
    sys_last_poll: std::time::Instant,

    /// Voice control: microphone capture + external STT + command dispatch.
    pub voice: VoiceControl,
}

/// Active modal input mode of the GUI Files tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FmInput {
    Mkdir,
    Rename,
}

impl AiosApp {
    pub fn new(
        ai_tier: AiTier,
        hardware: HardwareProfile,
        dep_blocks: Vec<String>,
        dep_load_order: Vec<String>,
        dep_edges: Vec<(String, String)>,
        block_count: usize,
        ram_total: u64,
    ) -> Self {
        let hw_init = init_hw_engine(&hardware);
        let hw_hotplug = if hw_init.0.is_some() {
            Some(aios_autohal::HotplugMonitor::start(Default::default()))
        } else {
            None
        };
        let runtime = GuiRuntime::new(ram_total);
        let web3_host = Arc::new(match aios_web3::Web3Host::new() {
            Ok(host) => host,
            Err(error) => {
                log::warn!("falling back to ephemeral Web3 wallet: {error}");
                aios_web3::Web3Host::from_seed(&aios_core::secrets::random_secret())
                    .expect("ephemeral Web3 wallet")
            }
        });
        Self {
            ai_tier,
            hardware,
            ram_used: 0,
            ram_total,
            ram_history: vec![0.0],
            processes: Vec::new(),
            blocks: Vec::new(),
            watchdog_state: 0,
            log_messages: vec![
                "System initialized".into(),
                format!("AI Tier: {}", ai_tier),
                format!("{block_count} blocks loaded"),
                format!(
                    "Live runtime: {} blocks, {} MB RAM budget, {} packets drained",
                    runtime.registry.lock().map(|r| r.count()).unwrap_or(0),
                    ram_total,
                    runtime.ipc_drained_total()
                ),
            ],
            desktop: desktop::DesktopState::default(),
            desktop_settings: DesktopSettings::default(),
            theme: AiosTheme::default(),
            settings_status: None,
            settings_dirty: false,
            zoom_pending: false,
            selected_process_idx: None,
            selected_block_idx: None,
            selected_marketplace_idx: None,
            show_load_dialog: false,
            load_name_buf: String::new(),
            load_version_buf: String::new(),
            load_step: 0,
            marketplace_search: String::new(),
            marketplace_entries: Vec::new(),
            marketplace_status: None,
            dep_blocks,
            dep_load_order,
            dep_edges,
            #[cfg(feature = "webview")]
            browser: None,
            #[cfg(feature = "webview")]
            browser_addr: String::new(),
            #[cfg(feature = "webview")]
            browser_status: None,
            #[cfg(feature = "webview")]
            browser_opening: false,
            #[cfg(feature = "webview")]
            pending_browser: Arc::new(Mutex::new(None)),
            #[cfg(feature = "webview")]
            pending_browser_error: Arc::new(Mutex::new(None)),
            #[cfg(feature = "webview")]
            pending_web3_test: false,
            #[cfg(feature = "webview")]
            pending_media_test: false,
            web3_host,
            uptime_secs: 0,
            started_at: std::time::Instant::now(),
            crash: CrashDialogState::new(),
            ai_config: aios_llm::default_config(),
            ai_input: String::new(),
            ai_output: Vec::new(),
            ai_busy: false,
            ai_status: "ready".into(),
            ai_system_prompt: "You are a helpful AI assistant.".into(),
            ai_presets: seed_presets(),
            ai_log: Vec::new(),
            ai_stream: Arc::new(Mutex::new(String::new())),
            pending_ai: Arc::new(Mutex::new(None)),
            ipc_traffic: 0,
            runtime,
            runtime_poll_at: std::time::Instant::now(),
            swap_history: Vec::new(),
            net_config: NetworkConfig::default(),
            net_status: None,
            fm: None,
            fm_rt: None,
            fm_ack: None,
            fm_preview: None,
            fm_error: None,
            fm_input: None,
            fm_input_buf: String::new(),
            hw_engine: hw_init.0,
            hw_views: hw_init.1,
            hw_toasts: hw_init.2,
            hw_hotplug,
            sys_hub: Some(Arc::new(aios_sys_control::SysControlHub::defaults())),
            sys_rt: tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .ok(),
            sys_snap: aios_sys_control::SysStatusSnapshot::default(),
            sys_last_poll: std::time::Instant::now(),
            voice: VoiceControl::default(),
        }
    }

    /// Load persisted desktop settings and optionally restore the last window
    /// session. Called by `main`, never by tests, so test state stays isolated.
    pub fn desktop_startup(&mut self) {
        self.desktop_settings = desktop_settings::load();
        self.theme = AiosTheme::from_settings(&self.desktop_settings);
        self.zoom_pending = true;
        self.settings_status = None;
        let restored = self.desktop_load_session();
        if !restored && self.desktop_settings.open_dashboard_on_start {
            self.open_app(DesktopApp::Dashboard);
        }
    }

    /// Reopen the previous window list when the session setting is enabled.
    pub fn desktop_load_session(&mut self) -> bool {
        if !self.desktop_settings.remember_windows {
            return false;
        }
        let mut restored = 0usize;
        for app in desktop_settings::load_session() {
            if DesktopApp::all().contains(&app) {
                self.desktop.open(app);
                restored += 1;
            }
        }
        if restored > 0 {
            self.add_log(format!("Restored {restored} desktop windows"));
        }
        restored > 0
    }

    /// Persist the current open-window list when the session setting is on.
    pub fn desktop_save_session(&mut self) {
        if !self.desktop_settings.remember_windows {
            return;
        }
        let apps: Vec<DesktopApp> = self
            .desktop
            .windows
            .iter()
            .filter(|window| window.open)
            .map(|window| window.app)
            .collect();
        if let Err(error) = desktop_settings::save_session(&apps) {
            log::warn!("desktop session save failed: {error}");
        }
    }

    /// Write settings to disk and update the Settings-window status line.
    pub fn desktop_save_settings(&mut self) {
        match desktop_settings::save(&self.desktop_settings) {
            Ok(()) => {
                self.settings_dirty = false;
                self.settings_status = Some(format!(
                    "Сохранено: {}",
                    desktop_settings::settings_path().display()
                ));
            }
            Err(error) => {
                self.settings_status = Some(format!("Ошибка сохранения: {error}"));
            }
        }
    }

    /// React to an edit in the Settings window: refresh palette, zoom and dirty flag.
    pub fn desktop_settings_edited(&mut self, ctx: &egui::Context) {
        self.desktop_settings.normalize();
        self.theme = AiosTheme::from_settings(&self.desktop_settings);
        self.settings_dirty = true;
        self.settings_status = Some("Есть несохранённые изменения".into());
        ctx.set_zoom_factor(self.desktop_settings.ui_scale);
        ctx.request_repaint();
    }

    /// Restore factory defaults and persist them immediately.
    pub fn desktop_reset_settings(&mut self, ctx: &egui::Context) {
        self.desktop_settings = DesktopSettings::default();
        self.theme = AiosTheme::from_settings(&self.desktop_settings);
        self.settings_dirty = false;
        ctx.set_zoom_factor(self.desktop_settings.ui_scale);
        ctx.request_repaint();
        match desktop_settings::save(&self.desktop_settings) {
            Ok(()) => {
                self.settings_status = Some(format!(
                    "Настройки сброшены и сохранены: {}",
                    desktop_settings::settings_path().display()
                ));
            }
            Err(error) => self.settings_status = Some(format!("Ошибка сохранения: {error}")),
        }
        self.add_log("Desktop settings reset to defaults".into());
    }

    /// True when settings differ from the last persisted version.
    pub fn settings_dirty(&self) -> bool {
        self.settings_dirty
    }

    /// Start the system threads only (scheduler tick and watchdog
    /// heartbeat). Called only from `main` so GUI tests never spawn threads.
    pub fn start_runtime(&mut self) {
        self.runtime.start();
        if self.runtime.is_started() {
            self.add_log("Live runtime started".into());
        }
        self.refresh_blocks();
    }

    /// Poll the runtime at most every 250 ms: re-read processes, blocks,
    /// watchdog state, RAM usage and drain the IPC bus for the traffic
    /// counter. Hot-reload scan happens on the most infrequent cadence.
    pub fn poll_runtime(&mut self) {
        let now = std::time::Instant::now();
        if self.runtime_poll_at.elapsed() < std::time::Duration::from_millis(250) {
            return;
        }
        self.runtime_poll_at = now;

        let drained = self.runtime.drain_ipc();
        if drained > 0 {
            self.ipc_traffic = self.ipc_traffic.wrapping_add(drained);
        }
        self.runtime.poll_hot_reload();
        self.sync_runtime_snapshot();
    }

    /// Copy the current scheduler/watchdog state into the UI model.
    fn sync_runtime_snapshot(&mut self) {
        if let Ok(scheduler) = self.runtime.scheduler.lock() {
            self.processes = scheduler
                .all_processes()
                .into_iter()
                .map(|p| ProcessInfo {
                    pid: p.pid.0,
                    name: p.name.clone(),
                    priority: p.priority.to_string(),
                    state: p.state.to_string(),
                    ram_mb: p.ram_quota_mb,
                    cpu_ms: p.cpu_time_ms,
                    crashes: p.crash_count,
                })
                .collect();
            let (used, _total) = scheduler.ram_usage();
            self.ram_used = used;
            let total = self.ram_total.max(1);
            let pct = (used as f32 / total as f32).clamp(0.0, 1.0);
            self.ram_history.push(pct);
            if self.ram_history.len() > RAM_HISTORY_LEN {
                let overflow = self.ram_history.len() - RAM_HISTORY_LEN;
                self.ram_history.drain(0..overflow);
            }
            for fault in scheduler.fault_queue() {
                self.crash.present(fault.clone());
                if self.crash.is_open() {
                    break;
                }
            }
        }
        self.watchdog_state = match self.runtime.watchdog.lock().map(|w| w.state()) {
            Ok(aios_watchdog::watchdog::WatchdogState::Monitoring) => 0,
            Ok(aios_watchdog::watchdog::WatchdogState::Suspended) => 1,
            Ok(aios_watchdog::watchdog::WatchdogState::Recovering) => 2,
            _ => 3,
        };
    }

    /// Ship a dialog decision to the scheduler as an IPC `RecoveryDecision`
    /// (both directly and through the bus, so the round trip is exercised).
    fn apply_crash_outcome(&mut self) {
        let Some(outcome) = self.crash.take_outcome() else {
            return;
        };
        let pid = aios_process_mgr::task::ProcessId::new(outcome.pid);
        let result = {
            let Ok(mut scheduler) = self.runtime.scheduler.lock() else {
                return;
            };
            scheduler.resolve_fault(pid, outcome.action)
        };
        match result {
            Ok(()) => self.add_log(format!(
                "Crash dialog: {} applied to {}",
                outcome.action.name(),
                outcome.pid
            )),
            Err(e) => self.add_log(format!(
                "Crash dialog: recovery for {} failed: {}",
                outcome.pid, e
            )),
        }
    }

    /// Refresh Wi-Fi / battery / thermal snapshot at most every 2 seconds.
    ///
    /// Runs on the dedicated current-thread runtime so egui frames never
    /// touch an async context directly.
    pub fn sys_poll(&mut self) {
        if self.sys_last_poll.elapsed() < std::time::Duration::from_secs(2) {
            return;
        }
        let (Some(hub), Some(rt)) = (&self.sys_hub, &self.sys_rt) else {
            return;
        };
        hub.poll_power();
        self.sys_snap = rt.block_on(hub.refresh_status());
        self.sys_last_poll = std::time::Instant::now();
    }

    /// Start the file-manager engine on a dedicated tokio runtime.
    pub fn fm_init(&mut self) {
        let fm_root = data_dir().join("vfs_sandbox");
        match tokio::runtime::Runtime::new() {
            Ok(rt) => {
                let (fm, fm_ack) = {
                    let vfs: Arc<dyn VirtualFileSystem> =
                        Arc::new(AiosVfs::new(fm_root.clone()).expect("VFS root init"));
                    rt.block_on(async move { FileManager::new(vfs, Arc::new(AclContext::new())) })
                };
                self.fm = Some(fm);
                self.fm_rt = Some(rt);
                self.fm_ack = Some(fm_ack);
                self.add_log(format!("File manager started on {}", fm_root.display()));
            }
            Err(e) => {
                self.fm_error = Some(format!("FM runtime failed: {e}"));
                self.add_log(format!("FM runtime failed: {e}"));
            }
        }
    }

    /// Drain pending FM acknowledgements, updating the AI preview and log.
    pub fn poll_fm_acks(&mut self) {
        loop {
            let ack = match self.fm_ack.as_mut() {
                Some(rx) => match rx.try_recv() {
                    Ok(ack) => ack,
                    Err(_) => return,
                },
                None => return,
            };
            match ack {
                Ack::DirChanged { side } => self.add_log(format!("FM: {} refreshed", side.name())),
                Ack::Copied(s) => {
                    self.add_log(format!("FM: copied {} files ({} B)", s.files, s.bytes));
                }
                Ack::Moved(s) => self.add_log(format!("FM: moved {} files", s.files)),
                Ack::Deleted(s) => {
                    self.add_log(format!("FM: deleted {} files ({} B)", s.files, s.bytes));
                }
                Ack::CreatedDir { path } => {
                    self.add_log(format!("FM: created {}", path.to_uri()));
                }
                Ack::Renamed { from, to } => {
                    self.add_log(format!("FM: renamed {} -> {}", from.to_uri(), to.to_uri()));
                }
                Ack::View { preview, .. } => {
                    self.fm_preview = Some(preview);
                    self.add_log("FM: AI preview ready".into());
                }
                Ack::Error(e) => {
                    self.fm_error = Some(e.clone());
                    self.add_log(format!("FM: error: {e}"));
                }
            }
        }
    }

    /// Execute a file-manager action on the active panel.
    pub fn fm_act(&mut self, action: aios_fm::ui_tui::TuiAction) {
        let Some(fm) = self.fm.clone() else { return };
        match action {
            aios_fm::ui_tui::TuiAction::MoveUp { side } => fm.move_cursor(side, -1),
            aios_fm::ui_tui::TuiAction::MoveDown { side } => fm.move_cursor(side, 1),
            aios_fm::ui_tui::TuiAction::Enter { side } => {
                if fm.selected_is_dir(side) == Some(true) {
                    if let Some(path) = fm.selected(side) {
                        fm.send(Command::Navigate { side, path });
                    }
                } else if let Some(path) = fm.selected(side) {
                    fm.send(Command::View { path });
                }
            }
            aios_fm::ui_tui::TuiAction::GoUp { side } => {
                let parent = fm.panel_path(side).parent();
                fm.send(Command::Navigate { side, path: parent });
            }
            aios_fm::ui_tui::TuiAction::SwitchPanel => fm.switch_panel(),
            aios_fm::ui_tui::TuiAction::CopySelected => {
                let side = fm.active_side();
                if let (Some(src), Some(dst)) = (fm.selected(side), fm.default_target(side)) {
                    fm.send(Command::Copy { src, dst });
                    self.add_log("FM: copying...".into());
                }
            }
            aios_fm::ui_tui::TuiAction::MoveSelected => {
                let side = fm.active_side();
                if let (Some(src), Some(dst)) = (fm.selected(side), fm.default_target(side)) {
                    fm.send(Command::Move { src, dst });
                    self.add_log("FM: moving...".into());
                }
            }
            aios_fm::ui_tui::TuiAction::DeleteSelected => {
                let side = fm.active_side();
                if let Some(path) = fm.selected(side) {
                    fm.send(Command::Delete { path });
                    self.add_log("FM: deleting...".into());
                }
            }
            aios_fm::ui_tui::TuiAction::Mkdir { .. } => {
                self.fm_input = Some(FmInput::Mkdir);
                self.fm_input_buf.clear();
            }
            aios_fm::ui_tui::TuiAction::Rename { .. } => {
                let side = fm.active_side();
                if fm.selected(side).is_some() {
                    self.fm_input = Some(FmInput::Rename);
                    self.fm_input_buf.clear();
                }
            }
            aios_fm::ui_tui::TuiAction::ViewSelected => {
                let side = fm.active_side();
                if let Some(path) = fm.selected(side) {
                    fm.send(Command::View { path });
                    self.add_log("FM: AI preview...".into());
                }
            }
            aios_fm::ui_tui::TuiAction::ToggleSort { side } => fm.toggle_sort(side),
            aios_fm::ui_tui::TuiAction::GrantHostRead => {
                fm.send(Command::GrantHostRead);
                self.add_log("FM: granted vfs:host:read".into());
            }
            aios_fm::ui_tui::TuiAction::GrantHostWrite => {
                fm.send(Command::GrantHostWrite);
                self.add_log("FM: granted vfs:host:write".into());
            }
            aios_fm::ui_tui::TuiAction::Refresh { side } => fm.send(Command::Refresh { side }),
            aios_fm::ui_tui::TuiAction::Close => {
                self.fm_preview = None;
            }
        }
    }

    /// Refresh Hardware & Drivers tab data from the engine (views + toasts).
    pub fn hw_refresh(&mut self) {
        let Some(engine) = &mut self.hw_engine else {
            return;
        };
        self.hw_views = engine.device_views();
        let fresh = engine.pop_toasts(10);
        if !fresh.is_empty() {
            self.hw_toasts.extend(fresh);
            if self.hw_toasts.len() > 24 {
                let excess = self.hw_toasts.len() - 24;
                self.hw_toasts.drain(0..excess);
            }
        }
    }

    /// Apply actions emitted by the Hardware & Drivers panel (F9).
    pub fn apply_hw_actions(&mut self, actions: Vec<aios_autohal::ui_gui::GuiAction>) {
        let Some(engine) = &mut self.hw_engine else {
            return;
        };
        for action in actions {
            match action {
                aios_autohal::ui_gui::GuiAction::Rescan => {
                    engine.rescan(&self.hardware);
                }
                aios_autohal::ui_gui::GuiAction::Update { index } => {
                    if let Some(dev) = self.hw_views.get(index) {
                        engine.provision_blocking(dev.fingerprint.clone());
                    }
                }
                aios_autohal::ui_gui::GuiAction::Rollback { index } => {
                    if let Some(dev) = self.hw_views.get(index) {
                        engine.rollback_to_generic(&dev.fingerprint);
                    }
                }
                aios_autohal::ui_gui::GuiAction::Uninstall { index } => {
                    if let Some(dev) = self.hw_views.get(index) {
                        engine.uninstall_driver(&dev.driver_id);
                    }
                }
                aios_autohal::ui_gui::GuiAction::SetCapabilities { index, caps } => {
                    if let Some(dev) = self.hw_views.get(index) {
                        engine.set_cap_override(&dev.driver_id, caps);
                    }
                }
            }
        }
    }

    /// Drain hot-plug events from the background monitor and apply them to the
    /// engine (provision on arrival, unload on removal). Cheap when idle.
    pub fn hw_poll_hotplug(&mut self) {
        let events = match &self.hw_hotplug {
            Some(monitor) => monitor.drain(),
            None => return,
        };
        if events.is_empty() {
            return;
        }
        let Some(engine) = &mut self.hw_engine else {
            return;
        };
        for event in events {
            match event {
                aios_autohal::HotplugEvent::Added(fp) => engine.provision_blocking(fp),
                aios_autohal::HotplugEvent::Removed(fp) => engine.remove_device(&fp),
            }
        }
        self.hw_refresh();
    }

    /// Confirm the active Files-tab modal input (mkdir / rename).
    pub fn fm_confirm_input(&mut self) {
        let name = self.fm_input_buf.trim().to_string();
        let mode = self.fm_input.take();
        self.fm_input_buf.clear();
        if name.is_empty() {
            return;
        }
        let Some(fm) = self.fm.clone() else { return };
        let side = fm.active_side();
        match mode {
            Some(FmInput::Mkdir) => fm.send(Command::Mkdir {
                side,
                parent: fm.panel_path(side),
                name,
            }),
            Some(FmInput::Rename) => {
                if let Some(from) = fm.selected(side) {
                    let to = from.parent().join(&name);
                    fm.send(Command::Rename { side, from, to });
                }
            }
            None => {}
        }
    }

    /// Map a GUI key to a file-manager action on the given panel side.
    fn fm_key_action(k: egui::Key, side: PanelSide) -> Option<aios_fm::ui_tui::TuiAction> {
        use aios_fm::ui_tui::TuiAction;
        match k {
            egui::Key::ArrowUp => Some(TuiAction::MoveUp { side }),
            egui::Key::ArrowDown => Some(TuiAction::MoveDown { side }),
            egui::Key::Tab => Some(TuiAction::SwitchPanel),
            egui::Key::Enter => Some(TuiAction::Enter { side }),
            egui::Key::Backspace => Some(TuiAction::GoUp { side }),
            egui::Key::F3 => Some(TuiAction::ViewSelected),
            egui::Key::F5 => Some(TuiAction::CopySelected),
            egui::Key::F6 => Some(TuiAction::MoveSelected),
            egui::Key::F7 => Some(TuiAction::Mkdir { side }),
            egui::Key::F8 => Some(TuiAction::DeleteSelected),
            egui::Key::F9 => Some(TuiAction::ToggleSort { side }),
            egui::Key::R => Some(TuiAction::Refresh { side }),
            egui::Key::G => Some(TuiAction::GrantHostRead),
            egui::Key::W => Some(TuiAction::GrantHostWrite),
            egui::Key::Escape => Some(TuiAction::Close),
            _ => None,
        }
    }

    pub fn add_log(&mut self, msg: String) {
        self.log_messages.push(msg);
        if self.log_messages.len() > 200 {
            self.log_messages.remove(0);
        }
    }

    pub fn refresh_processes(&mut self) {
        self.sync_runtime_snapshot();
    }

    pub fn refresh_blocks(&mut self) {
        let Ok(registry) = self.runtime.registry.lock() else {
            return;
        };
        let graph = registry.dependency_graph();
        let mut infos = Vec::new();
        for id in registry.all_ids() {
            let Ok(entry) = registry.get(id) else {
                continue;
            };
            let deps = graph.dependencies_of(&entry.manifest.name);
            let dependents = graph.dependents_of(&entry.manifest.name);
            infos.push(BlockInfo {
                id: entry.manifest.id.0,
                name: entry.manifest.name.clone(),
                version: entry.manifest.version.clone(),
                state: format!("{:?}", entry.state),
                size: entry.binary.len(),
                deps,
                dependents,
            });
        }
        drop(registry);
        infos.sort_by(|a, b| a.name.cmp(&b.name));
        self.blocks = infos;
        self.sync_dependency_view(&graph);
    }

    /// Refresh the Deps tab model from the live dependency graph.
    ///
    /// Keeps `dep_blocks` (every registered block), `dep_edges` (block ->
    /// dependency pairs) and `dep_load_order` (topological order) in sync with
    /// the registry so the tab reflects the running topology.
    fn sync_dependency_view(&mut self, graph: &aios_block_mgr::dependency::DependencyGraph) {
        let mut names: Vec<String> = self.blocks.iter().map(|b| b.name.clone()).collect();
        names.sort();
        self.dep_blocks = names;

        let mut edges: Vec<(String, String)> = Vec::new();
        for block in &self.dep_blocks {
            for dep in graph.dependencies_of(block) {
                edges.push((block.clone(), dep));
            }
        }
        edges.sort();
        self.dep_edges = edges;

        self.dep_load_order = graph.load_order().unwrap_or_default();
    }

    /// One-line block loader summary for the Blocks tab, mirroring the TUI:
    /// `base [...] | disk [...] | failed N | live M`, where `live` is the number
    /// of currently-resident registry blocks.
    pub fn block_load_summary(&self) -> String {
        self.runtime.loader_report().summary_line(self.blocks.len())
    }

    pub fn kill_process(&mut self, pid: u64) {
        {
            let scheduler = self.runtime.scheduler.clone();
            let Ok(mut scheduler) = scheduler.lock() else {
                self.add_log("Kill failed: scheduler unavailable".into());
                self.refresh_processes();
                return;
            };
            if let Ok(p) = scheduler.kill_process(ProcessId(pid)) {
                self.add_log(format!("Killed {} (PID {pid})", p.name));
            }
        }
        self.refresh_processes();
    }

    pub fn suspend_process(&mut self, pid: u64) {
        {
            let scheduler = self.runtime.scheduler.clone();
            let Ok(mut scheduler) = scheduler.lock() else {
                self.refresh_processes();
                return;
            };
            if let Err(e) = scheduler.suspend_process(ProcessId(pid)) {
                self.add_log(format!("Suspend failed: {e}"));
            }
        }
        self.refresh_processes();
    }

    pub fn resume_process(&mut self, pid: u64) {
        {
            let scheduler = self.runtime.scheduler.clone();
            let Ok(mut scheduler) = scheduler.lock() else {
                self.refresh_processes();
                return;
            };
            if let Err(e) = scheduler.resume_process(ProcessId(pid)) {
                self.add_log(format!("Resume failed: {e}"));
            }
        }
        self.refresh_processes();
    }

    pub fn load_block(&mut self, name: String, version: String) {
        let binary_path = self
            .runtime
            .blocks_dir
            .join(format!("{name}_{version}.wasm"));
        let binary = match std::fs::read(&binary_path) {
            Ok(b) => b,
            Err(e) => {
                self.add_log(format!("Load {name} v{version} failed: {e}"));
                return;
            }
        };
        {
            let registry = self.runtime.registry.clone();
            let Ok(mut registry) = registry.lock() else {
                self.add_log("Load failed: registry unavailable".into());
                return;
            };
            match BlockLoader::load_from_binary(&mut registry, &name, &version, binary) {
                Ok(_) => self.add_log(format!("Loaded {name} v{version}")),
                Err(e) => self.add_log(format!("Load {name} failed: {e}")),
            }
        }
        self.refresh_blocks();
    }

    pub fn unload_block(&mut self, id: u32) {
        {
            let registry = self.runtime.registry.clone();
            let Ok(mut registry) = registry.lock() else {
                self.refresh_blocks();
                return;
            };
            match registry.unload_block(BlockId::new(id)) {
                Ok(entry) => self.add_log(format!("Unloaded {} (ID {id})", entry.manifest.name)),
                Err(e) => self.add_log(format!("Unload failed: {e}")),
            }
        }
        self.refresh_blocks();
    }

    /// Hot-swap a live block from the semantics of the *installed* store copy:
    /// verifies the file exists, runs the live-update engine and then swaps
    /// the registry binary so the new version is served immediately. The swap
    /// is recorded in the live-update history and mirrored on the UI log.
    pub fn hot_swap_block(&mut self, name: String) {
        let installed = match self.runtime.installer.find_installed(&name) {
            Some(b) => b,
            None => {
                self.add_log(format!("Hot-swap {name}: no installed store copy"));
                return;
            }
        };
        let binary = match std::fs::read(&installed.path) {
            Ok(b) => b,
            Err(e) => {
                self.add_log(format!("Hot-swap {name} failed: {e}"));
                return;
            }
        };
        let new_version = installed.manifest.version.clone();

        let current = {
            let registry = self.runtime.registry.clone();
            let Ok(registry) = registry.lock() else {
                return;
            };
            registry.find_by_name(&name).map(|e| {
                (
                    e.manifest.id.0,
                    e.binary.clone(),
                    e.manifest.version.clone(),
                )
            })
        };
        let Some((block_id, old_binary, old_version)) = current else {
            self.add_log(format!("Hot-swap {name}: block not loaded in registry"));
            return;
        };

        let swap_result = {
            let live_update = self.runtime.live_update.clone();
            let bus = self.runtime.ipc_bus.clone();
            let Ok(mut live_update) = live_update.lock() else {
                return;
            };
            let Ok(mut bus) = bus.lock() else {
                return;
            };
            let new_hash = aios_core::crypto::compute_sha256_bytes(&binary);
            live_update.perform_swap(
                block_id,
                old_binary,
                old_version,
                Vec::new(),
                binary.clone(),
                new_version.clone(),
                new_hash,
                &mut bus,
                None,
            )
        };

        match swap_result {
            Ok(()) => {
                let swapped = {
                    let registry = self.runtime.registry.clone();
                    let Ok(mut registry) = registry.lock() else {
                        return;
                    };
                    registry
                        .swap_binary(BlockId::new(block_id), binary.clone(), new_version.clone())
                        .is_ok()
                };
                if swapped {
                    self.swap_history.push(format!("{name} -> v{new_version}"));
                    self.add_log(format!("Hot-swapped {name} to v{new_version}"));
                }
            }
            Err(e) => self.add_log(format!("Hot-swap {name} failed: {e}")),
        }
        self.refresh_blocks();
    }

    pub fn search_marketplace(&mut self) {
        self.sync_marketplace();
        if self.marketplace_search.is_empty() {
            self.marketplace_status = None;
        } else {
            let q = self.marketplace_search.to_lowercase();
            let count = self
                .marketplace_entries
                .iter()
                .filter(|e| {
                    e.name.to_lowercase().contains(&q)
                        || e.description.to_lowercase().contains(&q)
                        || e.tags.iter().any(|t| t.to_lowercase().contains(&q))
                })
                .count();
            self.marketplace_status = Some(format!("Found {count} matching blocks"));
        }
    }

    /// Copy the in-memory marketplace catalog + store state into the UI
    /// model. A block is "Installed" when the store has a concrete file.
    fn sync_marketplace(&mut self) {
        let (mut entries, installed) = {
            let Ok(marketplace) = self.runtime.marketplace.lock() else {
                return;
            };
            let repo = marketplace
                .list_repo("official")
                .into_iter()
                .map(|m| MarketplaceEntry {
                    name: m.name.clone(),
                    version: m.version.clone(),
                    author: m.author.clone(),
                    description: m.description.clone(),
                    status: "Available".into(),
                    tags: m.tags.clone(),
                    downloads: m.downloads,
                })
                .collect::<Vec<_>>();
            (repo, self.runtime.installer.list_installed())
        };
        for entry in entries.iter_mut() {
            if installed.iter().any(|b| b.manifest.name == entry.name) {
                entry.status = "Installed".into();
            }
        }
        self.marketplace_entries = entries;
    }

    /// Install a block from the internal catalog into the AIOS store: writes
    /// a real `<name>_<version>.wasm` + sidecar manifest, registers it in the
    /// registry and marks the offer as Installed.
    pub fn install_block(&mut self, name: String) {
        self.marketplace_status = Some(format!("Installing {name}..."));
        let installed = self.runtime.installer.find_installed(&name);
        if installed.is_some() {
            self.marketplace_status = Some(format!("Installed {name}"));
            self.add_log(format!("Block {name} already installed"));
            self.sync_marketplace();
            return;
        }
        let meta = {
            let Ok(marketplace) = self.runtime.marketplace.lock() else {
                return;
            };
            marketplace
                .search(&name)
                .into_iter()
                .find(|m| m.name == name && m.version == "1.0.0")
                .cloned()
        };
        let Some(meta) = meta else {
            self.marketplace_status = Some(format!("Catalog has no '{name}'"));
            self.add_log(format!("Install {name}: not in catalog"));
            return;
        };
        let placeholder: Vec<u8> = format!(
            "(module (memory 1) (func (export \"init\")) (func (export \"start\"))) ; {name} env"
        )
        .into_bytes();
        let manifest = ManifestInfo {
            name: meta.name,
            version: meta.version,
            description: meta.description,
            author: meta.author,
            capabilities: HashSet::new(),
            wasm_size_bytes: placeholder.len() as u64,
            wasm_sha256: String::new(),
            signature: None,
            store_url: None,
        };
        match self
            .runtime
            .installer
            .install_from_bytes(manifest.clone(), &placeholder)
        {
            Ok(installed) => {
                {
                    let registry_handle = self.runtime.registry.clone();
                    let guard = registry_handle.lock();
                    if let Ok(mut registry) = guard {
                        let _ = BlockLoader::load_from_binary(
                            &mut registry,
                            &manifest.name,
                            &manifest.version,
                            placeholder.clone(),
                        );
                    }
                }
                {
                    let marketplace_handle = self.runtime.marketplace.clone();
                    let guard = marketplace_handle.lock();
                    if let Ok(mut marketplace) = guard {
                        let _ = marketplace.install_block(
                            "official",
                            &manifest.name,
                            &manifest.version,
                            installed.path.display().to_string(),
                        );
                    }
                }
                self.marketplace_status =
                    Some(format!("Installed {} v{}", manifest.name, manifest.version));
                self.add_log(format!(
                    "Installed {} v{} -> {}",
                    manifest.name,
                    manifest.version,
                    installed.path.display()
                ));
            }
            Err(e) => {
                self.marketplace_status = Some(format!("Install failed: {e}"));
                self.add_log(format!("Install {name} failed: {e}"));
            }
        }
        self.sync_marketplace();
        self.refresh_blocks();
    }

    /// Refresh the installed copy of a block from the catalog. When the
    /// catalog lists a newer version the store is upgraded and the registry
    /// binary swapped; otherwise the store copy is re-installed as-is.
    pub fn update_block(&mut self, name: String) {
        let installed = match self.runtime.installer.find_installed(&name) {
            Some(b) => b,
            None => {
                self.marketplace_status = Some(format!("{name} is not installed"));
                self.add_log(format!("Update {name}: not installed"));
                return;
            }
        };
        let catalog_version = {
            let Ok(marketplace) = self.runtime.marketplace.lock() else {
                return;
            };
            marketplace
                .search(&name)
                .into_iter()
                .map(|m| m.version.clone())
                .max()
        };
        let Some(target_version) = catalog_version else {
            self.marketplace_status = Some(format!("{name} is not in the catalog"));
            return;
        };
        if target_version == installed.manifest.version {
            self.marketplace_status = Some(format!("{name} is up to date (v{target_version})"));
            self.add_log(format!("Update {name}: already v{target_version}"));
            return;
        }
        self.install_block(name.clone());
        self.marketplace_status = Some(format!("Updated {name} to v{target_version}"));
        self.add_log(format!("Updated {name} to v{target_version}"));
    }

    /// Remove a block from the AIOS store and unload it from the registry.
    pub fn uninstall_block(&mut self, name: String) {
        match self.runtime.installer.uninstall(&name) {
            Ok(_) => {
                {
                    let registry_handle = self.runtime.registry.clone();
                    let id = {
                        let guard = registry_handle.lock();
                        if let Ok(registry) = guard {
                            registry.find_by_name(&name).map(|e| e.manifest.id)
                        } else {
                            None
                        }
                    };
                    if let Some(id) = id {
                        let guard = registry_handle.lock();
                        if let Ok(mut registry) = guard {
                            let _ = registry.unload_block(id);
                        }
                    }
                }
                {
                    let marketplace_handle = self.runtime.marketplace.clone();
                    let guard = marketplace_handle.lock();
                    if let Ok(mut marketplace) = guard {
                        let _ = marketplace.uninstall_block(&name);
                    }
                }
                self.marketplace_status = Some(format!("Uninstalled {name}"));
                self.add_log(format!("Uninstalled {name}"));
            }
            Err(e) => {
                self.marketplace_status = Some(format!("Uninstall failed: {e}"));
                self.add_log(format!("Uninstall {name} failed: {e}"));
            }
        }
        self.sync_marketplace();
        self.refresh_blocks();
    }

    #[cfg(feature = "webview")]
    pub fn browser_active(&self) -> bool {
        self.browser.is_some()
    }

    /// Start opening the native browser on a background thread. The UI stays
    /// responsive and repeated calls are ignored while an open is in flight.
    #[cfg(feature = "webview")]
    fn start_browser_open(&mut self, target: String) {
        if self.browser.is_some() || self.browser_opening {
            return;
        }
        self.browser_opening = true;
        if let Ok(mut slot) = self.pending_browser.lock() {
            *slot = None;
        }
        if let Ok(mut slot) = self.pending_browser_error.lock() {
            *slot = None;
        }
        self.browser_status = Some(format!("Opening browser: {target}"));
        self.add_log(format!("Browser opening: {target}"));

        let slot = self.pending_browser.clone();
        let err_slot = self.pending_browser_error.clone();
        let web3_host = self.web3_host.clone();
        std::thread::spawn(move || {
            match aios_webview::WebBrowser::open_with_web3(&target, web3_host) {
                Ok(browser) => {
                    if let Ok(mut guard) = slot.lock() {
                        *guard = Some(browser);
                    }
                }
                Err(e) => {
                    if let Ok(mut guard) = err_slot.lock() {
                        *guard = Some(e);
                    }
                }
            }
        });
    }

    /// Pick up the result of a background browser open, if it has finished.
    #[cfg(feature = "webview")]
    fn poll_browser_open(&mut self) {
        if !self.browser_opening {
            return;
        }
        let err = self
            .pending_browser_error
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .take();
        if let Some(e) = err {
            self.browser_opening = false;
            self.browser_status = Some(format!("Failed to open browser: {e}"));
            self.add_log(format!("Browser failed to open: {e}"));
            return;
        }
        let got = {
            let mut slot = self
                .pending_browser
                .lock()
                .unwrap_or_else(|p| p.into_inner());
            slot.take()
        };
        if let Some(browser) = got {
            self.browser_opening = false;
            if self.pending_media_test {
                self.pending_media_test = false;
                if let Err(error) = browser.load_html(crate::tabs::web::MEDIA_TEST_HTML) {
                    self.browser_status = Some(format!("Failed to load media test page: {error}"));
                } else {
                    self.browser_status = Some("Media test page opened".into());
                }
            } else if self.pending_web3_test {
                self.pending_web3_test = false;
                if let Err(error) = browser.load_html(crate::tabs::wallet::WEB3_TEST_HTML) {
                    self.browser_status = Some(format!("Failed to load Web3 test page: {error}"));
                } else {
                    self.browser_status = Some("Web3 test page opened".into());
                }
            } else {
                self.browser_status = Some("Browser opened".into());
            }
            self.browser = Some(browser);
            self.add_log("Browser opened".into());
        }
    }

    #[cfg(feature = "webview")]
    pub fn open_browser(&mut self) -> Result<(), String> {
        if self.browser.is_some() {
            return Ok(());
        }
        let target = aios_webview::resolve_target(self.browser_addr.trim());
        self.start_browser_open(target);
        Ok(())
    }

    /// Open the local Web3 provider test page in the native browser.
    #[cfg(feature = "webview")]
    pub fn open_web3_test_page(&mut self) -> Result<(), String> {
        if let Some(browser) = self.browser.as_ref() {
            browser.load_html(crate::tabs::wallet::WEB3_TEST_HTML)?;
            self.browser_status = Some("Web3 test page opened".into());
            return Ok(());
        }
        self.pending_web3_test = true;
        self.start_browser_open("about:blank".into());
        Ok(())
    }

    /// Open a local page that exercises image, video and audio rendering.
    #[cfg(feature = "webview")]
    pub fn open_media_test_page(&mut self) -> Result<(), String> {
        if let Some(browser) = self.browser.as_ref() {
            browser.load_html(crate::tabs::web::MEDIA_TEST_HTML)?;
            self.browser_status = Some("Media test page opened".into());
            return Ok(());
        }
        self.pending_media_test = true;
        self.start_browser_open("about:blank".into());
        Ok(())
    }

    #[cfg(feature = "webview")]
    pub fn navigate_browser(&mut self, input: &str) -> Result<(), String> {
        let target = aios_webview::resolve_target(input);
        match self.browser.as_ref() {
            Some(browser) => {
                browser.navigate(&target)?;
                self.browser_status = Some(format!("Navigate: {target}"));
            }
            None => {
                self.add_log(format!("Browser -> {target}"));
                self.start_browser_open(target);
            }
        }
        Ok(())
    }

    #[cfg(feature = "webview")]
    pub fn browser_back(&mut self) -> Result<(), String> {
        match self.browser.as_ref() {
            Some(browser) => {
                browser.back()?;
                self.browser_status = Some("History: back".into());
                Ok(())
            }
            None => Err("Browser is not open".into()),
        }
    }

    #[cfg(feature = "webview")]
    pub fn browser_forward(&mut self) -> Result<(), String> {
        match self.browser.as_ref() {
            Some(browser) => {
                browser.forward()?;
                self.browser_status = Some("History: forward".into());
                Ok(())
            }
            None => Err("Browser is not open".into()),
        }
    }

    #[cfg(feature = "webview")]
    pub fn close_browser(&mut self) {
        self.browser_opening = false;
        self.pending_web3_test = false;
        self.pending_media_test = false;
        if let Ok(mut slot) = self.pending_browser.lock() {
            *slot = None;
        }
        if let Ok(mut slot) = self.pending_browser_error.lock() {
            *slot = None;
        }
        if self.browser.is_some() {
            self.browser = None;
            self.browser_status = Some("Browser closed".into());
            self.add_log("Browser closed".into());
        }
    }

    /// Send the current AI input as a query (or a `/command`) on a background
    /// thread using its own tokio runtime; the UI stays responsive and the
    /// answer streams into `ai_stream` token-by-token.
    pub fn ai_send(&mut self) {
        let input = self.ai_input.trim().to_string();
        if input.is_empty() || self.ai_busy {
            return;
        }
        self.ai_input.clear();
        if let Some(cmd) = input.strip_prefix('/') {
            self.ai_command(cmd);
            return;
        }
        self.ai_output.push(format!("> {input}"));
        self.ai_log.push(AiMessage {
            role: "user".into(),
            text: input.clone(),
        });
        let config = self.ai_config.clone();
        let system = self.ai_system_prompt.clone();
        let slot = self.pending_ai.clone();
        let stream = self.ai_stream.clone();
        self.ai_busy = true;
        self.ai_status = "streaming...".into();
        if let Ok(mut s) = stream.lock() {
            s.clear();
        }
        std::thread::spawn(move || {
            let result = match tokio::runtime::Runtime::new() {
                Ok(rt) => {
                    let engine = aios_llm::LlmEngine::from_config(config.clone());
                    let req = aios_llm::LlmRequest {
                        system_prompt: system,
                        user_prompt: input,
                        max_tokens: config.max_tokens,
                        temperature: config.temperature,
                    };
                    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
                    rt.spawn(async move { engine.query_stream(&req, tx).await });
                    let mut full = String::new();
                    let mut error: Option<String> = None;
                    while let Some(item) = rx.blocking_recv() {
                        match item {
                            Ok(delta) => {
                                full.push_str(&delta);
                                if let Ok(mut s) = stream.lock() {
                                    s.push_str(&delta);
                                }
                            }
                            Err(e) => {
                                error = Some(e.to_string());
                                break;
                            }
                        }
                    }
                    match error {
                        Some(e) => Err(e),
                        None => Ok(full),
                    }
                }
                Err(e) => Err(format!("runtime init failed: {e}")),
            };
            if let Ok(mut guard) = slot.lock() {
                *guard = Some(result);
            }
        });
    }

    /// Pick up the result of a background AI query, if it has finished.
    pub fn poll_ai(&mut self) {
        let got = {
            let mut slot = self.pending_ai.lock().unwrap_or_else(|p| p.into_inner());
            slot.take()
        };
        if let Some(result) = got {
            self.ai_busy = false;
            let tail = {
                let mut s = self
                    .ai_stream
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                let tail = s.clone();
                s.clear();
                tail
            };
            match result {
                Ok(text) => {
                    let chars = text.len();
                    if !tail.trim().is_empty() {
                        self.ai_output.push(tail.clone());
                        self.ai_log.push(AiMessage {
                            role: "assistant".into(),
                            text: tail,
                        });
                        self.ai_save_chat();
                    }
                    self.ai_status = "ready".into();
                    self.add_log(format!("AI: query returned {chars} chars"));
                }
                Err(e) => {
                    if !tail.trim().is_empty() {
                        self.ai_output.push(tail);
                    }
                    self.ai_output.push(format!("[error] {e}"));
                    self.ai_status = "error".into();
                    self.add_log(format!("AI: query failed: {e}"));
                }
            }
        }
    }

    /// Handle a slash command locally (same grammar as the TUI AI Console).
    pub fn ai_command(&mut self, cmd: &str) {
        let mut parts = cmd.splitn(2, char::is_whitespace);
        let name = parts.next().unwrap_or("");
        let arg = parts.next().unwrap_or("").trim();
        match name {
            "help" => {
                for l in [
                    "/help            open this panel",
                    "/status          show backend, model and parameter info",
                    "/clear           clear the chat output",
                    "/history         list the recent prompts",
                    "/system <text>   set the system prompt",
                    "/model <name>    set the model",
                    "/backend <kind>  groq | openrouter | google | micro | full",
                    "/key <api-key>   set the API key (no argument clears it)",
                    "/temp <0.0-2.0>  set sampling temperature",
                    "/tokens <1-8192> set max output tokens",
                    "/preset <name>   apply a prompt template",
                    "/preset <name> <text>  save a template | list | del <name>",
                    "/save            persist the chat to disk",
                    "/load            restore the chat from disk",
                ] {
                    self.ai_output.push(format!("  {l}"));
                }
            }
            "clear" => self.ai_output.clear(),
            "history" => {
                if self.ai_log.is_empty() {
                    self.ai_output.push("  history is empty".into());
                } else {
                    for msg in self.ai_log.iter().filter(|m| m.role == "user") {
                        self.ai_output.push(format!("  > {}", msg.text));
                    }
                }
            }
            "system" => {
                if arg.is_empty() {
                    self.ai_output
                        .push(format!("  system prompt: {}", self.ai_system_prompt));
                } else {
                    self.ai_system_prompt = arg.to_string();
                    self.ai_output.push("  system prompt updated".into());
                }
            }
            "preset" => {
                let (pname, ptext) = match arg.split_once(char::is_whitespace) {
                    Some((n, t)) => (n, t.trim()),
                    None => (arg, ""),
                };
                if pname == "list" || pname.is_empty() {
                    if self.ai_presets.is_empty() {
                        self.ai_output.push("  no presets defined".into());
                    } else {
                        self.ai_output
                            .push(format!("  presets ({}):", self.ai_presets.len()));
                        for (name, text) in self.ai_presets.iter() {
                            let preview: String = text.chars().take(60).collect();
                            self.ai_output
                                .push(format!("    /preset {name} — {preview}"));
                        }
                    }
                } else if pname == "del" && !ptext.is_empty() {
                    if self.ai_presets.remove(ptext).is_some() {
                        self.ai_save_presets();
                        self.ai_output.push(format!("  preset '{ptext}' deleted"));
                    } else {
                        self.ai_output.push(format!("  preset '{ptext}' not found"));
                    }
                } else if !ptext.is_empty() {
                    self.ai_presets.insert(pname.to_string(), ptext.to_string());
                    self.ai_save_presets();
                    self.ai_output.push(format!("  preset '{pname}' saved"));
                } else if let Some(text) = self.ai_presets.get(pname) {
                    self.ai_system_prompt = text.clone();
                    self.ai_output
                        .push(format!("  preset '{pname}' applied as system prompt"));
                } else {
                    self.ai_output.push(format!(
                        "  preset '{pname}' not found — define: /preset {pname} <text>"
                    ));
                }
            }
            "save" => {
                self.ai_save_chat();
                self.ai_output
                    .push(format!("  chat saved to {}", chat_path().display()));
            }
            "load" => {
                self.ai_restore_chat();
                self.ai_output
                    .push(format!("  chat restored from {}", chat_path().display()));
            }
            "status" => {
                let backend = match self.ai_config.backend {
                    aios_llm::BackendKind::Cloud(ref p) => {
                        format!("cloud/{}", aios_llm::provider_name(p))
                    }
                    aios_llm::BackendKind::MicroLocal => "local/micro".into(),
                    aios_llm::BackendKind::FullLocal => "local/full".into(),
                };
                self.ai_output.push(format!(
                    "  {backend} | {} | temp {} | tokens {}",
                    self.ai_config.model, self.ai_config.temperature, self.ai_config.max_tokens
                ));
            }
            "model" => {
                if arg.is_empty() {
                    self.ai_output
                        .push(format!("  model: {}", self.ai_config.model));
                } else {
                    self.ai_config.model = arg.to_string();
                    self.ai_output.push(format!("  model set to '{arg}'"));
                }
            }
            "backend" => {
                match arg {
                    "groq" => {
                        self.ai_config.backend =
                            aios_llm::BackendKind::Cloud(aios_llm::CloudProvider::Groq);
                    }
                    "openrouter" => {
                        self.ai_config.backend =
                            aios_llm::BackendKind::Cloud(aios_llm::CloudProvider::OpenRouter);
                    }
                    "google" => {
                        self.ai_config.backend =
                            aios_llm::BackendKind::Cloud(aios_llm::CloudProvider::GoogleAiStudio);
                    }
                    "micro" => self.ai_config.backend = aios_llm::BackendKind::MicroLocal,
                    "full" => self.ai_config.backend = aios_llm::BackendKind::FullLocal,
                    _ => {
                        self.ai_output
                            .push("  backend: groq | openrouter | google | micro | full".into());
                        return;
                    }
                }
                if let aios_llm::BackendKind::Cloud(ref p) = self.ai_config.backend {
                    self.ai_config.model = p.default_model().to_string();
                }
                self.ai_output.push(format!("  backend set to '{arg}'"));
            }
            "key" => {
                if arg.is_empty() {
                    self.ai_config.api_key = None;
                    self.ai_output.push("  api key cleared".into());
                } else {
                    self.ai_config.api_key = Some(arg.to_string());
                    self.ai_output.push("  api key set".into());
                }
            }
            "temp" => match arg.parse::<f32>() {
                Ok(t) if (0.0..=2.0).contains(&t) => {
                    self.ai_config.temperature = t;
                    self.ai_output.push(format!("  temperature set to {t}"));
                }
                _ => self.ai_output.push("  temp: usage /temp <0.0-2.0>".into()),
            },
            "tokens" => match arg.parse::<u32>() {
                Ok(n) if (1..=8192).contains(&n) => {
                    self.ai_config.max_tokens = n;
                    self.ai_output.push(format!("  max tokens set to {n}"));
                }
                _ => self
                    .ai_output
                    .push("  tokens: usage /tokens <1-8192>".into()),
            },
            _ => {
                self.ai_output
                    .push(format!("  unknown command '/{name}' — type /help"));
            }
        }
    }

    /// Writes the chat log as JSON Lines (same schema as the TUI AI Console).
    pub fn ai_save_chat(&mut self) {
        let path = chat_path();
        let Some(parent) = path.parent() else {
            return;
        };
        if std::fs::create_dir_all(parent).is_err() {
            return;
        }
        let mut buf = String::new();
        for msg in &self.ai_log {
            if let Ok(line) = serde_json::to_string(msg) {
                buf.push_str(&line);
                buf.push('\n');
            }
        }
        let _ = std::fs::write(path, buf);
    }

    /// Writes the prompt templates as a JSON object.
    pub fn ai_save_presets(&mut self) {
        let path = presets_path();
        let Some(parent) = path.parent() else {
            return;
        };
        if std::fs::create_dir_all(parent).is_err() {
            return;
        }
        if let Ok(json) = serde_json::to_string_pretty(&self.ai_presets) {
            let _ = std::fs::write(path, json);
        }
    }

    /// Restores a previously saved chat from disk, replacing the transcript.
    pub fn ai_restore_chat(&mut self) {
        let Ok(content) = std::fs::read_to_string(chat_path()) else {
            return;
        };
        let mut messages: Vec<AiMessage> = Vec::new();
        for line in content.lines() {
            if let Ok(msg) = serde_json::from_str::<AiMessage>(line) {
                messages.push(msg);
            }
        }
        if messages.is_empty() {
            return;
        }
        self.ai_log = messages;
        self.ai_output.clear();
        for msg in &self.ai_log {
            if msg.role == "user" {
                self.ai_output.push(format!("> {}", msg.text));
            } else {
                self.ai_output.push(msg.text.clone());
            }
        }
        self.ai_status = "chat restored from disk".into();
    }

    /// Overlays persisted presets over the built-in seeds at boot.
    pub fn ai_load_presets(&mut self) {
        let Ok(content) = std::fs::read_to_string(presets_path()) else {
            return;
        };
        let Ok(saved) = serde_json::from_str::<BTreeMap<String, String>>(&content) else {
            return;
        };
        for (name, text) in saved {
            if !name.trim().is_empty() && !text.trim().is_empty() {
                self.ai_presets.insert(name, text);
            }
        }
    }

    /// Loads persisted chat + presets (called once at startup).
    pub fn ai_load_persisted(&mut self) {
        self.ai_load_presets();
        self.ai_restore_chat();
    }

    /// Persist the network configuration to `AIOS_DATA_DIR/network.json`.
    ///
    /// The GUI writes the same file the kernel-side `net_settings` block uses,
    /// so a configuration saved here is picked up by the next kernel boot.
    pub fn net_save(&mut self) {
        let store = NetworkConfigStore::default_path();
        let result = NetworkConfigStore::new(store).save(&self.net_config);
        match result {
            Ok(()) => {
                self.net_status = Some(format!("Saved: {}", self.net_config.to_json()));
                self.add_log("Network config saved".into());
            }
            Err(e) => {
                self.net_status = Some(format!("Save failed: {e}"));
                self.add_log(format!("Network config save failed: {e}"));
            }
        }
    }

    /// Reset the network configuration to defaults and persist the result.
    pub fn net_reset(&mut self) {
        self.net_config = NetworkConfig::default();
        self.net_save();
        self.net_status = Some("Reset to defaults".into());
        self.add_log("Network config reset".into());
    }

    /// Load the persisted network configuration (called once at startup).
    pub fn net_load_persisted(&mut self) {
        let store = NetworkConfigStore::default_path();
        match NetworkConfigStore::new(store).load_or(NetworkConfig::default()) {
            Ok(cfg) => self.net_config = cfg,
            Err(e) => self.add_log(format!("Network config load failed: {e}")),
        }
    }

    fn move_selection_up(&mut self) {
        match self.desktop.focused_app() {
            Some(DesktopApp::Blocks) if self.selected_block_idx.is_some_and(|i| i > 0) => {
                self.selected_block_idx = self.selected_block_idx.map(|i| i - 1);
            }
            Some(DesktopApp::Store) if self.selected_marketplace_idx.is_some_and(|i| i > 0) => {
                self.selected_marketplace_idx = self.selected_marketplace_idx.map(|i| i - 1);
            }
            _ => {}
        }
    }

    fn move_selection_down(&mut self) {
        match self.desktop.focused_app() {
            Some(DesktopApp::Blocks) => {
                let max = self.blocks.len();
                if max > 0 && self.selected_block_idx.is_none_or(|i| i < max - 1) {
                    self.selected_block_idx = Some(self.selected_block_idx.map_or(0, |i| i + 1));
                }
            }
            Some(DesktopApp::Store) => {
                let max = self.marketplace_entries.len();
                if max > 0 && self.selected_marketplace_idx.is_none_or(|i| i < max - 1) {
                    self.selected_marketplace_idx =
                        Some(self.selected_marketplace_idx.map_or(0, |i| i + 1));
                }
            }
            _ => {}
        }
    }

    /// Open a built-in function as a desktop window, or focus it if already open.
    pub fn open_app(&mut self, app: DesktopApp) {
        if !DesktopApp::all().contains(&app) {
            self.add_log(format!("{} is unavailable in this build", app.title()));
            return;
        }
        self.desktop.open(app);
        self.add_log(format!("Opened {}", app.title()));
    }

    /// Execute a Start-menu action.
    pub fn activate_start_action(&mut self, action: StartAction) {
        match action {
            StartAction::Open(app) => self.open_app(app),
            StartAction::RunProgram(title) => {
                if title == "Настройки" {
                    self.open_app(DesktopApp::Settings);
                    return;
                }
                let result = voice::run_program(title);
                self.voice.last_command = result.description.clone();
                self.voice.last_response = result.response.clone();
                self.add_log(result.description);
                self.add_log(result.response);
            }
            StartAction::RefreshAll => self.refresh_all(),
            StartAction::SuspendAll => self.suspend_all(),
        }
    }

    /// Re-read every live data source exposed by the desktop windows.
    pub fn refresh_all(&mut self) {
        self.sys_poll();
        self.refresh_processes();
        self.refresh_blocks();
        self.hw_refresh();
        self.net_load_persisted();
        self.add_log("All system data refreshed".into());
    }

    /// Suspend every process currently tracked by the scheduler.
    pub fn suspend_all(&mut self) {
        let pids: Vec<u64> = self.processes.iter().map(|p| p.pid).collect();
        for pid in pids {
            self.suspend_process(pid);
        }
        self.add_log("All processes suspended".into());
    }
}

impl Drop for AiosApp {
    fn drop(&mut self) {
        if !self.ai_log.is_empty() {
            self.ai_save_chat();
        }
        if self.settings_dirty && desktop_settings::save(&self.desktop_settings).is_err() {
            log::warn!("desktop settings autosave failed");
        }
        self.desktop_save_session();
    }
}

impl eframe::App for AiosApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.zoom_pending {
            ctx.set_zoom_factor(self.desktop_settings.ui_scale);
            self.zoom_pending = false;
        }
        self.theme.apply(ctx);
        let theme = self.theme.clone();

        let background = ctx.screen_rect();
        ctx.layer_painter(egui::LayerId::background())
            .add(egui::Shape::mesh(desktop_settings::gradient_mesh(
                background,
                self.desktop_settings.wallpaper,
            )));

        #[cfg(feature = "webview")]
        self.poll_browser_open();
        self.poll_ai();
        self.poll_fm_acks();
        self.hw_poll_hotplug();
        self.sys_poll();

        if self.desktop.focused_app() == Some(DesktopApp::Hardware) {
            self.hw_refresh();
        }

        if self.ai_busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if let Some(fm) = self.fm.as_ref() {
            if fm
                .snapshot()
                .jobs
                .iter()
                .any(|j| j.status == aios_fm::engine::JobStatus::Running)
            {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        }

        self.uptime_secs = self.started_at.elapsed().as_secs();
        self.poll_runtime();
        ctx.request_repaint_after(std::time::Duration::from_millis(250));

        let screen_width = ctx.screen_rect().width();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(egui::Color32::TRANSPARENT)
                    .inner_margin(egui::Margin {
                        left: 0,
                        right: 0,
                        top: 0,
                        bottom: 48,
                    }),
            )
            .show(ctx, |ui| {
                if self.desktop_settings.show_desktop_hints {
                    ui.centered_and_justified(|ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(48.0);
                            ui.label(
                                egui::RichText::new("AIOS Desktop")
                                    .color(theme.accent)
                                    .size(28.0)
                                    .strong(),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new("Рабочий стол AIOS")
                                    .color(theme.text)
                                    .size(15.0),
                            );
                            ui.add_space(10.0);
                            ui.label(
                                egui::RichText::new(
                                    "Нажмите «Пуск» слева внизу, чтобы открыть функцию или программу",
                                )
                                .color(theme.text_dim)
                                .size(12.0),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(
                                    "F1-F11 быстро открывают соответствующие окна",
                                )
                                .color(theme.muted)
                                .size(11.0),
                            );
                        });
                    });
                }
            });

        if self.desktop_settings.show_desktop_icons {
            let scale = self.desktop_settings.icon_scale;
            let cell = egui::vec2(108.0 * scale, 78.0 * scale);
            let mut to_open = None;
            egui::Area::new(egui::Id::new("aios_desktop_icons"))
                .anchor(egui::Align2::LEFT_TOP, egui::vec2(14.0, 14.0))
                .order(egui::Order::Middle)
                .show(ctx, |ui| {
                    ui.set_max_width(cell.x * 2.0 + 18.0);
                    egui::Frame::new()
                        .fill(egui::Color32::from_black_alpha(70))
                        .corner_radius(10.0)
                        .inner_margin(egui::Margin::symmetric(8, 8))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                for app in DesktopApp::all() {
                                    let (rect, response) =
                                        ui.allocate_exact_size(cell, egui::Sense::click());
                                    if response.hovered() {
                                        ui.painter().rect_filled(
                                            rect.shrink(3.0),
                                            8.0,
                                            egui::Color32::from_black_alpha(80),
                                        );
                                    }
                                    ui.painter().text(
                                        egui::pos2(rect.center().x, rect.top() + 6.0 * scale),
                                        egui::Align2::CENTER_TOP,
                                        app.icon(),
                                        egui::FontId::proportional(26.0 * scale),
                                        theme.text,
                                    );
                                    ui.painter().text(
                                        egui::pos2(rect.center().x, rect.bottom() - 7.0 * scale),
                                        egui::Align2::CENTER_BOTTOM,
                                        app.short_label(),
                                        egui::FontId::proportional(10.5 * scale),
                                        theme.text_dim,
                                    );
                                    let clicked = response.clicked();
                                    response.on_hover_text(app.title());
                                    if clicked {
                                        to_open = Some(app);
                                    }
                                }
                            });
                        });
                });
            if let Some(app) = to_open {
                self.open_app(app);
            }
        }

        let windows: Vec<(u64, DesktopApp, bool)> = self
            .desktop
            .windows
            .iter()
            .map(|w| (w.id, w.app, w.minimized))
            .collect();

        for (id, app, minimized) in windows {
            if minimized {
                continue;
            }
            let mut open = true;
            let title = format!("{}  ·  {}", app.title(), app.shortcut());
            let response = egui::Window::new(title)
                .id(egui::Id::new(("aios_desktop_window", id)))
                .open(&mut open)
                .default_pos(window_pos(id, self.desktop_settings.stagger_windows))
                .default_size(window_size(app))
                .min_size(egui::vec2(360.0, 260.0))
                .resizable(true)
                .collapsible(false)
                .show(ctx, |ui| match app {
                    DesktopApp::Dashboard => tabs::overview::show(ui, self, &theme),
                    DesktopApp::Blocks => tabs::blocks::show(ui, self, &theme),
                    DesktopApp::AiStudio => tabs::ai_studio::show(ui, self, &theme),
                    DesktopApp::Store => tabs::marketplace::show(ui, self, &theme),
                    DesktopApp::Network => tabs::network::show(ui, self, &theme),
                    DesktopApp::Deps => tabs::deps::show(ui, self, &theme),
                    #[cfg(feature = "webview")]
                    DesktopApp::Browser => tabs::web::show(ui, self, &theme),
                    #[cfg(not(feature = "webview"))]
                    DesktopApp::Browser => tabs::overview::show(ui, self, &theme),
                    DesktopApp::Wallet => tabs::wallet::show(ui, self, &theme),
                    DesktopApp::Files => tabs::files::show(ui, self, &theme),
                    DesktopApp::Hardware => tabs::hardware::show(ui, self, &theme),
                    DesktopApp::Settings => tabs::settings::show(ui, self, &theme),
                });

            if let Some(response) = response {
                if response.response.clicked() {
                    self.desktop.focus(id);
                }
            }
            if !open {
                self.desktop.close(id);
            }
        }

        let entries = desktop::start_entries();
        let query = self.desktop.start_query.to_lowercase();
        let mut start_open = self.desktop.start_open;
        let mut selected_actions = Vec::new();

        egui::Window::new("Пуск")
            .id(egui::Id::new("aios_start_menu"))
            .open(&mut start_open)
            .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(8.0, -54.0))
            .default_size(egui::vec2(360.0, 460.0))
            .min_size(egui::vec2(300.0, 320.0))
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("\u{1f5a5} AIOS")
                            .color(theme.accent)
                            .size(16.0)
                            .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new("Пуск").color(theme.text_dim).size(11.0));
                    });
                });
                ui.separator();
                ui.add(
                    egui::TextEdit::singleline(&mut self.desktop.start_query)
                        .hint_text("Поиск программ...")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(4.0);
                ui.separator();

                let mut visible = 0;
                egui::ScrollArea::vertical()
                    .max_height(360.0)
                    .show(ui, |ui| {
                        for entry in entries.iter().filter(|entry| {
                            query.is_empty()
                                || entry.title.to_lowercase().contains(&query)
                                || entry.subtitle.to_lowercase().contains(&query)
                        }) {
                            visible += 1;
                            ui.vertical(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(&entry.title).size(13.0),
                                        )
                                        .fill(egui::Color32::TRANSPARENT)
                                        .stroke(egui::Stroke::NONE)
                                        .min_size(egui::vec2(320.0, 22.0)),
                                    )
                                    .clicked()
                                {
                                    selected_actions.push(entry.action);
                                }
                                ui.label(
                                    egui::RichText::new(&entry.subtitle)
                                        .color(theme.text_dim)
                                        .size(10.0),
                                );
                            });
                        }
                    });
                if visible == 0 {
                    ui.label(
                        egui::RichText::new("Ничего не найдено")
                            .color(theme.text_dim)
                            .size(11.0),
                    );
                }
            });

        self.desktop.start_open = start_open;
        if !selected_actions.is_empty() {
            self.desktop.start_open = false;
            for action in selected_actions {
                self.activate_start_action(action);
            }
        }

        self.crash.show(ctx);
        self.apply_crash_outcome();

        let taskbar_windows: Vec<(u64, DesktopApp, bool)> = self
            .desktop
            .windows
            .iter()
            .map(|w| (w.id, w.app, w.minimized))
            .collect();
        let focused = self.desktop.focused;

        egui::Area::new(egui::Id::new("aios_taskbar"))
            .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(0.0, 0.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_width(screen_width);
                ui.set_min_width(screen_width);
                egui::Frame::new()
                    .fill(theme.surface)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .stroke(egui::Stroke::new(1.0_f32, theme.border))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let start_label = if self.desktop.start_open {
                                "\u{2630} Пуск ▾"
                            } else {
                                "\u{2630} Пуск"
                            };
                            if ui
                                .button(
                                    egui::RichText::new(start_label)
                                        .color(theme.accent)
                                        .size(13.0)
                                        .strong(),
                                )
                                .clicked()
                            {
                                self.desktop.toggle_start();
                            }
                            if ui
                                .button(
                                    egui::RichText::new("\u{2699}")
                                        .color(theme.accent)
                                        .size(14.0),
                                )
                                .on_hover_text("Настройки рабочего стола (F11)")
                                .clicked()
                            {
                                self.open_app(DesktopApp::Settings);
                            }
                            ui.separator();

                            for (id, app, minimized) in &taskbar_windows {
                                let active = focused == Some(*id) && !minimized;
                                let icon = if *minimized { "\u{25a1}" } else { "\u{25a0}" };
                                let label = format!("{icon} {}", app.title());
                                let color = if active { theme.accent } else { theme.text };
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(label).color(color).size(12.0),
                                        )
                                        .fill(if active {
                                            theme.accent.linear_multiply(0.12)
                                        } else {
                                            egui::Color32::TRANSPARENT
                                        })
                                        .stroke(egui::Stroke::NONE)
                                        .corner_radius(5.0)
                                        .min_size(egui::vec2(120.0, 28.0)),
                                    )
                                    .clicked()
                                {
                                    self.desktop.toggle_minimize(*id);
                                }
                            }

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if self.desktop_settings.show_clock {
                                        let now = chrono::Local::now();
                                        ui.label(
                                            egui::RichText::new(now.format("%H:%M").to_string())
                                                .color(theme.text)
                                                .size(12.0)
                                                .monospace(),
                                        )
                                        .on_hover_text(
                                            now.format("%d.%m.%Y %H:%M:%S").to_string(),
                                        );
                                        ui.separator();
                                    }
                                    if self.desktop_settings.show_taskbar_sys {
                                        ui.label(
                                            egui::RichText::new(self.sys_snap.status_line())
                                                .color(if self.sys_snap.throttled {
                                                    theme.danger
                                                } else {
                                                    theme.text_dim
                                                })
                                                .size(10.0),
                                        );
                                    }
                                    if self.desktop_settings.show_taskbar_metrics {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "AI {} · RAM {}/{} MB · IPC {}",
                                                self.ai_tier,
                                                self.ram_used,
                                                self.ram_total,
                                                self.ipc_traffic
                                            ))
                                            .color(theme.text_dim)
                                            .size(10.0),
                                        );
                                    }
                                    if self.desktop_settings.show_voice_control {
                                        ui.separator();
                                        let hint = if self.voice.stt.is_some() {
                                            "Команда..."
                                        } else {
                                            "STT нет — введите команду"
                                        };
                                        let resp = ui.add(
                                            egui::TextEdit::singleline(
                                                &mut self.voice.manual_input,
                                            )
                                            .hint_text(hint)
                                            .desired_width(150.0),
                                        );
                                        if resp.lost_focus()
                                            && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                        {
                                            self.voice.submit_manual();
                                        }
                                        let voice_label = if self.voice.listening {
                                            "\u{1f399} Слушаю..."
                                        } else {
                                            "\u{1f3a4} Голос"
                                        };
                                        if ui
                                            .button(egui::RichText::new(voice_label).size(11.0))
                                            .on_hover_text(
                                                "«открой калькулятор», «запусти браузер», «смени обои»",
                                            )
                                            .clicked()
                                        {
                                            self.voice.toggle_listen();
                                        }
                                        if !self.voice.last_response.is_empty() {
                                            ui.label(
                                                egui::RichText::new(&self.voice.last_response)
                                                    .color(theme.accent)
                                                    .size(10.0),
                                            );
                                        }
                                    }
                                },
                            );
                        });
                    });
            });

        let fm_active =
            self.desktop.focused_app() == Some(DesktopApp::Files) && self.fm_input.is_none();
        let fm_side = self.fm.as_ref().map(|fm| fm.active_side());
        ctx.input(|i| {
            for event in &i.events {
                if let egui::Event::Key {
                    key: k,
                    pressed: true,
                    ..
                } = event
                {
                    if fm_active {
                        if let Some(side) = fm_side {
                            if let Some(action) = Self::fm_key_action(*k, side) {
                                self.fm_act(action);
                                continue;
                            }
                        }
                    }
                    match k {
                        egui::Key::Escape => self.desktop.start_open = false,
                        _ => {
                            if let Some(app) = DesktopApp::from_key(*k) {
                                self.open_app(app);
                            } else {
                                match k {
                                    egui::Key::J => self.move_selection_down(),
                                    egui::Key::K => self.move_selection_up(),
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_creation() {
        let app = AiosApp::new(
            AiTier::Tier1,
            HardwareProfile::mock_modern(),
            vec!["a".into(), "b".into()],
            vec!["a".into(), "b".into()],
            vec![("a".into(), "b".into())],
            2,
            65536,
        );
        assert_eq!(app.dep_blocks.len(), 2);
        assert_eq!(app.ram_total, 65536);
        assert!(app.desktop.windows.is_empty());
        assert!(!app.desktop.start_open);
    }

    #[test]
    fn test_add_log() {
        let mut app = AiosApp::new(
            AiTier::Tier1,
            HardwareProfile::mock_modern(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            0,
            4096,
        );
        app.add_log("test".into());
        assert_eq!(app.log_messages.len(), 5);
    }

    #[test]
    fn test_log_limit() {
        let mut app = AiosApp::new(
            AiTier::Tier1,
            HardwareProfile::mock_modern(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            0,
            4096,
        );
        for i in 0..250 {
            app.add_log(format!("msg {i}"));
        }
        assert_eq!(app.log_messages.len(), 200);
    }

    #[test]
    fn test_desktop_window_navigation() {
        let mut app = AiosApp::new(
            AiTier::Tier1,
            HardwareProfile::mock_modern(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            0,
            4096,
        );
        app.activate_start_action(StartAction::Open(DesktopApp::Blocks));
        assert_eq!(app.desktop.focused_app(), Some(DesktopApp::Blocks));
        assert_eq!(app.desktop.windows.len(), 1);

        app.activate_start_action(StartAction::Open(DesktopApp::Files));
        assert_eq!(app.desktop.focused_app(), Some(DesktopApp::Files));
        assert_eq!(app.desktop.windows.len(), 2);

        let files_id = app.desktop.windows[1].id;
        app.desktop.toggle_minimize(files_id);
        assert_eq!(app.desktop.focused_app(), None);
        app.desktop.toggle_minimize(files_id);
        assert_eq!(app.desktop.focused_app(), Some(DesktopApp::Files));
    }

    #[test]
    fn test_block_operations() {
        let mut app = AiosApp::new(
            AiTier::Tier1,
            HardwareProfile::mock_modern(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            0,
            4096,
        );
        app.install_block("scheduler".into());
        app.load_block("scheduler".into(), "1.0.0".into());
        assert!(app
            .log_messages
            .last()
            .unwrap()
            .contains("Loaded scheduler"));
        let id = app
            .blocks
            .iter()
            .find(|b| b.name == "scheduler")
            .map(|b| b.id)
            .expect("scheduler must be registered");
        app.unload_block(id);
        assert!(app
            .log_messages
            .last()
            .unwrap()
            .contains(&format!("Unloaded scheduler (ID {id})")));
    }

    #[test]
    fn test_block_load_failure_reported() {
        let mut app = AiosApp::new(
            AiTier::Tier1,
            HardwareProfile::mock_modern(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            0,
            4096,
        );
        app.load_block("missing".into(), "9.9.9".into());
        assert!(app
            .log_messages
            .last()
            .unwrap()
            .contains("Load missing v9.9.9 failed"));
        app.unload_block(9999);
        assert!(app.log_messages.last().unwrap().contains("Unload failed"));
    }

    #[test]
    fn test_block_load_summary_reflects_resident_blocks() {
        let mut app = AiosApp::new(
            AiTier::Tier1,
            HardwareProfile::mock_modern(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            0,
            4096,
        );
        app.refresh_blocks();
        let summary = app.block_load_summary();
        assert!(
            summary.starts_with("base ["),
            "summary must mirror the TUI shape: {summary}"
        );
        assert!(summary.contains(" | disk ["), "summary: {summary}");
        assert!(summary.contains(" | failed "), "summary: {summary}");
        assert!(summary.contains(" | live "), "summary: {summary}");
        assert!(
            summary.contains(&format!("| live {}", app.blocks.len())),
            "live count must match resident blocks: {summary}"
        );
    }

    #[test]
    fn test_marketplace_search() {
        let mut app = AiosApp::new(
            AiTier::Tier1,
            HardwareProfile::mock_modern(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            0,
            4096,
        );
        app.marketplace_search = "sched".into();
        app.search_marketplace();
        assert!(app.marketplace_status.as_deref().unwrap().contains("1"));
    }

    #[test]
    fn test_marketplace_install() {
        let mut app = AiosApp::new(
            AiTier::Tier1,
            HardwareProfile::mock_modern(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            0,
            4096,
        );
        app.install_block("scheduler".into());
        let log = app.log_messages.last().unwrap().clone();
        assert!(log.contains("Installed scheduler v1.0.0"), "got: {log}");
        assert!(app
            .marketplace_entries
            .iter()
            .any(|e| e.name == "scheduler" && e.status == "Installed"));
    }

    #[test]
    fn test_marketplace_install_and_uninstall() {
        let mut app = AiosApp::new(
            AiTier::Tier1,
            HardwareProfile::mock_modern(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            0,
            4096,
        );
        app.install_block("hal".into());
        assert!(app
            .marketplace_entries
            .iter()
            .any(|e| e.name == "hal" && e.status == "Installed"));
        app.uninstall_block("hal".into());
        assert!(app.log_messages.last().unwrap().contains("Uninstalled hal"));
        assert!(app
            .marketplace_entries
            .iter()
            .any(|e| e.name == "hal" && e.status == "Available"));
    }

    #[test]
    fn test_hot_swap_requires_store_copy() {
        let mut app = AiosApp::new(
            AiTier::Tier1,
            HardwareProfile::mock_modern(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            0,
            4096,
        );
        app.hot_swap_block("scheduler".into());
        assert!(app
            .log_messages
            .last()
            .unwrap()
            .contains("no installed store copy"));
    }

    #[cfg(feature = "webview")]
    #[test]
    fn test_browser_closed_actions_error() {
        let mut app = AiosApp::new(
            AiTier::Tier1,
            HardwareProfile::mock_modern(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            0,
            4096,
        );
        assert!(!app.browser_active());
        assert!(app.browser_back().is_err());
        assert!(app.browser_forward().is_err());
        app.browser_status = None;
        app.close_browser();
        assert!(app.browser_status.is_none());
        assert!(!app.browser_active());
    }

    #[test]
    fn test_fm_key_action_mapping() {
        use aios_fm::ui_tui::TuiAction;
        assert!(matches!(
            AiosApp::fm_key_action(egui::Key::F5, PanelSide::Left),
            Some(TuiAction::CopySelected)
        ));
        assert!(matches!(
            AiosApp::fm_key_action(egui::Key::F7, PanelSide::Right),
            Some(TuiAction::Mkdir {
                side: PanelSide::Right
            })
        ));
        assert!(matches!(
            AiosApp::fm_key_action(egui::Key::Tab, PanelSide::Left),
            Some(TuiAction::SwitchPanel)
        ));
        assert!(AiosApp::fm_key_action(egui::Key::F1, PanelSide::Left).is_none());
    }

    #[test]
    fn test_fm_init_and_mkdir() {
        let mut app = AiosApp::new(
            AiTier::Tier1,
            HardwareProfile::mock_modern(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            0,
            4096,
        );
        app.fm_init();
        assert!(app.fm.is_some());
        assert!(app.fm_rt.is_some());

        app.fm_act(aios_fm::ui_tui::TuiAction::Mkdir {
            side: PanelSide::Left,
        });
        app.fm_input_buf = "gui_test_dir".into();
        app.fm_confirm_input();

        let mut seen_created = false;
        for _ in 0..200 {
            app.poll_fm_acks();
            if app
                .log_messages
                .iter()
                .any(|l| l.contains("created") && l.contains("gui_test_dir"))
            {
                seen_created = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(
            seen_created,
            "expected mkdir ack in log: {:?}",
            app.log_messages
        );
    }
}
