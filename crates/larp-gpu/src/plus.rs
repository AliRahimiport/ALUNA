//! ALUNA Series S+: the one switch of the improvements that only this profile
//! has. The launcher sets `LARP_ALUNA_PLUS=1` for it; every other profile runs
//! the engine as it was. Nothing here is part of a shader's or a pipeline's
//! identity, so changing profile translates nothing again.
//!
//! Each part can be turned off on its own to compare: `LARP_ALUNA_RAM=0`
//! (earlier trimming of the driver's shader cache, and translated shader code
//! let go again), `LARP_ALUNA_PRIORITY=0` (render threads' priority),
//! `LARP_ALUNA_ONE_MAKER=0` (one maker of a buffer's copy) and
//! `LARP_ALUNA_RESERVE=0` (card memory reservation).
//!
//! The reservation follows `cardmem/reserve.rs` and the one maker follows
//! `copyslab.rs` of VIctory Suspect 2.3.0 (GPL-3.0-or-later).

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Duration;

use windows::Win32::Graphics::Dxgi::*;

fn is_off(value: Option<&str>) -> bool {
    value.is_some_and(|v| {
        let v = v.trim();
        v == "0" || v.eq_ignore_ascii_case("off") || v.eq_ignore_ascii_case("false")
    })
}

/// Whether this run is Series S+.
pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_ALUNA_PLUS").is_ok_and(|v| v.trim() == "1"))
}

fn part(name: &str) -> bool {
    on() && !is_off(std::env::var(name).ok().as_deref())
}

/// Whether the driver's shader cache leaves the working set earlier.
pub fn ram() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| part("LARP_ALUNA_RAM"))
}

/// Whether the title's render phases run at a raised priority, unless
/// `LARP_RECORD_PRIORITY` says otherwise.
pub fn priority() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| part("LARP_ALUNA_PRIORITY"))
}

fn one_maker() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| part("LARP_ALUNA_ONE_MAKER"))
}

/// The copies being made now, as (address, bytes).
static MAKING: Mutex<Vec<(u64, u64)>> = Mutex::new(Vec::new());
static MADE: Condvar = Condvar::new();
/// The longest a thread waits for another's copy before it makes its own.
const MOST_WAIT: Duration = Duration::from_millis(200);

thread_local! {
    /// The turns this thread holds: one that makes a copy waits for none.
    static HELD: Cell<u32> = const { Cell::new(0) };
}

/// A turn at making a copy, given back when dropped.
pub(crate) struct Making(Option<(u64, u64)>);

impl Drop for Making {
    fn drop(&mut self) {
        let Some(key) = self.0.take() else { return };
        let mut making = MAKING.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(at) = making.iter().position(|k| *k == key) {
            making.swap_remove(at);
        }
        drop(making);
        HELD.set(HELD.get().saturating_sub(1));
        MADE.notify_all();
    }
}

pub(crate) enum Turn {
    /// Make the copy, holding this until it is stored.
    Make(Making),
    /// Another thread was making it: look in the table again.
    Again,
}

/// Recording threads that meet the same new buffer make one copy of it
/// between them, not one each with all but one thrown away.
pub(crate) fn turn(key: (u64, u64), may_wait: bool) -> Turn {
    turn_if(one_maker(), key, may_wait)
}

fn turn_if(on: bool, key: (u64, u64), may_wait: bool) -> Turn {
    if !on {
        return Turn::Make(Making(None));
    }
    let mut making = MAKING.lock().unwrap_or_else(|e| e.into_inner());
    if making.contains(&key) {
        if !may_wait || HELD.get() != 0 {
            return Turn::Make(Making(None));
        }
        drop(MADE.wait_timeout_while(making, MOST_WAIT, |m| m.contains(&key)));
        return Turn::Again;
    }
    making.push(key);
    HELD.set(HELD.get() + 1);
    Turn::Make(Making(Some(key)))
}

/// Cards of 3 to 12 GB: a larger one is rarely short.
fn reserve_amount(dedicated: u64, offered: u64, asked_budget: u64) -> u64 {
    if !((3u64 << 30)..=(25u64 << 29)).contains(&dedicated) {
        0
    } else if asked_budget == 0 {
        offered
    } else {
        offered.min(asked_budget)
    }
}

/// Tells Windows how much of the card's memory the game cannot do without,
/// so that other programs' memory is moved out first. A hint: it raises no
/// budget, and a refusal changes nothing.
pub(crate) fn reserve_card_memory(adapter: Option<&IDXGIAdapter3>) {
    if !part("LARP_ALUNA_RESERVE") {
        return;
    }
    let Some(adapter) = adapter else { return };
    let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
    // SAFETY: plain queries of a live adapter into our structure.
    let (desc, queried) = unsafe {
        (adapter.GetDesc1(), adapter.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut info))
    };
    let (Ok(desc), Ok(())) = (desc, queried) else { return };
    let bytes = reserve_amount(
        desc.DedicatedVideoMemory as u64,
        info.AvailableForReservation,
        crate::cardmem::asked(),
    );
    if bytes == 0 {
        return;
    }
    // SAFETY: a hint to the system about this process's own memory.
    match unsafe { adapter.SetVideoMemoryReservation(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, bytes) } {
        Ok(()) => tracing::info!(mb = bytes >> 20, "ALUNA Series S+: card memory reserved"),
        Err(error) => tracing::warn!(%error, "ALUNA Series S+: card memory not reserved"),
    }
}

/// Translated shader code made after the warmup is let go too, when RAM is
/// short: once a second from the host's sweep, a pass every two minutes at
/// most, on a thread of the lowest priority.
pub(crate) fn shed_tick() {
    static LAST_MS: AtomicU64 = AtomicU64::new(0);
    static RUNNING: AtomicBool = AtomicBool::new(false);
    if !ram() || crate::pipeline::making_now() != 0 || crate::pipeline::recovering_preloads() {
        return;
    }
    let now = crate::host::now_ms().max(1);
    // The first look only starts the clock.
    if LAST_MS.compare_exchange(0, now, Relaxed, Relaxed).is_ok() {
        return;
    }
    if now.saturating_sub(LAST_MS.load(Relaxed)) < 120_000
        || crate::pipeline::avail_memory_headroom().is_none_or(|(_, physical)| physical >= 4 << 30)
        || RUNNING.swap(true, Relaxed)
    {
        return;
    }
    LAST_MS.store(now, Relaxed);
    let started = std::thread::Builder::new().name("aluna-shed".into()).spawn(|| {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_LOWEST};
        // SAFETY: a plain call on our own thread.
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST) };
        crate::pipeline::shed_dxil();
        RUNNING.store(false, Relaxed);
    });
    if started.is_err() {
        RUNNING.store(false, Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_maker_does_not_wait_for_itself() {
        let key = (0xA1, 0x10);
        let Turn::Make(first) = turn_if(true, key, true) else { panic!("the first makes") };
        assert!(matches!(turn_if(true, key, true), Turn::Make(Making(None))));
        drop(first);
        assert!(matches!(turn_if(true, key, true), Turn::Make(Making(Some(_)))));
    }

    #[test]
    fn reservation_is_for_small_cards_and_within_the_asked_budget() {
        let gb = 1u64 << 30;
        assert_eq!(reserve_amount(8 * gb, 4 * gb, 0), 4 * gb);
        assert_eq!(reserve_amount(8 * gb, 4 * gb, 3 * gb), 3 * gb);
        assert_eq!(reserve_amount(24 * gb, 11 * gb, 0), 0);
    }
}
