//! Confines the D3D12 runtime's background shader recompile threads
//! (`D3D Background Thread N`) to the last 2 logical cores in EcoQoS mode
//! when `SetBackgroundProcessingMode` is unavailable (non-Developer Mode PCs).
//!
//! Ported from SHADDER 12.0 `bgwork.rs`, itself from VCRR v0.5.1 (GPL-3.0-or-later).
//! Measured `-1.25 ms/frame` on 8-core / 16-thread CPUs without Developer Mode.

use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE, LocalFree};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, GetProcessAffinityMask, GetThreadDescription, OpenThread,
    SetThreadAffinityMask, SetThreadInformation, THREAD_POWER_THROTTLING_CURRENT_VERSION,
    THREAD_POWER_THROTTLING_EXECUTION_SPEED, THREAD_POWER_THROTTLING_STATE, THREAD_QUERY_LIMITED_INFORMATION,
    THREAD_SET_INFORMATION, ThreadPowerThrottling,
};

const NAME: &str = "D3D Background Thread";
const SHARE: u32 = 8;
const LEAST: u32 = 12;

fn cores(allowed: usize) -> Option<usize> {
    if allowed.count_ones() < LEAST {
        return None;
    }
    let mut left = allowed;
    while left.count_ones() > (allowed.count_ones() / SHARE).next_multiple_of(2).max(2) {
        left &= left - 1;
    }
    Some(left)
}

fn threads() -> Vec<u32> {
    let mut found = Vec::new();
    // SAFETY: snapshot opened and closed here; struct size populated.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return found;
        }
        let ours = GetCurrentProcessId();
        let mut entry = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..Default::default() };
        let mut more = Thread32First(snapshot, &mut entry);
        while more != 0 {
            if entry.th32OwnerProcessID == ours {
                found.push(entry.th32ThreadID);
            }
            more = Thread32Next(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
    }
    found
}

fn thread_name(thread: u32) -> String {
    // SAFETY: handle opened and closed here; LocalFree releases Win32-allocated wide string.
    unsafe {
        let handle = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, thread);
        if handle.is_null() {
            return String::new();
        }
        let mut raw: *mut u16 = std::ptr::null_mut();
        let ok = GetThreadDescription(handle, &mut raw) >= 0 && !raw.is_null();
        CloseHandle(handle);
        if !ok {
            return String::new();
        }
        let mut len = 0usize;
        while *raw.add(len) != 0 {
            len += 1;
        }
        let name = String::from_utf16_lossy(std::slice::from_raw_parts(raw, len));
        LocalFree(raw.cast());
        name
    }
}

fn settle(thread: u32, mask: usize) -> bool {
    let state = THREAD_POWER_THROTTLING_STATE {
        Version: THREAD_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: THREAD_POWER_THROTTLING_EXECUTION_SPEED,
        StateMask: THREAD_POWER_THROTTLING_EXECUTION_SPEED,
    };
    // SAFETY: handle opened and closed here; `state` outlives the call.
    unsafe {
        let handle = OpenThread(THREAD_QUERY_LIMITED_INFORMATION | THREAD_SET_INFORMATION, 0, thread);
        if handle.is_null() {
            return false;
        }
        let moved = SetThreadAffinityMask(handle, mask) != 0;
        let slowed =
            SetThreadInformation(handle, ThreadPowerThrottling, (&raw const state).cast(), size_of_val(&state) as u32) != 0;
        CloseHandle(handle);
        moved && slowed
    }
}

pub(crate) fn confine() {
    let (mut allowed, mut system) = (0usize, 0usize);
    // SAFETY: plain query on this process.
    if unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut allowed, &mut system) } == 0 {
        return;
    }
    let Some(mask) = cores(allowed) else { return };
    let watch = move || {
        let mut seen = std::collections::HashSet::new();
        let mut settled = 0usize;
        for round in 0u32.. {
            std::thread::sleep(std::time::Duration::from_secs(if round < 24 { 5 } else { 30 }));
            let now = threads();
            seen.retain(|t| now.contains(t));
            let before = settled;
            for thread in now {
                if seen.contains(&thread) {
                    continue;
                }
                let name = thread_name(thread);
                if name.is_empty() && round < 24 {
                    continue;
                }
                seen.insert(thread);
                if name.starts_with(NAME) && settle(thread, mask) {
                    settled += 1;
                }
            }
            if settled != before {
                tracing::info!(
                    threads = settled,
                    mask = format_args!("{mask:#x}"),
                    "driver background work: confined to last cores + EcoQoS"
                );
            }
        }
    };
    if let Err(error) = std::thread::Builder::new().name("aluna-bg-work".into()).spawn(watch) {
        tracing::warn!(%error, "driver background work: could not spawn watcher thread");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_cores_are_left_and_small_machines_keep_all() {
        assert_eq!(cores(0xFFFF), Some(0xC000));
        assert_eq!(cores(0xFFF), Some(0xC00));
        assert_eq!(cores(0xFF_FFFF), Some(0xF0_0000));
        assert_eq!(cores(0xFF), None);
        assert_eq!(cores(0), None);
    }
}
