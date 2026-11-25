use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};

use crate::errors::AppError;

static JS_RUNTIME: std::sync::OnceLock<Option<(String, PathBuf)>> = std::sync::OnceLock::new();

/// Resolved yt-dlp path for this process. Cleared after an update so the next
/// lookup compares the managed file with the installer copy again.
static YTDLP_RESOLUTION: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Same threshold the updater uses. A truncated download must not win resolution.
pub(crate) const YTDLP_MIN_BYTES: u64 = 1_000_000;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct BinaryPaths {
    pub ytdlp: PathBuf,
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
}

/// Where a candidate binary came from. Lower rank wins when versions tie,
/// so the in-app update is not shadowed by the copy installed next to the exe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum YtdlpOrigin {
    Managed,
    Beside,
    Bundled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct YtdlpVersion {
    pub year: u32,
    pub month: u32,
    pub day: u32,
    pub build: u32,
}

#[derive(Debug, Clone)]
pub(crate) struct YtdlpCandidate {
    pub path: PathBuf,
    pub origin: YtdlpOrigin,
    pub exists: bool,
    pub version: Option<YtdlpVersion>,
}

pub fn platform_dir() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "windows-x64",
        ("macos", "aarch64") => "macos-aarch64",
        ("macos", "x86_64") => "macos-x64",
        ("linux", "x86_64") => "linux-x64",
        ("linux", "aarch64") => "linux-aarch64",
        _ => "windows-x64",
    }
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

fn bundled_candidates(app: &AppHandle, tool: &str, file: &str) -> Vec<PathBuf> {
    let Some(resource) = app.path().resource_dir().ok() else {
        return Vec::new();
    };
    let candidates = [
        resource
            .join("resources")
            .join("binaries")
            .join(tool)
            .join(platform_dir())
            .join(file),
        resource
            .join("binaries")
            .join(tool)
            .join(platform_dir())
            .join(file),
        resource.join(tool).join(platform_dir()).join(file),
    ];
    candidates
        .into_iter()
        .filter(|path| path.is_file())
        .collect()
}

fn bundled(app: &AppHandle, tool: &str, file: &str) -> Option<PathBuf> {
    bundled_candidates(app, tool, file).into_iter().next()
}

fn from_env(var: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|path| path.is_file())
}

fn from_which(name: &str) -> Option<PathBuf> {
    which::which(name).ok()
}

pub fn detect_js_runtime() -> Option<(String, PathBuf)> {
    JS_RUNTIME.get_or_init(detect_js_runtime_inner).clone()
}

fn is_usable_bin(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let text = path.to_string_lossy();
    if text.contains("WindowsApps") {
        return false;
    }
    match path.metadata() {
        Ok(meta) => meta.len() >= 8_192,
        Err(_) => false,
    }
}

fn detect_js_runtime_inner() -> Option<(String, PathBuf)> {
    if let Some(path) = from_which("deno").filter(|path| is_usable_bin(path)) {
        return Some(("deno".into(), path));
    }
    for candidate in [
        PathBuf::from(r"C:\Program Files\nodejs\node.exe"),
        PathBuf::from(r"C:\Program Files (x86)\nodejs\node.exe"),
    ] {
        if is_usable_bin(&candidate) {
            return Some(("node".into(), candidate));
        }
    }
    if let Some(path) = from_which("node").filter(|path| is_usable_bin(path)) {
        return Some(("node".into(), path));
    }
    if let Some(path) = from_which("bun").filter(|path| is_usable_bin(path)) {
        return Some(("bun".into(), path));
    }
    None
}

pub fn to_forward_slashes(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn install_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
}

fn beside_candidates(file: &str) -> Vec<PathBuf> {
    let Some(dir) = install_dir() else {
        return Vec::new();
    };
    let candidates = [
        dir.join(file),
        dir.join("binaries").join(file),
        dir.join("resources")
            .join("binaries")
            .join("yt-dlp")
            .join(platform_dir())
            .join(file),
        dir.join("resources")
            .join("binaries")
            .join("ffmpeg")
            .join(platform_dir())
            .join(file),
    ];
    candidates
        .into_iter()
        .filter(|path| path.is_file())
        .collect()
}

fn beside_exe(file: &str) -> Option<PathBuf> {
    beside_candidates(file).into_iter().next()
}

fn is_plausible_ytdlp(path: &Path) -> bool {
    path.metadata()
        .map(|meta| meta.is_file() && meta.len() >= YTDLP_MIN_BYTES)
        .unwrap_or(false)
}

fn is_nonempty_file(path: &Path) -> bool {
    path.metadata()
        .map(|meta| meta.is_file() && meta.len() > 0)
        .unwrap_or(false)
}

fn local_app_data() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
}

fn product_name(app: &AppHandle) -> String {
    app.config()
        .product_name
        .clone()
        .unwrap_or_else(|| "ytDownloader".into())
}

/// NSIS currentUser installs land in `%LOCALAPPDATA%\<productName>`. The
/// updater writes to `%LOCALAPPDATA%\<identifier>`. Both are searched so an
/// already-updated install is picked up on the next launch.
fn legacy_windows_copies(app: &AppHandle, file: &str) -> Vec<(PathBuf, YtdlpOrigin)> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let Some(local) = local_app_data() else {
        return Vec::new();
    };
    let product = product_name(app);
    let identifier = app.config().identifier.clone();
    vec![
        (
            local.join(&identifier).join("binaries").join(file),
            YtdlpOrigin::Managed,
        ),
        (
            local.join(&product).join("binaries").join(file),
            YtdlpOrigin::Beside,
        ),
        (local.join(&product).join(file), YtdlpOrigin::Beside),
    ]
}

fn legacy_product_binary(app: &AppHandle, file: &str) -> Option<PathBuf> {
    legacy_windows_copies(app, file)
        .into_iter()
        .find(|(path, origin)| *origin == YtdlpOrigin::Beside && path.is_file())
        .map(|(path, _)| path)
}

fn path_identity(path: &Path) -> PathBuf {
    if path.exists() {
        if let Ok(canonical) = std::fs::canonicalize(path) {
            return canonical;
        }
    }
    path.to_path_buf()
}

pub(crate) fn same_path(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    path_identity(left) == path_identity(right)
}

fn origin_rank(origin: YtdlpOrigin) -> u8 {
    match origin {
        YtdlpOrigin::Managed => 0,
        YtdlpOrigin::Beside => 1,
        YtdlpOrigin::Bundled => 2,
    }
}

/// Copy `chosen` onto the managed path only when that file is missing, or when
/// `chosen` has a strictly newer parsed version. An existing managed file whose
/// `--version` could not be read is left in place so a just-written update is
/// not replaced by the older installer copy.
pub(crate) fn should_promote_over_managed(
    managed_exists: bool,
    managed_version: Option<YtdlpVersion>,
    chosen_origin: YtdlpOrigin,
    chosen_version: Option<YtdlpVersion>,
) -> bool {
    if !managed_exists {
        return chosen_origin != YtdlpOrigin::Managed;
    }
    if chosen_origin == YtdlpOrigin::Managed {
        return false;
    }
    match (managed_version, chosen_version) {
        (Some(managed), Some(chosen)) => chosen > managed,
        _ => false,
    }
}

/// `yt-dlp --version` prints `YYYY.MM.DD` or a nightly `YYYY.MM.DD.HHMMSS`.
pub(crate) fn parse_ytdlp_version(text: &str) -> Option<YtdlpVersion> {
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    let token = line.split_whitespace().next()?.trim_start_matches('v');
    let mut parts = token.split('.');
    let year: u32 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    let build: u32 = parts.next().and_then(|part| part.parse().ok()).unwrap_or(0);
    if !(2000..=2100).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(YtdlpVersion {
        year,
        month,
        day,
        build,
    })
}

/// Highest parsed version wins. Equal versions prefer the managed copy, then
/// the installer copy, then the bundled resource. A candidate with no version
/// never outranks one that reported a version. When nobody reports a version,
/// the same origin order applies.
pub(crate) fn choose_ytdlp(candidates: &[YtdlpCandidate]) -> Option<&YtdlpCandidate> {
    candidates
        .iter()
        .filter(|candidate| candidate.exists)
        .max_by(|left, right| match (left.version, right.version) {
            (Some(left_version), Some(right_version)) => left_version
                .cmp(&right_version)
                .then_with(|| origin_rank(right.origin).cmp(&origin_rank(left.origin))),
            (Some(_), None) => std::cmp::Ordering::Greater,
            (None, Some(_)) => std::cmp::Ordering::Less,
            (None, None) => origin_rank(right.origin).cmp(&origin_rank(left.origin)),
        })
}

fn ytdlp_candidates(app: &AppHandle) -> Vec<YtdlpCandidate> {
    let file = exe("yt-dlp");
    let mut raw = Vec::new();
    if let Some(path) = managed_binary(app, "yt-dlp") {
        raw.push((path, YtdlpOrigin::Managed));
    }
    raw.extend(legacy_windows_copies(app, &file));
    for path in beside_candidates(&file) {
        raw.push((path, YtdlpOrigin::Beside));
    }
    for path in bundled_candidates(app, "yt-dlp", &file) {
        raw.push((path, YtdlpOrigin::Bundled));
    }

    let mut seen = HashSet::new();
    let mut candidates = Vec::new();
    for (path, origin) in raw {
        if !seen.insert(path_identity(&path)) {
            continue;
        }
        let exists = is_plausible_ytdlp(&path);
        let version = if exists {
            probe_ytdlp_version(&path)
        } else {
            None
        };
        candidates.push(YtdlpCandidate {
            path,
            origin,
            exists,
            version,
        });
    }
    candidates
}

fn resolution_lock() -> std::sync::MutexGuard<'static, Option<PathBuf>> {
    YTDLP_RESOLUTION
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub(crate) fn invalidate_ytdlp_resolution() {
    *resolution_lock() = None;
}

/// Single path downloads and the updater share.
///
/// `YT_DLP_PATH` still overrides everything (dev and tests). Otherwise the
/// managed file `%LOCALAPPDATA%\<identifier>\binaries\yt-dlp.exe` is the
/// source of truth. On first use, a newer installer copy — including one left
/// in `%LOCALAPPDATA%\ytDownloader\binaries` by an older build — is copied
/// into that folder. If the copy fails, downloads launch the newer file directly.
pub fn resolve_ytdlp(app: &AppHandle) -> Result<PathBuf, AppError> {
    if let Some(path) = from_env("YT_DLP_PATH") {
        return Ok(path);
    }
    let mut slot = resolution_lock();
    if let Some(path) = slot.clone() {
        if is_plausible_ytdlp(&path) {
            return Ok(path);
        }
    }
    let path = select_runtime_ytdlp(app)?;
    *slot = Some(path.clone());
    Ok(path)
}

fn select_runtime_ytdlp(app: &AppHandle) -> Result<PathBuf, AppError> {
    let managed = managed_binary(app, "yt-dlp");
    let candidates = ytdlp_candidates(app);
    let Some(chosen) = choose_ytdlp(&candidates).cloned() else {
        return from_which("yt-dlp").ok_or_else(|| AppError::MissingBinary("yt-dlp".into()));
    };
    let Some(managed) = managed else {
        log_ytdlp(app, &chosen.path);
        return Ok(chosen.path);
    };
    if same_path(&managed, &chosen.path) {
        log_ytdlp(app, &managed);
        return Ok(managed);
    }
    let managed_version = candidates
        .iter()
        .find(|candidate| same_path(&candidate.path, &managed))
        .and_then(|candidate| candidate.version);
    let managed_exists = is_plausible_ytdlp(&managed);
    if should_promote_over_managed(
        managed_exists,
        managed_version,
        chosen.origin,
        chosen.version,
    ) {
        match promote_file(&chosen.path, &managed) {
            Ok(()) => {
                crate::logging::log(
                    app,
                    "info",
                    &format!(
                        "Copied newer yt-dlp from {} to {}",
                        chosen.path.display(),
                        managed.display()
                    ),
                );
                return Ok(managed);
            }
            Err(error) => {
                crate::logging::log(
                    app,
                    "warn",
                    &format!(
                        "Could not copy yt-dlp into {} ({error}). Downloads will use {}.",
                        managed.display(),
                        chosen.path.display()
                    ),
                );
                return Ok(chosen.path);
            }
        }
    }
    if managed_exists {
        crate::logging::log(
            app,
            "info",
            &format!(
                "Keeping managed yt-dlp at {}. It was not replaced with {}.",
                managed.display(),
                chosen.path.display()
            ),
        );
        log_ytdlp(app, &managed);
        return Ok(managed);
    }
    log_ytdlp(app, &chosen.path);
    Ok(chosen.path)
}

fn log_ytdlp(app: &AppHandle, path: &Path) {
    let version = probe_ytdlp_version_line(path).unwrap_or_else(|| "unknown".into());
    crate::logging::log(
        app,
        "info",
        &format!("Using yt-dlp {version} at {}", path.display()),
    );
}

pub fn resolve_ffmpeg(app: &AppHandle) -> Result<PathBuf, AppError> {
    resolve_companion(app, "FFMPEG_PATH", "ffmpeg", "ffmpeg", "FFmpeg", true)
}

pub fn resolve_ffprobe(app: &AppHandle) -> Result<PathBuf, AppError> {
    resolve_companion(app, "FFPROBE_PATH", "ffprobe", "ffmpeg", "FFprobe", true)
}

/// FFmpeg and FFprobe follow the same precedence as yt-dlp: env override,
/// then a file in the managed binaries directory, then the install directory,
/// then the bundled resource, then PATH / WinGet. Nothing downloads FFmpeg
/// today, so the managed slot stays empty unless a copy is placed there.
fn resolve_companion(
    app: &AppHandle,
    env_var: &str,
    name: &str,
    bundle_tool: &str,
    missing_label: &str,
    winget: bool,
) -> Result<PathBuf, AppError> {
    if let Some(path) = from_env(env_var) {
        return Ok(path);
    }
    let file = exe(name);
    if let Some(path) = managed_binary(app, name).filter(|path| is_nonempty_file(path)) {
        return Ok(path);
    }
    if let Some(path) = beside_exe(&file) {
        return Ok(path);
    }
    if let Some(path) = legacy_product_binary(app, &file) {
        return Ok(path);
    }
    if let Some(path) = bundled(app, bundle_tool, &file) {
        return Ok(path);
    }
    if let Some(path) = from_which(name) {
        return Ok(path);
    }
    if winget {
        if let Some(path) = from_winget(&file) {
            return Ok(path);
        }
    }
    Err(AppError::MissingBinary(missing_label.into()))
}

/// WinGet installs land outside PATH for non-interactive processes, so look
/// through its package folders before giving up on a system FFmpeg.
fn from_winget(file: &str) -> Option<PathBuf> {
    let root = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)?
        .join("Microsoft")
        .join("WinGet")
        .join("Packages");
    let packages = std::fs::read_dir(root).ok()?;
    for package in packages.flatten() {
        if !package
            .file_name()
            .to_string_lossy()
            .to_lowercase()
            .contains("ffmpeg")
        {
            continue;
        }
        if let Some(found) = find_file_shallow(&package.path(), file, 4) {
            return Some(found);
        }
    }
    None
}

fn find_file_shallow(dir: &Path, file: &str, depth: usize) -> Option<PathBuf> {
    let candidate = dir.join(file);
    if candidate.is_file() {
        return Some(candidate);
    }
    if depth == 0 {
        return None;
    }
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        if entry.path().is_dir() {
            if let Some(found) = find_file_shallow(&entry.path(), file, depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

#[allow(dead_code)]
pub fn resolve_all(app: &AppHandle) -> Result<BinaryPaths, AppError> {
    Ok(BinaryPaths {
        ytdlp: resolve_ytdlp(app)?,
        ffmpeg: resolve_ffmpeg(app)?,
        ffprobe: resolve_ffprobe(app)?,
    })
}

pub fn ytdlp_managed_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    managed_binary(app, "yt-dlp")
        .ok_or_else(|| AppError::Message("Could not resolve application data folder.".into()))
}

fn managed_binary(app: &AppHandle, name: &str) -> Option<PathBuf> {
    let dir = app.path().app_local_data_dir().ok()?.join("binaries");
    let _ = std::fs::create_dir_all(&dir);
    Some(dir.join(exe(name)))
}

#[allow(dead_code)]
pub fn ffmpeg_dir(ffmpeg: &Path) -> PathBuf {
    ffmpeg
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn first_version_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| line.to_string())
}

fn probe_ytdlp_version(path: &Path) -> Option<YtdlpVersion> {
    parse_ytdlp_version(&probe_ytdlp_version_line(path)?)
}

pub(crate) fn probe_ytdlp_version_line(path: &Path) -> Option<String> {
    let line = run_tool_output(path, &["--version"])?;
    parse_ytdlp_version(&line)?;
    Some(line)
}

fn run_tool_output(path: &Path, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new(path);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd.spawn().ok()?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() > Duration::from_secs(8) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(40)),
            Err(_) => return None,
        }
    }
    let output = child.wait_with_output().ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    first_version_line(&stdout).or_else(|| first_version_line(&stderr))
}

/// Run `--version` on the path downloads will actually launch.
///
/// The updater writes the managed file first. This refuses success when that
/// file is not the one `resolve_ytdlp` returns, and when the binary does not
/// print a yt-dlp version. `YT_DLP_PATH` is a dev override: the managed file
/// is still checked, and a warning is logged because downloads will not use it.
pub(crate) fn confirm_ytdlp_update(app: &AppHandle, written_to: &Path) -> Result<String, AppError> {
    invalidate_ytdlp_resolution();
    let runtime = resolve_ytdlp(app)?;
    let check = if same_path(&runtime, written_to) {
        runtime
    } else if std::env::var_os("YT_DLP_PATH").is_some() {
        crate::logging::log(
            app,
            "warn",
            "YT_DLP_PATH is set, so downloads keep using that override instead of the updated file.",
        );
        written_to.to_path_buf()
    } else {
        return Err(AppError::Message(format!(
            "yt-dlp was saved to {} but downloads would still launch {}.",
            written_to.display(),
            runtime.display()
        )));
    };
    probe_ytdlp_version_line(&check).ok_or_else(|| {
        AppError::Message(
            "yt-dlp was replaced, but --version failed on the path downloads use.".into(),
        )
    })
}

fn promote_file(src: &Path, dest: &Path) -> Result<(), AppError> {
    if same_path(src, dest) {
        return Ok(());
    }
    let bytes = std::fs::read(src)?;
    let backup = replace_executable(dest, &bytes)?;
    commit_executable_replace(backup);
    Ok(())
}

fn sibling(dest: &Path, suffix: &str) -> PathBuf {
    let name = dest
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("yt-dlp.exe");
    dest.with_file_name(format!("{name}.{suffix}"))
}

fn unique_suffix(label: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    format!("{label}-{}-{nanos}", std::process::id())
}

fn is_in_use(error: &std::io::Error) -> bool {
    // ACCESS_DENIED (5), SHARING_VIOLATION (32), LOCK_VIOLATION (33).
    matches!(error.raw_os_error(), Some(5) | Some(32) | Some(33))
}

fn is_sharing_violation(error: &AppError) -> bool {
    match error {
        AppError::Io(io) => is_in_use(io),
        _ => false,
    }
}

/// Replace `dest` with `bytes`. The previous file, if there was one, is left
/// at the returned path until [`commit_executable_replace`] or
/// [`rollback_executable_replace`].
///
/// On Windows a running `yt-dlp.exe` can refuse the rename. This retries a
/// sharing violation so an update that starts as the failed download's process
/// exits can still land. The temp file and the backup use unique names so a
/// locked leftover cannot block the next attempt.
pub(crate) fn replace_executable(dest: &Path, bytes: &[u8]) -> Result<Option<PathBuf>, AppError> {
    if (bytes.len() as u64) < YTDLP_MIN_BYTES {
        return Err(AppError::Message(
            "The yt-dlp download did not complete successfully.".into(),
        ));
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = sibling(dest, &unique_suffix("new"));
    std::fs::write(&tmp, bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(&tmp) {
            let mut permissions = meta.permissions();
            permissions.set_mode(0o755);
            let _ = std::fs::set_permissions(&tmp, permissions);
        }
    }
    let written = std::fs::metadata(&tmp).map(|meta| meta.len()).unwrap_or(0);
    if written < YTDLP_MIN_BYTES {
        let _ = std::fs::remove_file(&tmp);
        return Err(AppError::Message(
            "The yt-dlp download did not complete successfully.".into(),
        ));
    }

    let mut last_in_use = false;
    for attempt in 0..8 {
        match swap_in(&tmp, dest) {
            Ok(backup) => return Ok(backup),
            Err(error) if is_sharing_violation(&error) && attempt + 1 < 8 => {
                last_in_use = true;
                std::thread::sleep(Duration::from_millis(150 * (attempt as u64 + 1)));
            }
            Err(error) if is_sharing_violation(&error) => {
                last_in_use = true;
                break;
            }
            Err(error) => {
                let _ = std::fs::remove_file(&tmp);
                return Err(error);
            }
        }
    }
    let _ = std::fs::remove_file(&tmp);
    if last_in_use {
        return Err(AppError::Message(
            "yt-dlp.exe is in use. Wait for the current download to finish, then update again."
                .into(),
        ));
    }
    Err(AppError::Message("Could not replace yt-dlp.exe.".into()))
}

fn swap_in(tmp: &Path, dest: &Path) -> Result<Option<PathBuf>, AppError> {
    if !dest.exists() {
        std::fs::rename(tmp, dest)?;
        return Ok(None);
    }
    let backup = sibling(dest, &unique_suffix("bak"));
    if let Err(error) = std::fs::rename(dest, &backup) {
        return Err(error.into());
    }
    if let Err(error) = std::fs::rename(tmp, dest) {
        let _ = std::fs::rename(&backup, dest);
        return Err(error.into());
    }
    Ok(Some(backup))
}

pub(crate) fn commit_executable_replace(backup: Option<PathBuf>) {
    if let Some(path) = backup {
        let _ = std::fs::remove_file(path);
    }
}

pub(crate) fn rollback_executable_replace(dest: &Path, backup: Option<PathBuf>) {
    let Some(backup) = backup else {
        return;
    };
    if !backup.is_file() {
        return;
    }
    for attempt in 0..6 {
        let _ = std::fs::remove_file(dest);
        if std::fs::rename(&backup, dest).is_ok() {
            return;
        }
        if attempt + 1 < 6 {
            std::thread::sleep(Duration::from_millis(100 * (attempt as u64 + 1)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(
        path: &str,
        origin: YtdlpOrigin,
        version: Option<&str>,
        exists: bool,
    ) -> YtdlpCandidate {
        YtdlpCandidate {
            path: PathBuf::from(path),
            origin,
            exists,
            version: version.and_then(parse_ytdlp_version),
        }
    }

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ytdownloader-{label}-{}-{}",
            std::process::id(),
            unique_suffix("t").replace('.', "-")
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn parses_stable_and_nightly_versions() {
        let stable = parse_ytdlp_version("2026.11.23\n").unwrap();
        assert_eq!(
            stable,
            YtdlpVersion {
                year: 2026,
                month: 11,
                day: 23,
                build: 0,
            }
        );
        assert!(
            parse_ytdlp_version("2026.11.23").unwrap() > parse_ytdlp_version("2026.07.04").unwrap()
        );
        assert!(
            parse_ytdlp_version("2026.11.23.232850").unwrap()
                > parse_ytdlp_version("v2026.11.23").unwrap()
        );
        assert!(parse_ytdlp_version("not a version").is_none());
        assert!(parse_ytdlp_version("2026.13.01").is_none());
    }

    #[test]
    fn prefers_updated_managed_binary_over_older_install_copy() {
        // The reported install: updater wrote 2026.11.23 under the identifier
        // folder, while downloads launched 2026.07.04 next to the exe.
        let candidates = vec![
            candidate(
                r"C:\Users\me\AppData\Local\com.ytdownloader.app\binaries\yt-dlp.exe",
                YtdlpOrigin::Managed,
                Some("2026.11.23"),
                true,
            ),
            candidate(
                r"C:\Users\me\AppData\Local\ytDownloader\binaries\yt-dlp.exe",
                YtdlpOrigin::Beside,
                Some("2026.07.04"),
                true,
            ),
        ];
        let chosen = choose_ytdlp(&candidates).unwrap();
        assert_eq!(chosen.origin, YtdlpOrigin::Managed);
        assert_eq!(chosen.version.unwrap().month, 11);
    }

    #[test]
    fn prefers_newer_install_copy_over_stale_managed_binary() {
        let candidates = vec![
            candidate(
                "managed/yt-dlp.exe",
                YtdlpOrigin::Managed,
                Some("2026.07.04"),
                false,
            ),
            candidate(
                "managed-present/yt-dlp.exe",
                YtdlpOrigin::Managed,
                Some("2026.07.04"),
                true,
            ),
            candidate(
                "install/yt-dlp.exe",
                YtdlpOrigin::Beside,
                Some("2026.11.23"),
                true,
            ),
        ];
        let chosen = choose_ytdlp(&candidates).unwrap();
        assert_eq!(chosen.origin, YtdlpOrigin::Beside);
    }

    #[test]
    fn managed_copy_wins_when_versions_match() {
        let candidates = vec![
            candidate(
                "install/yt-dlp.exe",
                YtdlpOrigin::Beside,
                Some("2026.11.23"),
                true,
            ),
            candidate(
                "bundled/yt-dlp.exe",
                YtdlpOrigin::Bundled,
                Some("2026.11.23"),
                true,
            ),
            candidate(
                "managed/yt-dlp.exe",
                YtdlpOrigin::Managed,
                Some("2026.11.23"),
                true,
            ),
        ];
        let chosen = choose_ytdlp(&candidates).unwrap();
        assert_eq!(chosen.origin, YtdlpOrigin::Managed);
    }

    #[test]
    fn falls_back_to_install_then_bundle_when_managed_is_missing() {
        let candidates = vec![
            candidate("managed/yt-dlp.exe", YtdlpOrigin::Managed, None, false),
            candidate(
                "bundled/yt-dlp.exe",
                YtdlpOrigin::Bundled,
                Some("2026.07.04"),
                true,
            ),
            candidate(
                "install/yt-dlp.exe",
                YtdlpOrigin::Beside,
                Some("2026.07.04"),
                true,
            ),
        ];
        let chosen = choose_ytdlp(&candidates).unwrap();
        assert_eq!(chosen.origin, YtdlpOrigin::Beside);
    }

    #[test]
    fn readable_version_beats_an_unreadable_managed_file() {
        let candidates = vec![
            candidate("managed/yt-dlp.exe", YtdlpOrigin::Managed, None, true),
            candidate(
                "install/yt-dlp.exe",
                YtdlpOrigin::Beside,
                Some("2026.07.04"),
                true,
            ),
        ];
        let chosen = choose_ytdlp(&candidates).unwrap();
        assert_eq!(chosen.origin, YtdlpOrigin::Beside);
    }

    #[test]
    fn promotes_only_a_strictly_newer_file_over_managed() {
        let older = parse_ytdlp_version("2026.07.04");
        let newer = parse_ytdlp_version("2026.11.23");
        assert!(should_promote_over_managed(
            false,
            None,
            YtdlpOrigin::Beside,
            older,
        ));
        assert!(should_promote_over_managed(
            true,
            older,
            YtdlpOrigin::Beside,
            newer,
        ));
        assert!(!should_promote_over_managed(
            true,
            newer,
            YtdlpOrigin::Beside,
            older,
        ));
        // A just-written update that has not reported a version yet must not
        // be overwritten by the older installer copy.
        assert!(!should_promote_over_managed(
            true,
            None,
            YtdlpOrigin::Beside,
            older,
        ));
        assert!(!should_promote_over_managed(
            true,
            newer,
            YtdlpOrigin::Managed,
            newer,
        ));
    }

    #[test]
    fn managed_wins_when_no_candidate_reports_a_version() {
        let candidates = vec![
            candidate("install/yt-dlp.exe", YtdlpOrigin::Beside, None, true),
            candidate("managed/yt-dlp.exe", YtdlpOrigin::Managed, None, true),
        ];
        let chosen = choose_ytdlp(&candidates).unwrap();
        assert_eq!(chosen.origin, YtdlpOrigin::Managed);
    }

    #[test]
    fn replace_rejects_a_truncated_download_and_roundtrips_backup() {
        let dir = temp_dir("replace");
        let dest = dir.join("yt-dlp.exe");
        let error = replace_executable(&dest, &[7u8; 100]).unwrap_err();
        assert!(error.user_message().contains("did not complete"));
        assert!(!dest.exists());

        let original = vec![1u8; YTDLP_MIN_BYTES as usize];
        std::fs::write(&dest, &original).unwrap();
        let mut updated = vec![2u8; YTDLP_MIN_BYTES as usize];
        updated[0] = 9;
        let backup = replace_executable(&dest, &updated).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap()[0], 9);
        assert!(backup.as_ref().unwrap().is_file());
        assert_ne!(backup.as_ref().unwrap(), &dest);

        rollback_executable_replace(&dest, backup);
        assert_eq!(std::fs::read(&dest).unwrap()[0], 1);

        let mut again = vec![3u8; YTDLP_MIN_BYTES as usize];
        again[0] = 4;
        let backup = replace_executable(&dest, &again).unwrap();
        commit_executable_replace(backup);
        assert_eq!(std::fs::read(&dest).unwrap()[0], 4);
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(leftovers.len(), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sharing_violation_is_treated_as_file_in_use() {
        assert!(is_in_use(&std::io::Error::from_raw_os_error(32)));
        assert!(is_in_use(&std::io::Error::from_raw_os_error(5)));
        assert!(!is_in_use(&std::io::Error::from_raw_os_error(2)));
    }
}
