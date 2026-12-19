//! Brasa's automatic and manual updates on Windows.
//!
//! A few seconds after GUI startup and then every [`CHECK_EVERY`], [`BrasaUpdateModel`] reads
//! [`MANIFEST_URL`]; when it names a newer version than this build it downloads that
//! architecture's installer in the background, verifies its SHA-256 and only then surfaces a
//! single in-app prompt. Users can also trigger a manual check and install at any time from
//! Settings → About, the Brasa menu, or the Command Palette.
//!
//! The manifest, attached to every GitHub release next to its installers by the release workflow:
//!
//! ```json
//! {"version": "0.6.3", "notes": "…",
//!  "x64": {"url": "https://…/Brasa-Setup-0.6.3-x64.exe", "sha256": "…"},
//!  "arm64": {"url": "https://…/Brasa-Setup-0.6.3-arm64.exe", "sha256": "…"}}
//! ```
//!
//! Downloading and hashing use Windows' own `curl.exe` and `certutil.exe` (by full path, started
//! without a console window), so no extra network client is involved. Automatic checks only run
//! inside the GUI app (`LaunchMode::App`) and guard against concurrent processes with a named
//! mutex, so only one update prompt can ever appear. `BRASA_NO_UPDATE=1` disables automatic
//! checks.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use brasaui::r#async::Timer;
use brasaui::{Entity, ModelContext, SingletonEntity, WindowId};
use command::blocking::Command;
use futures::stream::AbortHandle;
use serde_json::Value;

/// Where the latest version is announced: GitHub serves `releases/latest/download/<file>` from the
/// newest release.
const MANIFEST_URL: &str =
    "https://github.com/SifG22-Team/brasa/releases/latest/download/latest.json";

const CHECK_EVERY: Duration = Duration::from_secs(60 * 60);

const ASK_AGAIN_AFTER: Duration = Duration::from_secs(24 * 60 * 60);

/// Wait after start, so the prompt never interrupts the window opening.
const START_DELAY: Duration = Duration::from_secs(10);

const INSTALLER_PREFIX: &str = "Brasa-Setup-";

const MAX_NOTES_CHARS: usize = 4000;

/// Metadata for an update whose installer has been downloaded and SHA-256 verified.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadyUpdate {
    pub current_version: String,
    pub version: String,
    pub notes: String,
    pub installer_path: PathBuf,
}

/// One bullet point parsed from the release notes for structured display.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseNoteItem {
    pub heading: Option<String>,
    pub body: String,
}

/// Current state of Brasa's updater shown in Settings → About, menus, and the update modal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum BrasaUpdateStatus {
    #[default]
    Idle,
    Checking,
    Downloading {
        version: String,
    },
    Ready(ReadyUpdate),
    UpToDate {
        version: String,
    },
    Installing {
        version: String,
    },
    Error(String),
}

/// Toast-level feedback emitted for manual update checks initiated outside Settings → About.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManualCheckOutcome {
    Downloading { version: String },
    UpToDate { version: String },
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BrasaUpdateEvent {
    Updated,
    ManualFeedback {
        window_id: WindowId,
        outcome: ManualCheckOutcome,
    },
}

#[derive(Clone, Debug)]
struct ManifestAsset {
    version: String,
    notes: String,
    url: String,
    sha256: String,
    arch: &'static str,
}

enum AutoCheckResult {
    NothingToDo,
    Ready(ReadyUpdate),
}

enum ManifestFetchResult {
    UpToDate,
    Available(ManifestAsset),
}

/// Singleton model coordinating automatic and manual Brasa updates inside the GUI app.
pub struct BrasaUpdateModel {
    state_dir: PathBuf,
    status: BrasaUpdateStatus,
    modal_open: bool,
    target_window_id: Option<WindowId>,
    auto_check_enabled: bool,
    check_in_flight: bool,
    next_check: Option<AbortHandle>,
}

impl BrasaUpdateModel {
    pub fn new(state_dir: PathBuf, enable_auto_check: bool, ctx: &mut ModelContext<Self>) -> Self {
        let auto_check_enabled = enable_auto_check
            && cfg!(windows)
            && !cfg!(debug_assertions)
            && release_version().is_some()
            && std::env::var_os("BRASA_NO_UPDATE").is_none();

        let mut model = Self {
            state_dir,
            status: BrasaUpdateStatus::Idle,
            modal_open: false,
            target_window_id: None,
            auto_check_enabled,
            check_in_flight: false,
            next_check: None,
        };

        if model.auto_check_enabled {
            model.schedule_auto_check(START_DELAY, true, ctx);
        }

        model
    }

    /// Version string displayed to the user (without leading `v`).
    pub fn current_version() -> &'static str {
        release_version().unwrap_or(env!("CARGO_PKG_VERSION"))
    }

    pub fn status(&self) -> &BrasaUpdateStatus {
        &self.status
    }

    pub fn ready_update(&self) -> Option<&ReadyUpdate> {
        match &self.status {
            BrasaUpdateStatus::Ready(update) => Some(update),
            BrasaUpdateStatus::Idle
            | BrasaUpdateStatus::Checking
            | BrasaUpdateStatus::Downloading { .. }
            | BrasaUpdateStatus::UpToDate { .. }
            | BrasaUpdateStatus::Installing { .. }
            | BrasaUpdateStatus::Error(_) => None,
        }
    }

    pub fn is_busy(&self) -> bool {
        matches!(
            self.status,
            BrasaUpdateStatus::Checking
                | BrasaUpdateStatus::Downloading { .. }
                | BrasaUpdateStatus::Installing { .. }
        )
    }

    /// Whether `window_id` should currently render the in-app update modal.
    pub fn should_show_modal_for_window(&self, window_id: WindowId) -> bool {
        self.modal_open && self.ready_update().is_some() && self.target_window_id == Some(window_id)
    }

    /// Binds an unbound open modal (e.g. opened while no window was focused) to `window_id` so
    /// exactly one window renders it.
    pub fn claim_modal_window(&mut self, window_id: WindowId, ctx: &mut ModelContext<Self>) {
        if self.modal_open && self.target_window_id.is_none() {
            self.target_window_id = Some(window_id);
            ctx.emit(BrasaUpdateEvent::Updated);
        }
    }

    pub fn open_modal(&mut self, window_id: WindowId, ctx: &mut ModelContext<Self>) {
        if self.ready_update().is_some() {
            self.modal_open = true;
            self.target_window_id = Some(window_id);
            ctx.emit(BrasaUpdateEvent::Updated);
        }
    }

    pub fn dismiss_modal(&mut self, postpone: bool, ctx: &mut ModelContext<Self>) {
        if !self.modal_open {
            return;
        }
        self.modal_open = false;
        self.target_window_id = None;
        if postpone && let Some(update) = self.ready_update() {
            let state_dir = self.state_dir.clone();
            let version = update.version.clone();
            record_postponed(&state_dir, &version);
        }
        ctx.emit(BrasaUpdateEvent::Updated);
    }

    /// Starts a user-initiated check for updates, bypassing the background throttle and snooze.
    ///
    /// When `toast_window` is `Some(window_id)`, emits toast feedback for that window and opens
    /// the update modal as soon as a newer installer is ready. When `None` (e.g. triggered from
    /// Settings → About), status updates render inline without an extra popup.
    pub fn check_manually(&mut self, toast_window: Option<WindowId>, ctx: &mut ModelContext<Self>) {
        if self.ready_update().is_some() {
            if let Some(window_id) = toast_window {
                self.open_modal(window_id, ctx);
            }
            return;
        }
        if self.check_in_flight || self.is_busy() {
            return;
        }

        if !cfg!(windows) {
            let message = "Automatic updates are only available on Windows.".to_owned();
            self.status = BrasaUpdateStatus::Error(message.clone());
            ctx.emit(BrasaUpdateEvent::Updated);
            if let Some(window_id) = toast_window {
                ctx.emit(BrasaUpdateEvent::ManualFeedback {
                    window_id,
                    outcome: ManualCheckOutcome::Failed(message),
                });
            }
            return;
        }

        self.check_in_flight = true;
        self.status = BrasaUpdateStatus::Checking;
        ctx.emit(BrasaUpdateEvent::Updated);

        let current = Self::current_version().to_owned();
        let state_dir = self.state_dir.clone();
        ctx.spawn(
            async move {
                tokio::task::spawn_blocking(move || fetch_manifest_for_manual(&state_dir, &current))
                    .await
                    .unwrap_or_else(|err| Err(format!("Update check failed: {err}")))
            },
            move |me, result, ctx| match result {
                Ok(ManifestFetchResult::UpToDate) => {
                    me.check_in_flight = false;
                    let version = Self::current_version().to_owned();
                    me.status = BrasaUpdateStatus::UpToDate {
                        version: version.clone(),
                    };
                    ctx.emit(BrasaUpdateEvent::Updated);
                    if let Some(window_id) = toast_window {
                        ctx.emit(BrasaUpdateEvent::ManualFeedback {
                            window_id,
                            outcome: ManualCheckOutcome::UpToDate { version },
                        });
                    }
                }
                Ok(ManifestFetchResult::Available(asset)) => {
                    let version = asset.version.clone();
                    me.status = BrasaUpdateStatus::Downloading {
                        version: version.clone(),
                    };
                    ctx.emit(BrasaUpdateEvent::Updated);
                    if let Some(window_id) = toast_window {
                        ctx.emit(BrasaUpdateEvent::ManualFeedback {
                            window_id,
                            outcome: ManualCheckOutcome::Downloading { version },
                        });
                    }
                    me.download_for_manual(asset, toast_window, ctx);
                }
                Err(err) => {
                    me.check_in_flight = false;
                    log::info!("Manual update check failed: {err}");
                    let friendly = friendly_error(&err);
                    me.status = BrasaUpdateStatus::Error(friendly.clone());
                    ctx.emit(BrasaUpdateEvent::Updated);
                    if let Some(window_id) = toast_window {
                        ctx.emit(BrasaUpdateEvent::ManualFeedback {
                            window_id,
                            outcome: ManualCheckOutcome::Failed(friendly),
                        });
                    }
                }
            },
        );
    }

    fn download_for_manual(
        &mut self,
        asset: ManifestAsset,
        toast_window: Option<WindowId>,
        ctx: &mut ModelContext<Self>,
    ) {
        let current = Self::current_version().to_owned();
        let state_dir = self.state_dir.clone();
        ctx.spawn(
            async move {
                tokio::task::spawn_blocking(move || {
                    let installer_path = download_and_verify(&current, &asset)?;
                    clear_postponed(&state_dir);
                    Ok(ReadyUpdate {
                        current_version: current,
                        version: asset.version,
                        notes: asset.notes,
                        installer_path,
                    })
                })
                .await
                .unwrap_or_else(|err| Err(format!("Download task failed: {err}")))
            },
            move |me, result, ctx| {
                me.check_in_flight = false;
                match result {
                    Ok(ready) => {
                        me.status = BrasaUpdateStatus::Ready(ready);
                        if let Some(window_id) = toast_window {
                            me.modal_open = true;
                            me.target_window_id = Some(window_id);
                        }
                        ctx.emit(BrasaUpdateEvent::Updated);
                    }
                    Err(err) => {
                        log::info!("Manual update download failed: {err}");
                        let friendly = friendly_error(&err);
                        me.status = BrasaUpdateStatus::Error(friendly.clone());
                        ctx.emit(BrasaUpdateEvent::Updated);
                        if let Some(window_id) = toast_window {
                            ctx.emit(BrasaUpdateEvent::ManualFeedback {
                                window_id,
                                outcome: ManualCheckOutcome::Failed(friendly),
                            });
                        }
                    }
                }
            },
        );
    }

    /// Launches the already-verified installer, which closes Brasa, updates it, and reopens it.
    pub fn install_update(
        &mut self,
        source_window: Option<WindowId>,
        ctx: &mut ModelContext<Self>,
    ) {
        let Some(update) = self.ready_update().cloned() else {
            return;
        };
        if let Err(err) = launch_installer(&update.installer_path) {
            log::warn!("Could not start Brasa installer: {err}");
            let friendly = friendly_error(&err);
            self.status = BrasaUpdateStatus::Error(friendly.clone());
            self.modal_open = false;
            self.target_window_id = None;
            ctx.emit(BrasaUpdateEvent::Updated);
            if let Some(window_id) = source_window {
                ctx.emit(BrasaUpdateEvent::ManualFeedback {
                    window_id,
                    outcome: ManualCheckOutcome::Failed(friendly),
                });
            }
            return;
        }
        self.status = BrasaUpdateStatus::Installing {
            version: update.version,
        };
        self.modal_open = false;
        self.target_window_id = None;
        ctx.emit(BrasaUpdateEvent::Updated);
    }

    fn schedule_auto_check(
        &mut self,
        delay: Duration,
        cleanup_old: bool,
        ctx: &mut ModelContext<Self>,
    ) {
        if let Some(handle) = self.next_check.take() {
            handle.abort();
        }
        let handle = ctx.spawn(
            async move { Timer::after(delay).await },
            move |me, _, ctx| {
                me.run_auto_check(cleanup_old, ctx);
            },
        );
        self.next_check = Some(handle.abort_handle());
    }

    fn run_auto_check(&mut self, cleanup_old: bool, ctx: &mut ModelContext<Self>) {
        if !self.auto_check_enabled {
            return;
        }
        if self.ready_update().is_some()
            || matches!(self.status, BrasaUpdateStatus::Installing { .. })
        {
            return;
        }
        if self.check_in_flight {
            self.schedule_auto_check(CHECK_EVERY, false, ctx);
            return;
        }
        let Some(current) = release_version() else {
            return;
        };

        self.check_in_flight = true;
        let state_dir = self.state_dir.clone();
        ctx.spawn(
            async move {
                tokio::task::spawn_blocking(move || {
                    if cleanup_old {
                        remove_old_installers(&std::env::temp_dir(), current);
                    }
                    check_automatically(&state_dir, current)
                })
                .await
                .unwrap_or_else(|err| Err(format!("Update check task failed: {err}")))
            },
            |me, result, ctx| {
                me.check_in_flight = false;
                match result {
                    Ok(AutoCheckResult::Ready(ready)) => {
                        me.status = BrasaUpdateStatus::Ready(ready);
                        me.modal_open = true;
                        me.target_window_id = ctx.windows().active_window();
                        ctx.emit(BrasaUpdateEvent::Updated);
                    }
                    Ok(AutoCheckResult::NothingToDo) => {
                        me.schedule_auto_check(CHECK_EVERY, false, ctx);
                    }
                    Err(err) => {
                        log::info!("Update check: {err}");
                        me.schedule_auto_check(CHECK_EVERY, false, ctx);
                    }
                }
            },
        );
    }
}

impl Entity for BrasaUpdateModel {
    type Event = BrasaUpdateEvent;
}

impl SingletonEntity for BrasaUpdateModel {}

/// This build's version (`GIT_RELEASE_TAG` without the leading `v`), or `None` for local builds.
fn release_version() -> Option<&'static str> {
    option_env!("GIT_RELEASE_TAG").map(|tag| tag.trim_start_matches('v'))
}

fn state_path(dir: &Path) -> PathBuf {
    dir.join("brasa-update.json")
}

fn read_state(dir: &Path) -> Value {
    std::fs::read_to_string(state_path(dir))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(Value::Null)
}

fn write_state(dir: &Path, state: &Value) {
    let path = state_path(dir);
    if let Err(err) =
        std::fs::create_dir_all(dir).and_then(|_| std::fs::write(&path, state.to_string()))
    {
        log::info!("Update state not saved to {}: {err}", path.display());
    }
}

fn record_postponed(state_dir: &Path, version: &str) {
    let mut state = read_state(state_dir);
    let last_check = state
        .get("lastCheck")
        .and_then(Value::as_u64)
        .unwrap_or_else(now_secs);
    state = serde_json::json!({
        "lastCheck": last_check,
        "postponed": {"version": version, "at": now_secs()},
    });
    write_state(state_dir, &state);
}

fn clear_postponed(state_dir: &Path) {
    let state = read_state(state_dir);
    let last_check = state
        .get("lastCheck")
        .and_then(Value::as_u64)
        .unwrap_or_else(now_secs);
    write_state(
        state_dir,
        &serde_json::json!({"lastCheck": last_check, "postponed": Value::Null}),
    );
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

/// Parses Markdown release notes into clean, readable items for the update UI.
pub fn parse_release_notes(notes: &str) -> Vec<ReleaseNoteItem> {
    notes
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let line = line
                .strip_prefix("- ")
                .or_else(|| line.strip_prefix("* "))
                .unwrap_or(line);
            let cleaned = plain_text(line);
            if let Some((heading, body)) = cleaned.split_once(": ")
                && !heading.is_empty()
                && !body.is_empty()
                && heading.chars().count() <= 90
            {
                ReleaseNoteItem {
                    heading: Some(heading.trim().to_owned()),
                    body: body.trim().to_owned(),
                }
            } else {
                ReleaseNoteItem {
                    heading: None,
                    body: cleaned,
                }
            }
        })
        .filter(|item| !item.body.is_empty())
        .collect()
}

/// Release notes without their Markdown emphasis.
fn plain_text(notes: &str) -> String {
    notes.replace(['*', '`'], "").trim().to_owned()
}

fn friendly_error(raw: &str) -> String {
    if raw.contains("curl failed") || raw.contains("curl:") {
        "Could not reach GitHub to check for updates. Check your internet connection.".to_owned()
    } else if raw.contains("checksum mismatch") {
        "Downloaded installer failed verification. Try again.".to_owned()
    } else if raw.contains("could not start the installer") {
        "Could not start the installer. Try downloading it from GitHub.".to_owned()
    } else {
        format!("Update error: {raw}")
    }
}

fn check_automatically(state_dir: &Path, current: &str) -> Result<AutoCheckResult, String> {
    let Some(_lock) = UpdateCheckLock::try_acquire() else {
        return Ok(AutoCheckResult::NothingToDo);
    };

    let state = read_state(state_dir);
    let last = state.get("lastCheck").and_then(Value::as_u64).unwrap_or(0);
    // Half the period, so that several Brasa processes check about once per period between them.
    if now_secs().saturating_sub(last) < CHECK_EVERY.as_secs() / 2 {
        return Ok(AutoCheckResult::NothingToDo);
    }
    let postponed = state.get("postponed").cloned().unwrap_or(Value::Null);
    let updated_state = serde_json::json!({"lastCheck": now_secs(), "postponed": postponed});
    write_state(state_dir, &updated_state);

    let asset = fetch_manifest(current)?;
    let is_postponed = postponed.get("version").and_then(Value::as_str)
        == Some(asset.version.as_str())
        && postponed
            .get("at")
            .and_then(Value::as_u64)
            .is_some_and(|at| now_secs().saturating_sub(at) < ASK_AGAIN_AFTER.as_secs());
    if !is_newer(&asset.version, current) || is_postponed {
        return Ok(AutoCheckResult::NothingToDo);
    }

    let installer_path = download_and_verify(current, &asset)?;
    Ok(AutoCheckResult::Ready(ReadyUpdate {
        current_version: current.to_owned(),
        version: asset.version,
        notes: asset.notes,
        installer_path,
    }))
}

fn fetch_manifest_for_manual(
    state_dir: &Path,
    current: &str,
) -> Result<ManifestFetchResult, String> {
    let asset = fetch_manifest(current)?;
    let postponed = read_state(state_dir)
        .get("postponed")
        .cloned()
        .unwrap_or(Value::Null);
    write_state(
        state_dir,
        &serde_json::json!({"lastCheck": now_secs(), "postponed": postponed}),
    );
    if is_newer(&asset.version, current) {
        Ok(ManifestFetchResult::Available(asset))
    } else {
        Ok(ManifestFetchResult::UpToDate)
    }
}

fn fetch_manifest(current: &str) -> Result<ManifestAsset, String> {
    let body = curl(current, &["--max-time", "20", MANIFEST_URL])?;
    parse_manifest(&body)
}

fn parse_manifest(body: &[u8]) -> Result<ManifestAsset, String> {
    let body = body
        .strip_prefix([0xEF, 0xBB, 0xBF].as_slice())
        .unwrap_or(body);
    let manifest: Value =
        serde_json::from_slice(body).map_err(|err| format!("bad manifest: {err}"))?;
    let version = manifest
        .get("version")
        .and_then(Value::as_str)
        .ok_or("manifest has no version")?
        .to_owned();
    let arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    };
    let asset = manifest
        .get(arch)
        .ok_or_else(|| format!("no {arch} installer in the manifest"))?;
    let url = asset
        .get("url")
        .and_then(Value::as_str)
        .filter(|url| url.starts_with("https://"))
        .ok_or("installer url missing or not https")?
        .to_owned();
    let sha256 = asset
        .get("sha256")
        .and_then(Value::as_str)
        .map(str::to_ascii_lowercase)
        .filter(|sha| sha.len() == 64)
        .ok_or("installer sha256 missing")?;
    let notes: String = manifest
        .get("notes")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .chars()
        .take(MAX_NOTES_CHARS)
        .collect();

    Ok(ManifestAsset {
        version,
        notes,
        url,
        sha256,
        arch,
    })
}

fn download_and_verify(current: &str, asset: &ManifestAsset) -> Result<PathBuf, String> {
    let file = std::env::temp_dir().join(installer_name(&asset.version, asset.arch));
    // A download from an earlier check that was not installed is reused.
    if sha256(&file).ok().as_deref() != Some(asset.sha256.as_str()) {
        let path = file.to_str().ok_or("temp path is not UTF-8")?;
        let downloaded = curl(current, &["--max-time", "900", "-o", path, &asset.url])
            .and_then(|_| sha256(&file))
            .and_then(|got| {
                if got == asset.sha256 {
                    Ok(())
                } else {
                    Err(format!(
                        "installer checksum mismatch: expected {}, got {got}",
                        asset.sha256
                    ))
                }
            });
        if let Err(err) = downloaded {
            let _ = std::fs::remove_file(&file);
            return Err(err);
        }
    }
    Ok(file)
}

fn launch_installer(installer_path: &Path) -> Result<(), String> {
    Command::new(installer_path)
        .args([
            "/SILENT",
            "/NORESTART",
            "/CLOSEAPPLICATIONS",
            "/RESTARTAPPLICATIONS",
        ])
        .spawn()
        .map(|_| ())
        .map_err(|err| format!("could not start the installer: {err}"))
}

fn installer_name(version: &str, arch: &str) -> String {
    format!("{INSTALLER_PREFIX}{}-{arch}.exe", sanitize(version))
}

/// Deletes installers this updater downloaded into `temp` for `current` or older versions. One
/// still running (Windows locks it) stays and goes on a later start.
fn remove_old_installers(temp: &Path, current: &str) {
    let Ok(entries) = std::fs::read_dir(temp) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(version) = name.to_str().and_then(installer_version) else {
            continue;
        };
        if !is_newer(version, current)
            && let Err(err) = std::fs::remove_file(entry.path())
        {
            log::info!(
                "Old installer {} not removed yet: {err}",
                entry.path().display()
            );
        }
    }
}

/// The version in a name made by [`installer_name`], or `None` for any other file.
fn installer_version(name: &str) -> Option<&str> {
    let rest = name.strip_prefix(INSTALLER_PREFIX)?;
    let rest = rest
        .strip_suffix("-x64.exe")
        .or_else(|| rest.strip_suffix("-arm64.exe"))?;
    (!rest.is_empty()
        && rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-'))
    .then_some(rest)
}

/// Whether `candidate` (`a.b.c`) is newer than `current`. Missing or non-numeric parts count as 0.
fn is_newer(candidate: &str, current: &str) -> bool {
    let parts = |version: &str| -> Vec<u64> {
        version
            .trim()
            .trim_start_matches('v')
            .split(['.', '-'])
            .take(3)
            .map(|part| part.parse().unwrap_or(0))
            .collect()
    };
    let (a, b) = (parts(candidate), parts(current));
    (0..3)
        .map(|i| {
            (
                a.get(i).copied().unwrap_or(0),
                b.get(i).copied().unwrap_or(0),
            )
        })
        .find(|(x, y)| x != y)
        .is_some_and(|(x, y)| x > y)
}

fn sanitize(version: &str) -> String {
    version
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
        .take(32)
        .collect()
}

/// `exe` from System32 (started without a console window, like every [`Command`]).
fn system_tool(exe: &str) -> Command {
    let root =
        std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    Command::new(root.join("System32").join(exe))
}

/// Runs Windows' curl (`-fsSL`, so HTTP errors fail) and returns what it printed.
fn curl(current: &str, args: &[&str]) -> Result<Vec<u8>, String> {
    let agent = format!("Brasa/{current}");
    let output = system_tool("curl.exe")
        .args(["-fsSL", "-A", agent.as_str()])
        .args(args)
        .output()
        .map_err(|err| format!("curl: {err}"))?;
    if !output.status.success() {
        return Err(format!(
            "curl failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(output.stdout)
}

/// SHA-256 of `file` (lower-case hex) through `certutil -hashfile`.
fn sha256(file: &Path) -> Result<String, String> {
    let output = system_tool("certutil.exe")
        .arg("-hashfile")
        .arg(file)
        .arg("SHA256")
        .output()
        .map_err(|err| format!("certutil: {err}"))?;
    if !output.status.success() {
        return Err(format!("certutil failed ({})", output.status));
    }
    parse_certutil(&String::from_utf8_lossy(&output.stdout))
        .ok_or_else(|| "no hash in certutil's output".to_owned())
}

/// The hash line of `certutil -hashfile` (older Windows separates the bytes with spaces).
fn parse_certutil(text: &str) -> Option<String> {
    text.lines()
        .map(|line| line.replace(' ', "").to_ascii_lowercase())
        .find(|line| line.len() == 64 && line.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Cross-process guard so two Brasa processes never race to check or download at the same time.
#[cfg(windows)]
struct UpdateCheckLock(windows::Win32::Foundation::HANDLE);

#[cfg(windows)]
impl UpdateCheckLock {
    fn try_acquire() -> Option<Self> {
        use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError};
        use windows::Win32::System::Threading::CreateMutexW;
        use windows::core::HSTRING;

        let name = HSTRING::from("Local\\BrasaUpdateCheck");
        // SAFETY: `name` outlives the call and no security attributes are passed.
        let handle = unsafe { CreateMutexW(None, true, &name) }.ok()?;
        let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        if already_exists {
            // SAFETY: `handle` is a valid kernel handle opened by `CreateMutexW`.
            unsafe {
                let _ = CloseHandle(handle);
            }
            return None;
        }
        Some(Self(handle))
    }
}

#[cfg(windows)]
impl Drop for UpdateCheckLock {
    fn drop(&mut self) {
        use windows::Win32::Foundation::CloseHandle;
        // SAFETY: `self.0` was created by `CreateMutexW` and is closed once on drop.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

#[cfg(not(windows))]
struct UpdateCheckLock;

#[cfg(not(windows))]
impl UpdateCheckLock {
    fn try_acquire() -> Option<Self> {
        Some(Self)
    }
}

#[cfg(test)]
#[path = "brasa_update_tests.rs"]
mod tests;
