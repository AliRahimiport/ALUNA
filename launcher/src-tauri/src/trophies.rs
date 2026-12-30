// Trophy progress from both engines' achievements.json. Adapted from tequila 0.8.1 (GPL-3.0-or-later).
use std::{collections::BTreeMap, path::PathBuf};

#[tauri::command]
pub(crate) fn list_trophies(data_dir: PathBuf) -> Vec<(u32, u8)> {
    let mut files = vec![data_dir.join("7952987A").join("achievements.json")];
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        files.push(PathBuf::from(local).join("ALUNA/native/data/7952987A/achievements.json"));
    }
    let mut all = BTreeMap::new();
    for text in files.iter().filter_map(|f| std::fs::read_to_string(f).ok()) {
        let Ok(root) = serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}')) else { continue };
        let Some(entries) = root.get("entries").and_then(|e| e.as_object()) else { continue };
        for (id, entry) in entries {
            if let (Ok(id), Some(percent)) = (id.parse::<u32>(), entry.get("percent").and_then(|p| p.as_u64())) {
                let kept = all.entry(id).or_insert(0u8);
                *kept = (*kept).max(percent.min(100) as u8);
            }
        }
    }
    all.into_iter().collect()
}
