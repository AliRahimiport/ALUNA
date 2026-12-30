//! ALUNA colour presets and their F5 menu. One file for both engines. The grade
//! is applied by each engine's present shader to the scene, before the HUD.
#![allow(non_snake_case, clippy::upper_case_acronyms)]
use std::ffi::c_void;
use std::sync::{Once, atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}};

static OPEN: AtomicBool = AtomicBool::new(false);
static HELD: AtomicU32 = AtomicU32::new(0);
static LATCH: AtomicBool = AtomicBool::new(false);

pub fn is_open() -> bool {
    OPEN.load(Relaxed)
}

/// Picks a preset. The first, Default, is the game's own picture at full strength again.
fn pick(i: usize) {
    PICKED.store(i as u32, Relaxed);
    if i == 0 {
        STRENGTH.store(100, Relaxed);
        for (v, d) in TUNE.iter().zip(DEFAULTS) {
            v.store(d, Relaxed);
        }
    }
}

/// The player's own sliders: saturation, contrast, brightness, sharpness (percent).
static TUNE: [AtomicU32; 4] = [AtomicU32::new(100), AtomicU32::new(100), AtomicU32::new(100), AtomicU32::new(0)];
const DEFAULTS: [u32; 4] = [100, 100, 100, 0];
const LIMITS: [(u32, u32); 5] = [(0, 100), (0, 200), (50, 150), (50, 150), (0, 100)];
const NAMES: [&str; 5] = ["Preset strength", "Saturation", "Contrast", "Brightness", "Sharpness"];
/// The slider the arrows move: 0 is the preset's strength.
static FOCUS: AtomicU32 = AtomicU32::new(0);

fn slider(i: usize) -> &'static AtomicU32 {
    if i == 0 { &STRENGTH } else { &TUNE[i - 1] }
}
fn set(i: usize, v: i32) {
    let (lo, hi) = LIMITS[i];
    slider(i).store(v.clamp(lo as i32, hi as i32) as u32, Relaxed);
}
fn step(by: i32) {
    let i = FOCUS.load(Relaxed) as usize % 5;
    set(i, slider(i).load(Relaxed) as i32 + by);
}
/// For the scene shader's sharpen, 0 to 1.
pub fn sharpness() -> f32 {
    TUNE[3].load(Relaxed) as f32 / 100.0
}

/// The merged pad's buttons, once a poll, from either engine. True while the game must not see the pad:
/// the menu is open, or the buttons that closed it are still down.
pub fn pad(buttons: u32) -> bool {
    let new = buttons & !HELD.swap(buttons, Relaxed);
    if is_open() {
        LATCH.store(true, Relaxed);
        let (n, i) = (PRESETS.len(), PICKED.load(Relaxed) as usize);
        // D-pad, bumpers (column), X (Default); only F5 / Esc close
        if new & 0x40 != 0 { pick((i + n - 1) % n) }
        if new & 0x80 != 0 { pick((i + 1) % n) }
        if new & 0x400 != 0 { pick((i + n - ROWS) % n) }
        if new & 0x800 != 0 { pick((i + ROWS) % n) }
        if new & 0x100 != 0 { step(-5) }
        if new & 0x200 != 0 { step(5) }
        if new & 0x20 != 0 { FOCUS.store((FOCUS.load(Relaxed) + 1) % 5, Relaxed) }
        if new & 0x10 != 0 { pick(0) }
    }
    if buttons == 0 && !is_open() {
        LATCH.store(false, Relaxed);
    }
    is_open() || LATCH.load(Relaxed)
}

/// name, saturation, contrast, brightness, vignette, fade, shadow tint, light gain
type P = (&'static str, f32, f32, f32, f32, f32, [f32; 3], [f32; 3]);
const N: [f32; 3] = [0.0; 3];
const W: [f32; 3] = [1.0; 3];
const TEAL: [f32; 3] = [-0.03, 0.02, 0.05];
const BLUE: [f32; 3] = [-0.02, 0.0, 0.08];
const PURPLE: [f32; 3] = [0.04, -0.02, 0.08];
const BROWN: [f32; 3] = [0.05, 0.02, -0.02];
const GREEN: [f32; 3] = [-0.02, 0.04, -0.01];
const WARM: [f32; 3] = [1.08, 1.0, 0.90];
const COOL: [f32; 3] = [0.91, 1.0, 1.10];
const GOLD: [f32; 3] = [1.12, 1.03, 0.82];
const PINK: [f32; 3] = [1.10, 0.95, 1.06];

pub const PRESETS: [P; 48] = [
    ("Default", 1.0, 1.0, 1.0, 0.0, 0.0, N, W),
    ("Vivid", 1.30, 1.08, 1.0, 0.0, 0.0, N, W),
    ("Ultra Vivid", 1.55, 1.12, 1.0, 0.0, 0.0, N, W),
    ("Natural+", 1.10, 1.05, 1.02, 0.0, 0.0, N, W),
    ("Crisp", 1.08, 1.20, 1.0, 0.0, 0.0, N, W),
    ("Soft", 0.95, 0.90, 1.03, 0.0, 0.03, N, W),
    ("Bright Day", 1.12, 1.02, 1.12, 0.0, 0.0, N, W),
    ("Deep", 1.12, 1.18, 0.94, 0.25, 0.0, N, W),
    ("Black & White", 0.0, 1.08, 1.0, 0.0, 0.0, N, W),
    ("Noir", 0.0, 1.38, 0.95, 0.55, 0.0, N, W),
    ("Silver", 0.0, 0.95, 1.08, 0.0, 0.05, N, COOL),
    ("Sepia", 0.0, 1.05, 1.0, 0.30, 0.03, BROWN, GOLD),
    ("Old Photo", 0.25, 0.88, 1.0, 0.45, 0.09, BROWN, WARM),
    ("Selenium", 0.08, 1.18, 1.0, 0.2, 0.0, PURPLE, W),
    ("Teal & Orange", 1.18, 1.10, 1.0, 0.15, 0.0, TEAL, WARM),
    ("Blockbuster", 1.10, 1.22, 0.98, 0.3, 0.0, TEAL, GOLD),
    ("Cinema", 0.95, 1.14, 0.97, 0.35, 0.02, BLUE, WARM),
    ("Bleach Bypass", 0.45, 1.35, 1.02, 0.2, 0.0, N, W),
    ("Western", 0.85, 1.12, 1.02, 0.3, 0.02, BROWN, GOLD),
    ("Thriller", 0.75, 1.20, 0.92, 0.45, 0.0, GREEN, COOL),
    ("Matrix", 0.55, 1.20, 0.98, 0.3, 0.0, GREEN, [0.82, 1.15, 0.82]),
    ("Wasteland", 0.70, 1.15, 1.04, 0.3, 0.03, BROWN, [1.15, 1.0, 0.72]),
    ("Vintage 70s", 0.82, 0.94, 1.02, 0.25, 0.07, BROWN, GOLD),
    ("Retro 80s", 1.28, 1.05, 1.0, 0.2, 0.04, PURPLE, PINK),
    ("Polaroid", 0.90, 0.92, 1.06, 0.3, 0.08, TEAL, WARM),
    ("Film Fade", 0.85, 0.90, 1.0, 0.15, 0.11, BLUE, W),
    ("Warm", 1.05, 1.03, 1.0, 0.0, 0.0, N, WARM),
    ("Golden Hour", 1.18, 1.05, 1.03, 0.15, 0.0, BROWN, GOLD),
    ("Sunset", 1.22, 1.08, 1.0, 0.2, 0.0, PURPLE, [1.18, 0.96, 0.82]),
    ("Autumn", 1.12, 1.08, 1.0, 0.15, 0.0, BROWN, [1.14, 0.95, 0.80]),
    ("Desert", 0.95, 1.05, 1.07, 0.0, 0.02, BROWN, [1.10, 1.02, 0.86]),
    ("Miami", 1.35, 1.04, 1.04, 0.0, 0.0, TEAL, PINK),
    ("Cool", 1.02, 1.03, 1.0, 0.0, 0.0, N, COOL),
    ("Arctic", 0.78, 1.08, 1.08, 0.0, 0.03, BLUE, [0.90, 1.02, 1.14]),
    ("Winter", 0.68, 1.12, 1.03, 0.2, 0.02, BLUE, COOL),
    ("Moonlight", 0.60, 1.10, 0.90, 0.4, 0.0, BLUE, [0.82, 0.94, 1.18]),
    ("Midnight", 0.90, 1.22, 0.84, 0.5, 0.0, BLUE, COOL),
    ("Neon Night", 1.55, 1.18, 1.0, 0.25, 0.0, PURPLE, PINK),
    ("Cyberpunk", 1.40, 1.20, 0.98, 0.3, 0.0, BLUE, [1.14, 0.90, 1.18]),
    ("Vaporwave", 1.20, 0.95, 1.05, 0.1, 0.07, PURPLE, [1.08, 0.94, 1.15]),
    ("Emerald", 1.10, 1.10, 1.0, 0.25, 0.0, GREEN, [0.90, 1.10, 0.95]),
    ("Forest", 1.18, 1.10, 0.98, 0.2, 0.0, GREEN, [1.0, 1.08, 0.86]),
    ("Rose", 1.05, 0.98, 1.04, 0.1, 0.04, PURPLE, [1.12, 0.94, 1.0]),
    ("Dream", 1.20, 0.85, 1.08, 0.0, 0.08, PURPLE, PINK),
    ("Horror", 0.40, 1.30, 0.82, 0.7, 0.0, GREEN, COOL),
    ("Blood Moon", 0.75, 1.25, 0.92, 0.55, 0.0, BROWN, [1.25, 0.82, 0.78]),
    ("Comic", 1.50, 1.35, 1.02, 0.0, 0.0, N, W),
    ("Pastel", 0.80, 0.84, 1.10, 0.0, 0.10, N, PINK),
];

static PICKED: AtomicU32 = AtomicU32::new(0);
static STRENGTH: AtomicU32 = AtomicU32::new(100);

/// Shader values: (sat, contrast, brightness, vignette), (shadow, fade), (gain, on).
pub fn params() -> [f32; 12] {
    static START: Once = Once::new();
    START.call_once(|| {
        load();
        if !cfg!(test) {
            std::thread::spawn(menu);
        }
    });
    let i = PICKED.load(Relaxed) as usize % PRESETS.len();
    let k = STRENGTH.load(Relaxed) as f32 / 100.0;
    let (_, s, c, b, v, f, sh, g) = PRESETS[i];
    let m = |x: f32, base: f32| base + (x - base) * k;
    let own: [f32; 3] = std::array::from_fn(|n| TUNE[n].load(Relaxed) as f32 / 100.0);
    let tuned = TUNE.iter().zip(DEFAULTS).any(|(v, d)| v.load(Relaxed) != d);
    [m(s, 1.0) * own[0], m(c, 1.0) * own[1], m(b, 1.0) * own[2], v * k, sh[0] * k, sh[1] * k, sh[2] * k, f * k,
        m(g[0], 1.0), m(g[1], 1.0), m(g[2], 1.0), if (i == 0 || k == 0.0) && !tuned { 0.0 } else { 1.0 }]
}

fn file() -> Option<std::path::PathBuf> {
    Some(std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("ALUNA").join("fx.txt"))
}
fn load() {
    let Some(text) = file().and_then(|f| std::fs::read_to_string(f).ok()) else { return };
    let mut n = text.split_whitespace().filter_map(|w| w.parse::<u32>().ok());
    if let (Some(i), Some(k)) = (n.next(), n.next()) {
        PICKED.store(i.min(PRESETS.len() as u32 - 1), Relaxed);
        STRENGTH.store(k.min(100), Relaxed);
    }
    for i in 1..5 {
        if let Some(v) = n.next() {
            set(i, v.min(200) as i32);
        }
    }
}
fn save() {
    if let Some(f) = file() {
        let _ = f.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(f, format!("{} {} {}", PICKED.load(Relaxed), STRENGTH.load(Relaxed), TUNE.each_ref().map(|v| v.load(Relaxed).to_string()).join(" ")));
    }
}

type H = *mut c_void;
type Proc = unsafe extern "system" fn(H, u32, usize, isize) -> isize;
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RECT { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)]
struct CLASS { style: u32, proc: Proc, a: i32, b: i32, inst: H, icon: H, cursor: H, brush: H, menu: *const u16, name: *const u16 }
#[repr(C)]
struct MSG { hwnd: H, msg: u32, w: usize, l: isize, time: u32, x: i32, y: i32, pad: u32 }
#[repr(C)]
struct PAINT { dc: H, erase: i32, rc: RECT, a: i32, b: i32, reserved: [u8; 32] }

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(c: *const CLASS) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, owner: H, menu: H, inst: H, p: H) -> H;
    fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize;
    fn GetMessageW(m: *mut MSG, h: H, a: u32, b: u32) -> i32;
    fn DispatchMessageW(m: *const MSG) -> isize;
    fn SetTimer(h: H, id: usize, ms: u32, f: *const c_void) -> usize;
    fn GetAsyncKeyState(vk: i32) -> i16;
    fn GetForegroundWindow() -> H;
    fn SetForegroundWindow(h: H) -> i32;
    fn GetWindowThreadProcessId(h: H, pid: *mut u32) -> u32;
    fn GetWindowRect(h: H, r: *mut RECT) -> i32;
    fn SetWindowPos(h: H, after: isize, x: i32, y: i32, w: i32, height: i32, flags: u32) -> i32;
    fn ShowWindow(h: H, cmd: i32) -> i32;
    fn IsWindowVisible(h: H) -> i32;
    fn InvalidateRect(h: H, r: *const RECT, erase: i32) -> i32;
    fn BeginPaint(h: H, p: *mut PAINT) -> H;
    fn EndPaint(h: H, p: *const PAINT) -> i32;
    fn FillRect(dc: H, r: *const RECT, brush: H) -> i32;
    fn DrawTextW(dc: H, t: *const u16, n: i32, r: *mut RECT, f: u32) -> i32;
    fn LoadCursorW(inst: H, name: usize) -> H;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateSolidBrush(color: u32) -> H;
    fn CreateCompatibleDC(dc: H) -> H;
    fn CreateCompatibleBitmap(dc: H, w: i32, h: i32) -> H;
    fn SelectObject(dc: H, o: H) -> H;
    fn DeleteObject(o: H) -> i32;
    fn DeleteDC(dc: H) -> i32;
    fn BitBlt(to: H, x: i32, y: i32, w: i32, h: i32, from: H, sx: i32, sy: i32, rop: u32) -> i32;
    fn SetBkMode(dc: H, mode: i32) -> i32;
    fn SetTextColor(dc: H, color: u32) -> u32;
    fn CreatePen(style: i32, width: i32, color: u32) -> H;
    fn RoundRect(dc: H, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
    fn CreateFontW(h: i32, w: i32, e: i32, o: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, out: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> H;
}

const WIDTH: i32 = 1100;
const HEIGHT: i32 = 640;
const COLS: usize = 3;
const ROWS: usize = PRESETS.len() / COLS;

fn cell(i: usize) -> RECT {
    let (l, t) = (24 + (i / ROWS) as i32 * 244, 88 + (i % ROWS) as i32 * 32);
    RECT { l, t, r: l + 236, b: t + 28 }
}
/// The track of slider `i`, in the panel on the right.
fn track(i: usize) -> RECT {
    let t = 160 + i as i32 * 82;
    RECT { l: 788, t, r: 1054, b: t + 6 }
}
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
/// 0x00BBGGRR
fn rgb(r: f32, g: f32, b: f32) -> u32 {
    let c = |x: f32| (x.clamp(0.0, 1.0) * 255.0) as u32;
    c(r) | c(g) << 8 | c(b) << 16
}
unsafe fn fill(dc: H, r: RECT, color: u32) {
    unsafe {
        let brush = CreateSolidBrush(color);
        FillRect(dc, &r, brush);
        DeleteObject(brush);
    }
}
unsafe fn text(dc: H, mut r: RECT, s: &str, color: u32) {
    let s = wide(s);
    unsafe {
        SetTextColor(dc, color);
        // centred, one line
        DrawTextW(dc, s.as_ptr(), -1, &mut r, 0x25);
    }
}

/// A filled box with round corners and a one-pixel edge.
unsafe fn pill(dc: H, r: RECT, round: i32, color: u32, edge: u32) {
    unsafe {
        let brush = CreateSolidBrush(color);
        let pen = CreatePen(0, 1, edge);
        let (b, p) = (SelectObject(dc, brush), SelectObject(dc, pen));
        RoundRect(dc, r.l, r.t, r.r, r.b, round, round);
        SelectObject(dc, b);
        SelectObject(dc, p);
        DeleteObject(brush);
        DeleteObject(pen);
    }
}
unsafe fn words(dc: H, r: RECT, s: &str, size: i32, weight: i32, color: u32) {
    unsafe {
        let face = wide("Segoe UI");
        let font = CreateFontW(-size, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
        let old = SelectObject(dc, font);
        text(dc, r, s, color);
        SelectObject(dc, old);
        DeleteObject(font);
    }
}

unsafe fn paint(h: H) {
    unsafe {
        let mut p: PAINT = std::mem::zeroed();
        let screen = BeginPaint(h, &mut p);
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, WIDTH, HEIGHT);
        let old = SelectObject(dc, bitmap);
        SetBkMode(dc, 1);
        let (white, soft) = (0x00FF_FFFF, rgb(0.62, 0.60, 0.72));
        let (pink, edge) = (rgb(1.0, 0.25, 0.56), rgb(0.20, 0.17, 0.30));
        fill(dc, RECT { l: 0, t: 0, r: WIDTH, b: HEIGHT }, rgb(0.035, 0.028, 0.065));
        // Sunset line: orange to pink to violet.
        for x in (0..WIDTH).step_by(4) {
            let t = x as f32 / WIDTH as f32;
            fill(dc, RECT { l: x, t: 0, r: x + 4, b: 5 }, rgb(1.0 - 0.45 * t * t, 0.55 - 0.35 * t, 0.15 + 0.80 * t));
        }
        words(dc, RECT { l: 24, t: 12, r: 244, b: 74 }, "ALUNA", 52, 900, white);
        words(dc, RECT { l: 250, t: 30, r: 500, b: 62 }, "COLOR  STUDIO", 18, 600, pink);
        words(dc, RECT { l: 760, t: 30, r: 1076, b: 62 }, if EXTERNAL.lock().unwrap_or_else(|e| e.into_inner()).is_empty() { "Scene only · HUD untouched" } else { "Whole screen (HUD too)" }, 13, 400, soft);
        let picked = PICKED.load(Relaxed) as usize;
        for (i, preset) in PRESETS.iter().enumerate() {
            let r = cell(i);
            let on = i == picked;
            pill(dc, r, 10, if on { rgb(0.30, 0.08, 0.28) } else { rgb(0.075, 0.062, 0.13) }, if on { pink } else { edge });
            let (_, s, _, b, _, _, sh, g) = *preset;
            for (n, base) in [[0.90f32, 0.55, 0.25], [0.25, 0.55, 0.85]].iter().enumerate() {
                let c: [f32; 3] = std::array::from_fn(|k| base[k] * g[k] * b + sh[k]);
                let l = 0.21 * c[0] + 0.72 * c[1] + 0.07 * c[2];
                let c = c.map(|x| l + (x - l) * s);
                let x = r.l + 10 + n as i32 * 9;
                pill(dc, RECT { l: x, t: r.t + 8, r: x + 12, b: r.t + 20 }, 12, rgb(c[0], c[1], c[2]), rgb(c[0], c[1], c[2]));
            }
            words(dc, RECT { l: r.l + 28, ..r }, preset.0, 14, if on { 700 } else { 400 }, if on { white } else { rgb(0.82, 0.81, 0.90) });
        }
        pill(dc, RECT { l: 768, t: 88, r: 1076, b: 596 }, 22, rgb(0.065, 0.052, 0.115), edge);
        words(dc, RECT { l: 768, t: 100, r: 1076, b: 128 }, "FINE TUNE", 16, 700, white);
        let focus = FOCUS.load(Relaxed) as usize % 5;
        for i in 0..5 {
            let (r, (lo, hi)) = (track(i), LIMITS[i]);
            let v = slider(i).load(Relaxed);
            let x = r.l + (r.r - r.l) * (v - lo) as i32 / (hi - lo) as i32;
            let color = if i == focus { white } else { soft };
            words(dc, RECT { l: r.l, t: r.t - 30, r: r.l + 180, b: r.t - 8 }, NAMES[i], 15, if i == focus { 700 } else { 400 }, color);
            words(dc, RECT { l: r.r - 60, t: r.t - 30, r: r.r, b: r.t - 8 }, &format!("{v}%"), 15, 700, pink);
            pill(dc, r, 6, edge, edge);
            pill(dc, RECT { r: x.max(r.l + 6), ..r }, 6, pink, pink);
            let k = if i == focus { 10 } else { 7 };
            pill(dc, RECT { l: x - k, t: r.t + 3 - k, r: x + k, b: r.t + 3 + k }, 2 * k, white, pink);
        }
        words(dc, RECT { l: 0, t: 606, r: WIDTH, b: HEIGHT }, "↑↓ preset    Tab·Y slider    ←→ adjust    PgUp·LB / PgDn·RB column    Del·X reset all    F5·Esc close", 13, 400, soft);
        BitBlt(screen, 0, 0, WIDTH, HEIGHT, dc, 0, 0, 0x00CC_0020);
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        EndPaint(h, &p);
    }
}

// Engines that ALUNA has no source of (Legacy, NORT): the launcher grades the whole screen
// through Windows' magnification colour effect while their window is in front.
static EXTERNAL: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

pub fn external(exe: String) {
    *EXTERNAL.lock().unwrap_or_else(|e| e.into_inner()) = exe.to_ascii_lowercase();
    params();
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> H;
    fn GetProcAddress(module: H, name: *const u8) -> *const c_void;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> H;
    fn QueryFullProcessImageNameW(process: H, flags: u32, name: *mut u16, len: *mut u32) -> i32;
    fn CloseHandle(h: H) -> i32;
}

unsafe fn image_is(pid: u32, exe: &str) -> bool {
    unsafe {
        let process = OpenProcess(0x1000, 0, pid);
        if process.is_null() {
            return false;
        }
        let mut name = [0u16; 1024];
        let mut len = 1024u32;
        let ok = QueryFullProcessImageNameW(process, 0, name.as_mut_ptr(), &mut len);
        CloseHandle(process);
        ok != 0 && String::from_utf16_lossy(&name[..len as usize]).to_ascii_lowercase().ends_with(exe)
    }
}

/// The preset as a 5x5 colour matrix (row vector times matrix). No vignette.
fn matrix(p: [f32; 12]) -> [f32; 25] {
    let mut m = [0.0f32; 25];
    m[18] = 1.0;
    m[24] = 1.0;
    let [s, c, b, _, sh0, sh1, sh2, f, g0, g1, g2, on] = p;
    if on == 0.0 {
        (m[0], m[6], m[12]) = (1.0, 1.0, 1.0);
        return m;
    }
    let (lum, sh, g) = ([0.2126, 0.7152, 0.0722], [sh0, sh1, sh2], [g0, g1, g2]);
    for j in 0..3 {
        let mut offset = 0.0;
        for i in 0..3 {
            let a = lum[i] * (1.0 - s) + if i == j { s } else { 0.0 };
            m[i * 5 + j] = g[i] * b * (1.0 - sh[i]) * a * c * (1.0 - f);
            offset += sh[i] * a;
        }
        m[20 + j] = (offset * c + 0.5 * (1.0 - c)) * (1.0 - f) + f;
    }
    m
}

/// Only on the menu's thread: the effect belongs to the thread that began it.
unsafe fn screen_effect(want: [f32; 25], last: &mut [f32; 25]) {
    static SET: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    if want == *last {
        return;
    }
    let set = *SET.get_or_init(|| unsafe {
        let dll = LoadLibraryA(b"Magnification.dll\0".as_ptr());
        if dll.is_null() {
            return 0;
        }
        let init = GetProcAddress(dll, b"MagInitialize\0".as_ptr());
        let set = GetProcAddress(dll, b"MagSetFullscreenColorEffect\0".as_ptr());
        if init.is_null() || set.is_null() {
            return 0;
        }
        let init: unsafe extern "system" fn() -> i32 = std::mem::transmute(init);
        if init() == 0 { 0 } else { set as usize }
    });
    if set != 0 {
        let set: unsafe extern "system" fn(*const [f32; 25]) -> i32 = unsafe { std::mem::transmute(set as *const c_void) };
        unsafe { set(&want) };
    }
    *last = want;
}

static GAME: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

unsafe fn close(h: H) {
    OPEN.store(false, Relaxed);
    save();
    unsafe {
        ShowWindow(h, 0);
        SetForegroundWindow(GAME.load(Relaxed) as H);
    }
}

unsafe extern "system" fn proc(h: H, m: u32, w: usize, l: isize) -> isize {
    unsafe {
        let n = PRESETS.len();
        let picked = PICKED.load(Relaxed) as usize;
        match m {
            0x000F => paint(h),
            0x0010 => close(h),
            0x0100 => {
                match w {
                    0x26 => pick((picked + n - 1) % n),
                    0x28 => pick((picked + 1) % n),
                    0x21 => pick((picked + n - ROWS) % n),
                    0x22 => pick((picked + ROWS) % n),
                    0x25 => step(-5),
                    0x27 => step(5),
                    0x09 => FOCUS.store((FOCUS.load(Relaxed) + 1) % 5, Relaxed),
                    0x2E => pick(0),
                    0x1B | 0x0D => close(h),
                    _ => {}
                }
                InvalidateRect(h, std::ptr::null(), 0);
            }
            // Click, or move with the button held.
            0x0201 | 0x0200 if m == 0x0201 || w & 1 != 0 => {
                let (x, y) = ((l & 0xFFFF) as i16 as i32, (l >> 16 & 0xFFFF) as i16 as i32);
                if let Some(i) = (0..n).find(|&i| { let r = cell(i); m == 0x0201 && x >= r.l && x < r.r && y >= r.t && y < r.b }) {
                    pick(i);
                } else if let Some(i) = (0..5).find(|&i| { let r = track(i); x >= r.l - 14 && x <= r.r + 14 && (y - r.t - 3).abs() < 18 }) {
                    let (r, (lo, hi)) = (track(i), LIMITS[i]);
                    FOCUS.store(i as u32, Relaxed);
                    set(i, lo as i32 + (x - r.l) * (hi - lo) as i32 / (r.r - r.l));
                }
                InvalidateRect(h, std::ptr::null(), 0);
            }
            _ => return DefWindowProcW(h, m, w, l),
        }
        0
    }
}

/// The menu's own thread: a window over the game, so the game gets no keys while it is open.
fn menu() {
    let name = wide("AlunaColorStudio");
    // SAFETY: plain Win32 calls on this thread's own window, with live pointers.
    unsafe {
        let class = CLASS { style: 0, proc, a: 0, b: 0, inst: std::ptr::null_mut(), icon: std::ptr::null_mut(),
            cursor: LoadCursorW(std::ptr::null_mut(), 32512), brush: std::ptr::null_mut(), menu: std::ptr::null(), name: name.as_ptr() };
        RegisterClassW(&class);
        let null = std::ptr::null_mut();
        // topmost, tool window; popup
        let h = CreateWindowExW(0x88, name.as_ptr(), name.as_ptr(), 0x8000_0000, 0, 0, WIDTH, HEIGHT, null, null, null, null);
        if h.is_null() {
            return;
        }
        SetTimer(h, 1, 30, std::ptr::null());
        let mut held = false;
        let mut drawn = [0u32; 7];
        let mut msg: MSG = std::mem::zeroed();
        let mut applied = matrix([0.0; 12]);
        while GetMessageW(&mut msg, null, 0, 0) > 0 {
            if msg.msg != 0x0113 {
                DispatchMessageW(&msg);
                continue;
            }
            let down = GetAsyncKeyState(0x74) < 0;
            let front = GetForegroundWindow();
            let mut pid = 0;
            GetWindowThreadProcessId(front, &mut pid);
            let mut now = [PICKED.load(Relaxed), STRENGTH.load(Relaxed), FOCUS.load(Relaxed), 0, 0, 0, 0];
            for (to, v) in now[3..].iter_mut().zip(&TUNE) {
                *to = v.load(Relaxed);
            }
            if now != drawn {
                drawn = now;
                InvalidateRect(h, std::ptr::null(), 0);
            }
            let exe = EXTERNAL.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let in_game = !exe.is_empty() && image_is(pid, &exe);
            if !exe.is_empty() {
                let graded = in_game || IsWindowVisible(h) != 0;
                screen_effect(matrix(if graded { params() } else { [0.0; 12] }), &mut applied);
            }
            if down && !held && (pid == std::process::id() || in_game) {
                if IsWindowVisible(h) != 0 {
                    close(h);
                } else {
                    GAME.store(front as usize, Relaxed);
                    let mut r = RECT::default();
                    GetWindowRect(front, &mut r);
                    SetWindowPos(h, -1, (r.l + r.r - WIDTH) / 2, (r.t + r.b - HEIGHT) / 2, WIDTH, HEIGHT, 0x40);
                    SetForegroundWindow(h);
                    OPEN.store(true, Relaxed);
                    InvalidateRect(h, std::ptr::null(), 0);
                }
            }
            held = down;
        }
    }
}
