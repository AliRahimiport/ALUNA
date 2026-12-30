//! What the player sees while something takes minutes before the game's own window is there (docs/PC_RENDER.md, "Pipelines before play"): what is being
//! done, how far it is, how long that takes, and a button to go on without waiting.
//!
//! It is a small window of its own, painted like the first start's window and with a thread of its own, so that it answers while the rest works. It stays until the
//! game's window is in front. If it went before that, Windows would hand the foreground to another program, and the game would begin behind that one.
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::Ordering::{Acquire, Release};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8};
use std::sync::mpsc::channel;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION, BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, EndPaint,
    GetMonitorInfoW, InvalidateRect, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint, PAINTSTRUCT, SRCCOPY, SelectObject,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_RETURN, VK_SPACE};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::page::Page;
use super::paint::{Canvas, paint};

/// What the player wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Wish {
    Wait,
    /// To play now.
    GoOn,
    /// Not to play at all: the window was closed.
    End,
}

/// What stands in the window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Now {
    /// How far it is: all of it is one.
    part: f32,
    left: Option<Duration>,
    /// It is over, and the game is starting.
    begins: bool,
    /// The player wants to play now, and what the game cannot do without is still to be done.
    hastens: bool,
    /// They are only loaded from disk, as at every start.
    loads: bool,
}

impl Now {
    /// The title, what it is for, and what "Play now" means.
    fn words(&self) -> [&'static str; 3] {
        [
            "ALUNA",
            "ALUNA is getting your game ready.",
            "You can start now; it may stutter for a while.",
        ]
    }
}

/// What the pointer can be over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Spot {
    None,
    Button,
    Close,
}

static WINDOW: AtomicIsize = AtomicIsize::new(0);
static WISH: AtomicU8 = AtomicU8::new(Wish::Wait as u8);
/// What stands there, and since when it says how long it takes.
static NOW: Mutex<(Now, Option<Instant>)> = Mutex::new((Now { part: 0.0, left: None, begins: false, hastens: false, loads: false }, None));
static SINCE: Mutex<Option<Instant>> = Mutex::new(None);
static OVER: AtomicU8 = AtomicU8::new(Spot::None as u8);
static DOWN: AtomicU8 = AtomicU8::new(Spot::None as u8);
/// It is to be painted anew, and has been told so.
static STALE: AtomicBool = AtomicBool::new(false);
/// When set by the launcher, progress is written into this directory instead of opening a Win32 window.
const EMBED_ENV: &str = "ALUNA_NATIVE_EMBED_DIR";
static EMBED: AtomicBool = AtomicBool::new(false);
static LAST_ACTION_CHECK: Mutex<Option<Instant>> = Mutex::new(None);
static LAST_STATE_WRITE: Mutex<Option<Instant>> = Mutex::new(None);

/// Messages of ours: something in it is new; it is not needed any more.
const NEW: u32 = WM_APP + 1;
const GOES: u32 = WM_APP + 2;
/// Windows': the pointer went.
const WM_MOUSELEAVE: u32 = 0x02A3;

fn now() -> MutexGuard<'static, (Now, Option<Instant>)> {
    NOW.lock().unwrap_or_else(PoisonError::into_inner)
}

// ---- What others say to it ---------------------------------------------------------------------------------------------------------------

/// Shows it. Whether it is there: without it all goes on the same, only nobody sees it.
pub(crate) fn open() -> bool {
    *now() = Default::default();
    *SINCE.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
    WISH.store(Wish::Wait as u8, Release);
    if let Some(dir) = embed_dir() {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::remove_file(dir.join("action.txt"));
        EMBED.store(true, Release);
        *LAST_STATE_WRITE.lock().unwrap_or_else(PoisonError::into_inner) = None;
        *LAST_ACTION_CHECK.lock().unwrap_or_else(PoisonError::into_inner) = None;
        write_embed(&dir, &Now::default(), true);
        return true;
    }
    EMBED.store(false, Release);
    let (tell, there) = channel();
    let lives = move || {
        let window = make();
        let _ = tell.send(window.is_some());
        if window.is_some() {
            // SAFETY: messages for this thread's window, with room for one.
            unsafe {
                let mut message: MSG = std::mem::zeroed();
                while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
    };
    std::thread::Builder::new().name("pc-waiting".into()).spawn(lives).is_ok() && there.recv() == Ok(true)
}

/// Shows it once more, for what is only loaded: the same window, if it is still there.
pub(crate) fn again() -> bool {
    if WINDOW.load(Acquire) == 0 {
        let there = open();
        now().0.loads = true;
        if there {
            anew();
        }
        return there;
    }
    *now() = (Now { loads: true, ..Now::default() }, None);
    *SINCE.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
    WISH.store(Wish::Wait as u8, Release);
    anew();
    true
}

/// This part of it is done (all is one), and the rest takes so long.
pub(crate) fn at(part: f32, left: Option<Duration>) {
    /// (Or it would jump to and fro between two numbers.)
    const STAYS: Duration = Duration::from_secs(3);
    let mut n = now();
    let (was, since) = *n;
    let left = if was.left.is_none() || since.is_none_or(|s| s.elapsed() >= STAYS) { left } else { was.left };
    let is = Now { part: part.clamp(0.0, 1.0), left, ..was };
    if is != was {
        *n = (is, if left == was.left { since } else { Some(Instant::now()) });
        drop(n);
        if EMBED.load(Acquire) {
            if let Some(dir) = embed_dir() {
                write_embed(&dir, &is, false);
            }
        } else {
            anew();
        }
    }
}

pub(crate) fn wish() -> Wish {
    if EMBED.load(Acquire) {
        poll_embed_action();
    }
    match WISH.load(Acquire) {
        1 => Wish::GoOn,
        2 => Wish::End,
        _ => Wish::Wait,
    }
}

/// The button was pressed, and it takes a little longer until the game can begin. What [`at`] says is of that from now on.
pub(crate) fn hastens() {
    let mut n = now();
    if !n.0.hastens {
        // (How long all of it takes says nothing any more.)
        let is = Now { hastens: true, left: None, ..n.0 };
        *n = (is, None);
        drop(n);
        if EMBED.load(Acquire) {
            if let Some(dir) = embed_dir() {
                write_embed(&dir, &is, true);
            }
        } else {
            anew();
        }
    }
}

/// There is nothing to wait for any more but the game's own window.
pub(crate) fn begins() {
    let is = {
        let mut n = now();
        n.0.begins = true;
        n.0
    };
    if EMBED.load(Acquire) {
        if let Some(dir) = embed_dir() {
            write_embed(&dir, &is, true);
        }
    } else {
        anew();
    }
}

/// The game's window is in front.
pub(crate) fn over() {
    EMBED.store(false, Release);
    if let Some(dir) = embed_dir() {
        let _ = std::fs::remove_file(dir.join("state.json"));
        let _ = std::fs::remove_file(dir.join("action.txt"));
    }
    post(GOES);
}

fn embed_dir() -> Option<PathBuf> {
    std::env::var_os(EMBED_ENV).filter(|v| !v.is_empty()).map(PathBuf::from)
}

fn poll_embed_action() {
    {
        let mut last = LAST_ACTION_CHECK.lock().unwrap_or_else(PoisonError::into_inner);
        if last.is_some_and(|t| t.elapsed() < Duration::from_millis(80)) {
            return;
        }
        *last = Some(Instant::now());
    }
    let Some(dir) = embed_dir() else { return };
    let path = dir.join("action.txt");
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    let _ = std::fs::remove_file(&path);
    match text.trim() {
        "play" => {
            if !no_button() {
                wants(Wish::GoOn);
            }
        }
        "quit" => wants(Wish::End),
        _ => {}
    }
}

fn json_esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn write_embed(dir: &Path, is: &Now, force: bool) {
    if !force {
        let mut last = LAST_STATE_WRITE.lock().unwrap_or_else(PoisonError::into_inner);
        if last.is_some_and(|t| t.elapsed() < Duration::from_millis(120)) {
            return;
        }
        *last = Some(Instant::now());
    } else {
        *LAST_STATE_WRITE.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
    }
    let part = if is.begins { 1.0 } else { is.part };
    let percent = (part * 100.0).round().clamp(0.0, 100.0) as u64;
    let step_line = if is.begins {
        "The game is starting\u{2026}".to_owned()
    } else if is.hastens {
        "ALUNA is finishing up\u{2026}".to_owned()
    } else {
        "ALUNA is lighting the pipelines for your GPU".to_owned()
    };
    let count_line = if is.begins {
        "100 %".to_owned()
    } else {
        format!("{percent} %  {}", how_long(is.left))
    };
    let doing_line = if is.begins {
        String::new()
    } else if is.hastens {
        "The game starts in a moment.".to_owned()
    } else {
        String::new()
    };
    let can_play_now = !is.begins && !is.hastens;
    let [title, why, then] = is.words();
    let payload = format!(
        "{{\"phase\":\"waiting\",\"title\":{},\"about\":{},\"stepLine\":{},\"countLine\":{},\"doingLine\":{},\"percent\":{},\"indeterminate\":false,\"canPlayNow\":{},\"playLabel\":{},\"playAbout\":{},\"begins\":{},\"hastens\":{}}}",
        json_esc(title),
        json_esc(why),
        json_esc(&step_line),
        json_esc(&count_line),
        json_esc(&doing_line),
        percent,
        can_play_now,
        json_esc("Play now"),
        json_esc(then),
        is.begins,
        is.hastens,
    );
    let tmp = dir.join("state.tmp");
    let dst = dir.join("state.json");
    if std::fs::write(&tmp, &payload).is_ok() {
        if std::fs::rename(&tmp, &dst).is_err() {
            let _ = std::fs::write(&dst, &payload);
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

fn post(message: u32) {
    let window = WINDOW.load(Acquire);
    if window != 0 {
        // SAFETY: a message with nothing in it, for a window of ours. (If that has gone, Windows says no.)
        unsafe { PostMessageW(window as HWND, message, 0, 0) };
    }
}

fn anew() {
    if !STALE.swap(true, Release) {
        post(NEW);
    }
}

// ---- What stands in it: ALUNA's own loading window, as at a first start (apps/larp/src/native/window.rs) ----------------------------------

/// The client area at 96 dots an inch, the picture's height, the margin, and the two buttons (left, top, right, bottom).
const SIZE_AT: (i32, i32) = (720, 610);
const ART_H: i32 = 405;
const MARGIN: i32 = 26;
const PLAY: [i32; 4] = [SIZE_AT.0 - MARGIN - 124, ART_H + 158, SIZE_AT.0 - MARGIN, ART_H + 192];
const QUIT: [i32; 4] = [PLAY[0] - 12 - 84, PLAY[1], PLAY[0] - 12, PLAY[3]];

/// What the window says: the title, the step, the count, and two lines below.
fn says(now: &Now, secs: u64) -> [String; 5] {
    let [_, why, then] = now.words();
    let part = if now.begins { 1.0 } else { now.part };
    let step = if now.begins {
        "The game is starting\u{2026}".into()
    } else if now.hastens {
        "Finishing essential graphics programs\u{2026}".into()
    } else {
        let what = if now.loads { "ALUNA is loading" } else { "ALUNA is preparing your game" };
        format!("{what}  ({}:{:02})", secs / 60, secs % 60)
    };
    let mut count = format!("{} %", (part * 100.0) as u32);
    if !now.begins {
        count.push_str("  ");
        count.push_str(&how_long(now.left));
    }
    let then = if now.begins {
        ""
    } else if now.hastens {
        "The game starts in a moment."
    } else {
        then
    };
    ["ALUNA".into(), step, count, why.into(), then.into()]
}

fn how_long(left: Option<Duration>) -> String {
    match left.map(|l| l.as_secs()) {
        None => "working out how long it takes".into(),
        Some(0..60) => "less than a minute left".into(),
        Some(seconds) => {
            let minutes = seconds.div_ceil(60).min(30);
            format!("about {minutes} minute{} left", if minutes == 1 { "" } else { "s" })
        }
    }
}

/// What a place of the client area (at 96 dots an inch) belongs to. `pressed`: there is no button any more.
fn spot([x, y]: [i32; 2], pressed: bool) -> Spot {
    let on = |[l, t, r, b]: [i32; 4]| x >= l && x < r && y >= t && y < b;
    if !pressed && on(PLAY) {
        Spot::Button
    } else if !pressed && on(QUIT) {
        Spot::Close
    } else {
        Spot::None
    }
}

/// The launcher's colours and the drawing with GDI, the same as in the first start's window.
mod art {
    use std::sync::OnceLock;

    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::*;

    use super::{ART_H, MARGIN, Now, PLAY, QUIT, SIZE_AT, Spot, says};

    const ART: &[u8] = include_bytes!("../../../../../apps/larp/src/native/aluna_splash.bgra");
    const FACE: &str = "Segoe UI";

    /// A colour (sRGB, 0 to 255 each).
    type Rgb = [u8; 3];

    /// The launcher's theme, as far as this window needs it: the values of `larp-gpu`'s `overlay/theme.rs`, which is private to it.
    #[derive(Clone, Copy, Debug, PartialEq)]
    #[allow(dead_code)]
    struct Theme {
        bg: Rgb,
        surface_hover: Rgb,
        border: Rgb,
        fg: Rgb,
        fg_muted: Rgb,
        accent: Rgb,
        ok: Rgb,
        warn: Rgb,
    }

    const fn rgb(hex: u32) -> Rgb {
        [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8]
    }

    const fn theme_of(all: [u32; 8]) -> Theme {
        let [bg, surface_hover, border, fg, fg_muted, accent, ok, warn] = all;
        Theme {
            bg: rgb(bg),
            surface_hover: rgb(surface_hover),
            border: rgb(border),
            fg: rgb(fg),
            fg_muted: rgb(fg_muted),
            accent: rgb(accent),
            ok: rgb(ok),
            warn: rgb(warn),
        }
    }

    const SUNSET: Theme = theme_of([0x0f3d2e, 0x22705a, 0x35896b, 0xfffaf0, 0xbcdac6, 0xffd35a, 0xa8ffcf, 0xffe59a]);
    const PRESETS: [(&str, Theme); 8] = [
        ("sunset", SUNSET),
        ("aluna", SUNSET),
        ("ember", SUNSET),
        ("obsidian", theme_of([0x0c0c0c, 0x222222, 0x262626, 0xf2f2f2, 0xa3a3a3, 0xf5f5f5, 0x7fa68a, 0xbfa06c])),
        ("paper", theme_of([0xf7f6f3, 0xe5e2db, 0xdedbd4, 0x141413, 0x52504c, 0x141413, 0x3f6b4b, 0x8f6c2e])),
        ("zinc", theme_of([0x18181b, 0x313138, 0x32323a, 0xf4f4f6, 0xa1a1aa, 0xf4f4f6, 0x7ea68d, 0xc2a46e])),
        ("chalk", theme_of([0xe6e6e4, 0xd0d0cc, 0xc4c4c0, 0x171717, 0x4a4a48, 0x1a1a1a, 0x386144, 0x876428])),
        ("ink", theme_of([0x000000, 0x1d1d1d, 0x2c2c2c, 0xffffff, 0xc2c2c2, 0xffffff, 0xffffff, 0xb8b8b8])),
    ];

    impl Theme {
        /// `sunset;bg=#07142b;accent=#ff74be`: a preset's name, and colours of its own.
        fn parse(spec: &str) -> Theme {
            let mut theme = SUNSET;
            for part in spec.split(';').map(str::trim) {
                let Some((key, value)) = part.split_once('=') else {
                    if let Some((_, preset)) = PRESETS.iter().find(|(name, _)| part.eq_ignore_ascii_case(name)) {
                        theme = *preset;
                    }
                    continue;
                };
                let value = value.trim().trim_start_matches('#');
                let Some(colour) = u32::from_str_radix(value, 16).ok().filter(|_| value.len() == 6).map(rgb) else { continue };
                match key.trim().to_ascii_lowercase().as_str() {
                    "bg" => theme.bg = colour,
                    "surface-hover" => theme.surface_hover = colour,
                    "border" => theme.border = colour,
                    "fg" => theme.fg = colour,
                    "fg-muted" => theme.fg_muted = colour,
                    "accent" => theme.accent = colour,
                    "ok" => theme.ok = colour,
                    "warn" => theme.warn = colour,
                    _ => {}
                }
            }
            theme
        }

        /// The gradient of the bar and of the line on top: the overlay's blue, pink and orange for Sunset, the accent's own else.
        fn stops(&self) -> [Rgb; 3] {
            if self.accent == SUNSET.accent {
                return [rgb(0xe8394f), rgb(0xffd35a), rgb(0x2fe08a)];
            }
            let end = mix(self.accent, self.warn, 0.35);
            [self.accent, mix(self.accent, end, 0.5), end]
        }

        /// Text on the accent.
        fn on_accent(&self) -> Rgb {
            if luma(self.accent) > 128.0 { [0x07, 0x0b, 0x14] } else { [0xff; 3] }
        }
    }

    fn luma([r, g, b]: Rgb) -> f32 {
        0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)
    }

    /// `a` towards `b` by `t` (0 to 1).
    fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
        std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t).round() as u8)
    }

    fn theme() -> &'static Theme {
        static THEME: OnceLock<Theme> = OnceLock::new();
        // ALUNA's Christmas night, whatever the overlay's theme is.
        THEME.get_or_init(|| theme_of([0x0b1c33, 0x1e445c, 0x2f6680, 0xfff8ee, 0xbcd4e6, 0xff5a6b, 0x3ee08f, 0xffd35a]))
    }

    /// GDI's COLORREF.
    fn col([r, g, b]: Rgb) -> u32 {
        u32::from(r) | u32::from(g) << 8 | u32::from(b) << 16
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    /// Everything the window shows, at `dpi`. `ran`: how long it has been shown.
    ///
    /// # Safety
    /// `dc` is a device context the size of the client area.
    pub(super) unsafe fn draw(dc: HDC, client: &RECT, dpi: i32, is: &Now, over: Spot, ran: std::time::Duration) {
        let scaled = |v: i32| v * dpi / 96;
        let rect = |at: [i32; 4]| RECT { left: scaled(at[0]), top: scaled(at[1]), right: scaled(at[2]), bottom: scaled(at[3]) };
        let [_, step, count, why, then] = says(is, ran.as_secs());
        let (theme, right) = (theme(), SIZE_AT.0 - MARGIN);
        let percent = if is.begins { 100 } else { (is.part * 100.0) as i64 };
        // SAFETY: only the helpers above, on the caller's `dc`.
        unsafe {
            let write = |what: &str, at: [i32; 4], (size, bold): (i32, bool), colour: Rgb, format: u32| {
                text(dc, what, rect(at), (scaled(size), bold), colour, format)
            };
            fill(dc, client, theme.bg);
            SetBkMode(dc, TRANSPARENT as i32);
            // Candy cane along the top.
            for i in 0..(SIZE_AT.0 / 16 + 1) {
                fill(dc, &rect([i * 16, 0, i * 16 + 16, 8]), if i % 2 == 0 { theme.accent } else { theme.fg });
            }
            for i in 0..80 {
                let (x, top) = (i * 137 % SIZE_AT.0, 12 + i * 89 % 320);
                fill(dc, &rect([x, top, x + 2, top + 2]), theme.fg_muted);
            }
            // The wordmark, with its glow behind it.
            for (dx, dy) in [(-4, 0), (4, 0), (0, -4), (0, 4)] {
                write("A L U N A", [dx, 60 + dy, SIZE_AT.0 + dx, 200 + dy], (104, true), theme.accent, DT_CENTER);
            }
            write("A L U N A", [0, 60, SIZE_AT.0, 200], (104, true), theme.fg, DT_CENTER);
            gradient(dc, &rect([200, 208, SIZE_AT.0 - 200, 212]), rect([SIZE_AT.0 - 200, 0, 0, 0]).left, theme.stops());
            write(&format!("{percent}%"), [0, 232, SIZE_AT.0, 326], (72, true), theme.fg, DT_CENTER);
            // Progress as a string of lights.
            let stops = theme.stops();
            let step_x = (right - MARGIN) / 30;
            let lit = percent as i32 * 30 / 100;
            for i in 0..30 {
                let x = MARGIN + i * step_x;
                let light = rect([x + 3, 346, x + step_x - 3, 374]);
                let colour = if i < lit { mix(stops[0], stops[2], i as f32 / 29.0) } else { theme.surface_hover };
                rounded(dc, &light, (light.right - light.left) / 2, || fill(dc, &light, colour));
            }
            write(&step, [MARGIN, 400, right, 424], (16, false), theme.fg, DT_CENTER);
            write(&count, [MARGIN, 430, right, 454], (14, false), theme.accent, DT_CENTER);
            write(&why, [MARGIN, 468, right, 492], (13, false), theme.fg_muted, DT_CENTER);
            write(&then, [MARGIN, 494, right, 518], (13, false), theme.fg_muted, DT_CENTER);
            if !is.begins && !is.hastens {
                let corner = scaled(8);
                let ground = if over == Spot::Button { mix(theme.accent, theme.fg, 0.25) } else { theme.accent };
                rounded(dc, &rect(PLAY), corner, || fill(dc, &rect(PLAY), ground));
                write("Play now", PLAY, (14, true), theme.on_accent(), DT_CENTER);
                let ground = if over == Spot::Close { theme.border } else { theme.surface_hover };
                rounded(dc, &rect(QUIT), corner, || fill(dc, &rect(QUIT), ground));
                write("Quit", QUIT, (14, true), theme.fg, DT_CENTER);
            }
        }
    }

    /// # Safety
    /// `dc` is a device context to draw into.
    unsafe fn fill(dc: HDC, r: &RECT, colour: Rgb) {
        // SAFETY: the brush is made here, used while alive, and deleted.
        unsafe {
            let brush = CreateSolidBrush(col(colour));
            FillRect(dc, r, brush);
            DeleteObject(brush);
        }
    }

    /// The columns of `r` up to `to`, in the gradient that goes over all of `r`.
    ///
    /// # Safety
    /// `dc` is a device context to draw into.
    unsafe fn gradient(dc: HDC, r: &RECT, to: i32, stops: [Rgb; 3]) {
        for x in r.left..to {
            let t = (x - r.left) as f32 / (r.right - r.left - 1).max(1) as f32 * 2.0;
            let colour = if t < 1.0 { mix(stops[0], stops[1], t) } else { mix(stops[1], stops[2], t - 1.0) };
            // SAFETY: as the function's.
            unsafe { fill(dc, &RECT { left: x, right: x + 1, ..*r }, colour) };
        }
    }

    /// `draw` with its drawing cut to `r` with round corners.
    ///
    /// # Safety
    /// `dc` is a device context to draw into.
    unsafe fn rounded(dc: HDC, r: &RECT, radius: i32, draw: impl FnOnce()) {
        // SAFETY: the region is made, selected and deleted here.
        unsafe {
            let region = CreateRoundRectRgn(r.left, r.top, r.right + 1, r.bottom + 1, radius * 2, radius * 2);
            SelectClipRgn(dc, region);
            draw();
            SelectClipRgn(dc, std::ptr::null_mut());
            DeleteObject(region);
        }
    }

    /// # Safety
    /// `dc` is a device context to draw into.
    unsafe fn text(dc: HDC, what: &str, mut r: RECT, (size, bold): (i32, bool), colour: Rgb, format: u32) {
        // SAFETY: the texts have their ends and live through the calls; the font is selected out before it is deleted.
        unsafe {
            let font = CreateFontW(-size, 0, 0, 0, if bold { 600 } else { 400 }, 0, 0, 0, 1, 0, 0, 5, 0, wide(FACE).as_ptr());
            let old = SelectObject(dc, font);
            SetTextColor(dc, col(colour));
            DrawTextW(dc, wide(what).as_ptr(), -1, &mut r, format | DT_SINGLELINE | DT_NOPREFIX | DT_VCENTER | DT_END_ELLIPSIS);
            SelectObject(dc, old);
            DeleteObject(font);
        }
    }

    /// The ALUNA picture over the top of `to`.
    ///
    /// # Safety
    /// `dc` is a device context to draw into.
    #[allow(dead_code)]
    unsafe fn art(dc: HDC, to: RECT) {
        // SAFETY: the header describes exactly the bytes, which live for ever.
        unsafe {
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = 960;
            info.bmiHeader.biHeight = -540;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            SetStretchBltMode(dc, HALFTONE);
            StretchDIBits(dc, to.left, to.top, to.right - to.left, to.bottom - to.top, 0, 0, 960, 540, ART.as_ptr().cast(), &info, DIB_RGB_COLORS, SRCCOPY);
        }
    }
}

// ---- The window --------------------------------------------------------------------------------------------------------------------------

pub(super) fn em(window: HWND) -> f32 {
    /// The height of a panel's text at 96 dots an inch.
    const EM: f32 = 16.0;
    // SAFETY: a plain question.
    EM * unsafe { GetDpiForWindow(window) }.max(96) as f32 / 96.0
}

fn make() -> Option<HWND> {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (class, name) = (wide("aluna-waiting"), wide("ALUNA"));
    // SAFETY: plain creations, with texts that have an end; the window belongs to this thread.
    unsafe {
        let module = GetModuleHandleW(null());
        let of = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedure),
            hInstance: module,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: class.as_ptr(),
            ..std::mem::zeroed()
        };
        // (It may be there from the last time.)
        RegisterClassExW(&of);
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut screen: MONITORINFO = std::mem::zeroed();
        screen.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(monitor, &mut screen);
        let r = screen.rcWork;
        let (more, style) = (WS_EX_APPWINDOW, WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX);
        // (How large everything is shown is the screen's: the window is there first, and then as large as that makes it.)
        let window = CreateWindowExW(more, class.as_ptr(), name.as_ptr(), style, r.left, r.top, 1, 1, null_mut(), null_mut(), module, null());
        if window.is_null() {
            return None;
        }
        let dpi = dpi(window);
        let mut outer = RECT { left: 0, top: 0, right: SIZE_AT.0 * dpi / 96, bottom: SIZE_AT.1 * dpi / 96 };
        AdjustWindowRectExForDpi(&mut outer, style, 0, more, dpi as u32);
        let size = [outer.right - outer.left, outer.bottom - outer.top];
        let at = [(r.left + r.right - size[0]) / 2, (r.top + r.bottom - size[1]) / 2];
        SetWindowPos(window, null_mut(), at[0].max(r.left), at[1].max(r.top), size[0], size[1], SWP_NOZORDER | SWP_NOACTIVATE);
        WINDOW.store(window as isize, Release);
        crate::system::iconed(window);
        SetTimer(window, 1, 33, None);
        ShowWindow(window, SW_SHOW);
        SetForegroundWindow(window);
        Some(window)
    }
}

fn dpi(window: HWND) -> i32 {
    // SAFETY: a plain question.
    unsafe { GetDpiForWindow(window) }.max(96) as i32
}

/// Has it painted anew.
fn show(window: HWND) {
    STALE.store(false, Release);
    // SAFETY: a window of this thread.
    unsafe { InvalidateRect(window, null(), 0) };
}

/// Draws it off screen and copies it over, so nothing flickers.
fn repaint(window: HWND) {
    let is = now().0;
    let over = [Spot::None, Spot::Button, Spot::Close][usize::from(OVER.load(Acquire).min(2))];
    let ran = SINCE.lock().unwrap_or_else(PoisonError::into_inner).map_or(Duration::ZERO, |since| since.elapsed());
    // SAFETY: called while Windows asks to paint this window; what is made here is selected out and deleted here.
    unsafe {
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let dc = BeginPaint(window, &mut ps);
        let mut client: RECT = std::mem::zeroed();
        GetClientRect(window, &mut client);
        let mem = CreateCompatibleDC(dc);
        let bitmap = CreateCompatibleBitmap(dc, client.right, client.bottom);
        let old = SelectObject(mem, bitmap);
        art::draw(mem, &client, dpi(window), &is, over, ran);
        BitBlt(dc, 0, 0, client.right, client.bottom, mem, 0, 0, SRCCOPY);
        SelectObject(mem, old);
        DeleteObject(bitmap);
        DeleteDC(mem);
        EndPaint(window, &ps);
    }
}

/// Paints a page into a layered window of this thread.
pub(super) fn put(window: HWND, page: &Page, em: f32) {
    let painted = paint(page, em);
    let there = painted.and_then(|(size, texels)| {
        let mut canvas = Canvas::new(size.map(|n| n as usize))?;
        canvas.texels().copy_from_slice(&texels);
        Ok((size, canvas))
    });
    let Ok((size, canvas)) = there else { return };
    let size = SIZE { cx: size[0] as i32, cy: size[1] as i32 };
    let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
    // SAFETY: a window of this thread and a picture as large as is said.
    unsafe { UpdateLayeredWindow(window, null_mut(), null(), &size, canvas.dc(), &POINT { x: 0, y: 0 }, 0, &blend, ULW_ALPHA) };
}

/// The pointer is over something else.
fn over_is(window: HWND, spot: Spot) {
    if OVER.swap(spot as u8, Release) != spot as u8 {
        show(window);
    }
}

fn no_button() -> bool {
    let n = now().0;
    n.begins || n.hastens
}

fn wants(what: Wish) {
    WISH.store(what as u8, Release);
}

extern "system" fn procedure(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    const STILL_DOWN: isize = 1 << 30;
    let place = |lparam: LPARAM| POINT { x: i32::from(lparam as i16), y: i32::from((lparam >> 16) as i16) };
    let on = |at: POINT| spot([at.x * 96 / dpi(window), at.y * 96 / dpi(window)], no_button());
    match message {
        NEW => show(window),
        WM_ERASEBKGND => return 1,
        WM_PAINT => repaint(window),
        // (The light on the bar and the time go on while nothing else changes.)
        WM_TIMER => show(window),
        // SAFETY: this thread's window.
        GOES => _ = unsafe { DestroyWindow(window) },
        WM_DESTROY => {
            WINDOW.store(0, Release);
            // SAFETY: a plain call: this thread is done.
            unsafe { PostQuitMessage(0) };
        }
        WM_CLOSE => {
            wants(Wish::End);
            // (What is begun comes to its end first; nobody has to look at that.)
            // SAFETY: this thread's window.
            unsafe { ShowWindow(window, SW_HIDE) };
        }
        WM_MOUSEMOVE => {
            let mut leaves = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: window, dwHoverTime: 0 };
            // SAFETY: a plain request.
            unsafe { TrackMouseEvent(&mut leaves) };
            over_is(window, on(place(lparam)));
        }
        WM_MOUSELEAVE => over_is(window, Spot::None),
        WM_LBUTTONDOWN => DOWN.store(on(place(lparam)) as u8, Release),
        WM_LBUTTONUP => {
            let was = DOWN.swap(Spot::None as u8, Release);
            match on(place(lparam)) {
                Spot::Button if was == Spot::Button as u8 => wants(Wish::GoOn),
                // SAFETY: a message for this thread's window.
                Spot::Close if was == Spot::Close as u8 => _ = unsafe { PostMessageW(window, WM_CLOSE, 0, 0) },
                _ => {}
            }
        }
        WM_KEYDOWN if lparam & STILL_DOWN == 0 && [VK_RETURN, VK_SPACE].contains(&(wparam as u16)) && !no_button() => wants(Wish::GoOn),
        WM_DPICHANGED if lparam != 0 => {
            // SAFETY: Windows sends the place it proposes along.
            let r = unsafe { *(lparam as *const RECT) };
            // SAFETY: this thread's window.
            unsafe { SetWindowPos(window, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE) };
            show(window);
        }
        // SAFETY: as Windows gave them.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_how_far_it_is_and_how_long_it_takes() {
        let is = Now { part: 0.439, left: Some(Duration::from_secs(341)), begins: false, hastens: false, loads: false };
        let text = says(&is, 28).join("|");
        for part in ["43 %", "about 6 minutes left", "(0:28)"] {
            assert!(text.contains(part), "{part}: {text}");
        }
        assert!(says(&Now { begins: true, ..is }, 0).join("|").contains("is starting"));
        assert!(says(&Now { loads: true, ..is }, 0).join("|").contains("every start"));
        assert!(says(&Now { hastens: true, ..is }, 0).join("|").contains("cannot start without"));
    }

    #[test]
    fn embed_mode_writes_state_reads_actions_and_opens_no_window() {
        let dir = std::env::temp_dir().join(format!("aluna-wait-embed-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        write_embed(&dir, &Now { part: 0.42, left: Some(Duration::from_secs(120)), begins: false, hastens: false, loads: false }, true);
        let raw = std::fs::read_to_string(dir.join("state.json")).unwrap();
        assert!(raw.contains("\"phase\":\"waiting\"") && raw.contains("\"percent\":42") && raw.contains("\"canPlayNow\":true"), "{raw}");
        write_embed(&dir, &Now { part: 1.0, left: None, begins: true, hastens: false, loads: false }, true);
        let raw2 = std::fs::read_to_string(dir.join("state.json")).unwrap();
        assert!(raw2.contains("\"begins\":true") && raw2.contains("\"canPlayNow\":false"), "{raw2}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_can_press_the_buttons() {
        let middle = |[l, t, r, b]: [i32; 4]| [(l + r) / 2, (t + b) / 2];
        assert_eq!((spot(middle(PLAY), false), spot(middle(QUIT), false), spot([20, 20], false)), (Spot::Button, Spot::Close, Spot::None));
        assert_eq!(spot(middle(PLAY), true), Spot::None);
    }

    /// The window itself, as Windows has it: what is pressed on it is heard, and it goes when it is told to. 
    #[test]
    fn the_window_hears_what_is_pressed_and_goes_when_it_is_told_to() {
        assert!(open());
        let window = WINDOW.load(Acquire) as HWND;
        assert!(!window.is_null() && wish() == Wish::Wait);
        at(0.43, Some(Duration::from_secs(341)));
        let at_dpi = dpi(window);
        let middle = |[l, t, r, b]: [i32; 4]| ((((t + b) / 2 * at_dpi / 96) as isize) << 16) | (((l + r) / 2 * at_dpi / 96) as isize);
        // SAFETY: messages for a window of this process; they are answered before this goes on.
        let send = |message, wparam, lparam| unsafe { SendMessageW(window, message, wparam, lparam) };
        // Pressed beside the button and let go on it: that is nothing.
        send(WM_LBUTTONDOWN, 0, 0);
        send(WM_LBUTTONUP, 0, middle(PLAY));
        assert_eq!(wish(), Wish::Wait);
        send(WM_LBUTTONDOWN, 0, middle(PLAY));
        send(WM_LBUTTONUP, 0, middle(PLAY));
        assert_eq!(wish(), Wish::GoOn);
        wants(Wish::Wait);
        // A key that was down before the window came is not for it.
        send(WM_KEYDOWN, usize::from(VK_RETURN), 1 << 30);
        assert_eq!(wish(), Wish::Wait);
        send(WM_CLOSE, 0, 0);
        assert_eq!(wish(), Wish::End);
        // SAFETY: plain questions.
        let there = || unsafe { IsWindow(window) } != 0;
        assert!(there());
        begins();
        over();
        let began = Instant::now();
        while there() && began.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(!there() && WINDOW.load(Acquire) == 0);
        // (Nobody is there to hear it.)
        at(0.5, None);
        over();
    }
}
