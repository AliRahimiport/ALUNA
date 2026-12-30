//! Windows Developer Mode, as ALUNA Classic uses it: the driver's background recompiles go off.
//! Without it (or where the driver refuses) their threads stay on the last cores.
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;
use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};

#[path = "../../../../../../crates/larp-gpu/src/bgwork.rs"]
mod bgwork;

fn developer_mode() -> bool {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let key = wide(r"SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock");
    let name = wide("AllowDevelopmentWithoutDevLicense");
    let (mut data, mut bytes) = (0u32, 4u32);
    // SAFETY: NUL-terminated names and a 4-byte output buffer.
    let status = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), name.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&raw mut data).cast(), &mut bytes)
    };
    status == 0 && data == 1
}

pub(super) fn apply(device: &ID3D12Device) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if developer_mode() {
            let done = device.cast::<ID3D12Device6>().and_then(|device| {
                // SAFETY: a live device, no event and no output pointer.
                unsafe { device.SetBackgroundProcessingMode(D3D12_BACKGROUND_PROCESSING_MODE_DISABLE_BACKGROUND_WORK, D3D12_MEASUREMENTS_ACTION_KEEP_ALL, None, None) }
            });
            if done.is_ok() {
                tracing::info!("Developer Mode: the driver's background recompiles are off");
                return;
            }
        }
        bgwork::confine();
    });
}
