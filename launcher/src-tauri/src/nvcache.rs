// ALUNA: deletes the NVIDIA driver's shader caches. Files in use are skipped.
use std::path::Path;

fn clear(dir: &Path, freed: &mut u64, skipped: &mut u64) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        let path = entry.path();
        if kind.is_dir() {
            clear(&path, freed, skipped);
            let _ = std::fs::remove_dir(&path);
        } else if kind.is_file() {
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            match std::fs::remove_file(&path) {
                Ok(()) => *freed += size,
                Err(_) => *skipped += 1,
            }
        }
    }
}

#[tauri::command]
pub(crate) async fn clear_nvidia_cache(state: tauri::State<'_, crate::Launcher>) -> Result<(u64, u64), String> {
    if state.runner.busy() {
        return Err("Close the game first.".into());
    }
    let (mut freed, mut skipped) = (0, 0);
    for (var, folder) in [
        ("LOCALAPPDATA", r"NVIDIA\DXCache"),
        ("LOCALAPPDATA", r"NVIDIA\GLCache"),
        ("USERPROFILE", r"AppData\LocalLow\NVIDIA\PerDriverVersion\DXCache"),
        ("USERPROFILE", r"AppData\LocalLow\NVIDIA\PerDriverVersion\GLCache"),
        ("APPDATA", r"NVIDIA\ComputeCache"),
        ("PROGRAMDATA", r"NVIDIA Corporation\NV_Cache"),
    ] {
        if let Some(root) = std::env::var_os(var) {
            clear(&Path::new(&root).join(folder), &mut freed, &mut skipped);
        }
    }
    Ok((freed, skipped))
}
