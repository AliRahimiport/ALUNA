//! Legacy GPU engines from SHADDER 12.0. They are separate builds in
//! `engine\\<folder>` beside ALUNA-Engine.exe, with their own shader cache, so
//! the standard engine and its cache are never touched.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, ensure};

use crate::config::Config;

/// Mode, folder, engine file, and whether it needs the D3D12 mesh proxy.
const ENGINES: [(&str, &str, &str, bool); 2] = [
    ("nort", "nort", "shadder-nort-engine.exe", false),
    ("pascal", "legacy", "shadder-legacy-engine.exe", true),
];

pub(crate) struct Legacy {
    mode: &'static str,
    folder: &'static str,
    dir: PathBuf,
    exe: PathBuf,
}

fn locate(mode: &str, root: &Path) -> Option<(Legacy, bool)> {
    let &(mode, folder, exe, proxy) = ENGINES.iter().find(|engine| engine.0 == mode)?;
    let dir = root.join("engine").join(folder);
    let engine = Legacy { mode, folder, exe: dir.join(exe), dir };
    Some((engine, proxy))
}

/// The files this engine needs that are not there.
pub(crate) fn missing(mode: &str, root: &Path) -> Vec<PathBuf> {
    let Some((engine, proxy)) = locate(mode, root) else {
        return Vec::new();
    };
    let mut missing = Vec::new();
    if !engine.exe.is_file() {
        missing.push(engine.exe.clone());
    }
    if proxy && !engine.dir.join("d3d12.dll").is_file() {
        missing.push(engine.dir.join("d3d12.dll"));
    }
    if !engine.dir.join("shader-replace").is_dir() {
        missing.push(engine.dir.join("shader-replace"));
    }
    missing
}

/// `None` for the standard engine.
pub(crate) fn select(mode: &str, root: &Path) -> Result<Option<Legacy>> {
    let Some((engine, _)) = locate(mode, root) else {
        return Ok(None);
    };
    if let Some(path) = missing(mode, root).first() {
        anyhow::bail!(
            "Legacy engine file is missing: {}. Copy the engine folders from SHADDER 12.0, or choose Standard in Settings → Graphics.",
            path.display()
        );
    }
    ensure!(engine.dir.is_absolute(), "The legacy engine folder must be an absolute path");
    Ok(Some(engine))
}

impl Legacy {
    pub(crate) fn configure(&self, config: &Config) -> Config {
        let mut config = config.clone();
        config.paths.larp_exe = self.exe.clone();
        config.paths.cache_dir = config.paths.cache_dir.join(self.folder);
        config
    }

    /// Applied last, over the standard launch environment (values from SHADDER 12.0).
    pub(crate) fn apply(&self, child: &mut Command) {
        child.current_dir(&self.dir);
        child.env("LARP_DISPLAY_MODE", "borderless");
        #[cfg(windows)]
        if let Some(name) = self.exe.file_name() {
            // The prebuilt legacy engines can open framed: cover the monitor for them.
            let name = name.to_os_string();
            // F5 colour presets for an engine without them.
            crate::aluna_fx::external(name.to_string_lossy().into_owned());
            std::thread::spawn(move || fullscreen::watch(&name));
        }
        for key in [
            "LARP_DLSS_INT8",
            "LARP_DLSS_INT8_DIR",
            "LARP_DLSS_INT8_FG",
        ] {
            child.env_remove(key);
        }
        child.env("LARP_SHADER_REPLACE", self.dir.join("shader-replace"));
        for (key, value) in [
            ("LARP_RT", "none"),
            ("LARP_CLAMP_HDR", "1"),
            ("LARP_RT_MINIMIZE_MEMORY", "1"),
            ("LARP_RT_POSITIONS_MB", "128"),
            ("LARP_RT_FAST_TRACE", "0"),
            ("LARP_ARENA_KEEP", "128"),
            ("LARP_ANISOTROPY", "8"),
            ("LARP_FMA_SPLIT", "1"),
            ("LARP_HAIR_TILE_SHADOWS", "1"),
            ("LARP_LAZY_PIPELINES", "0"),
        ] {
            child.env(key, value);
        }
        if self.mode == "nort" {
            child.env("LARP_RDNA1_AMBIENT", "0.85");
            // ALUNA's F9/F10 colours (Theme::ALUNA_PANEL in larp-overlay).
            child.env(
                "LARP_OVERLAY_THEME",
                "ember;bg=#0f3d2e;bg-elevated=#15503c;surface=#1c624a;surface-hover=#22705a;\
                 border=#35896b;border-strong=#e8c15a;fg=#fffaf0;fg-muted=#e8f5ea;fg-subtle=#bcdac6;\
                 accent=#ffd35a;accent-fg=#3a1204;ok=#a8ffcf;warn=#ffe59a;danger=#ffa3a3",
            );
        } else {
            // The GTX 10 engine only has named panel colours; forest is the closest.
            child.env("LARP_PANEL_COLOR", "forest");
        }
    }
}

/// Makes a legacy engine's game window borderless fullscreen after it opens.
#[cfg(windows)]
mod fullscreen {
    use std::ffi::OsStr;
    use std::time::{Duration, Instant};

    use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GW_OWNER, GWL_STYLE, GetWindow, GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId,
        IsIconic, IsWindowVisible, SWP_ASYNCWINDOWPOS, SWP_FRAMECHANGED, SWP_NOZORDER, SetForegroundWindow,
        SetWindowLongPtrW, SetWindowPos, WS_POPUP, WS_VISIBLE,
    };
    use windows::core::{BOOL, PWSTR};

    struct Search<'a> {
        name: &'a OsStr,
        found: Option<HWND>,
    }

    fn runs(window: HWND, name: &OsStr) -> bool {
        let mut pid = 0;
        // SAFETY: an out pointer for the owning process.
        unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
        // SAFETY: query-only access; closed below.
        let Ok(process) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else {
            return false;
        };
        let mut path = [0u16; 1024];
        let mut len = path.len() as u32;
        // SAFETY: the buffer and its length.
        let named = unsafe {
            QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len)
        };
        // SAFETY: the handle opened above.
        let _ = unsafe { CloseHandle(process) };
        named.is_ok()
            && std::path::Path::new(&String::from_utf16_lossy(&path[..len as usize]))
                .file_name()
                .is_some_and(|file| file.eq_ignore_ascii_case(name))
    }

    unsafe extern "system" fn visit(window: HWND, data: LPARAM) -> BOOL {
        // SAFETY: `data` is the `Search` that outlives this enumeration.
        let search = unsafe { &mut *(data.0 as *mut Search) };
        let mut rect = RECT::default();
        // SAFETY: plain queries on an enumerated window.
        let game = unsafe {
            IsWindowVisible(window).as_bool()
                && !IsIconic(window).as_bool()
                && GetWindow(window, GW_OWNER).map_or(true, |owner| owner.is_invalid())
                && GetWindowRect(window, &mut rect).is_ok()
        } && rect.right - rect.left >= 640
            && rect.bottom - rect.top >= 360
            && runs(window, search.name);
        if game {
            search.found = Some(window);
        }
        BOOL::from(!game)
    }

    /// Covers the window's monitor; `true` once it has been asked to.
    fn cover(window: HWND) -> bool {
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mut rect = RECT::default();
        // SAFETY: a window just enumerated and sized out structures.
        unsafe {
            let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
            if !GetMonitorInfoW(monitor, &mut info).as_bool() || GetWindowRect(window, &mut rect).is_err() {
                return false;
            }
            let screen = info.rcMonitor;
            if rect == screen && GetWindowLongPtrW(window, GWL_STYLE) as u32 & WS_POPUP.0 != 0 {
                return false;
            }
            SetWindowLongPtrW(window, GWL_STYLE, (WS_POPUP | WS_VISIBLE).0 as isize);
            let moved = SetWindowPos(
                window,
                None,
                screen.left,
                screen.top,
                screen.right - screen.left,
                screen.bottom - screen.top,
                SWP_FRAMECHANGED | SWP_NOZORDER | SWP_ASYNCWINDOWPOS,
            );
            let _ = SetForegroundWindow(window);
            moved.is_ok()
        }
    }

    /// Waits for the window, then keeps it covering for 20 seconds (the engine
    /// may resize it while starting); Alt+Enter is the player's after that.
    pub(super) fn watch(name: &OsStr) {
        let started = Instant::now();
        let mut first: Option<Instant> = None;
        while first.map_or(started.elapsed() < Duration::from_secs(900), |at| at.elapsed() < Duration::from_secs(20)) {
            std::thread::sleep(Duration::from_secs(1));
            let mut search = Search { name, found: None };
            // SAFETY: the callback only uses `search` during this call. Stopping
            // early reports an error, which is expected.
            let _ = unsafe { EnumWindows(Some(visit), LPARAM(&raw mut search as isize)) };
            if let Some(window) = search.found {
                cover(window);
                first.get_or_insert_with(Instant::now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_is_untouched_and_a_missing_engine_is_reported() {
        let root = tempfile::tempdir().unwrap();
        assert!(select("", root.path()).unwrap().is_none());
        assert!(select("nort", root.path()).is_err());
        assert_eq!(missing("pascal", root.path()).len(), 3);
    }
}
