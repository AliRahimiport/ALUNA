// ALUNA NATIVE: the second engine, started apart from the classic one.
static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[tauri::command]
pub(crate) async fn launch_native(app: tauri::AppHandle, state: tauri::State<'_, crate::Launcher>, config: crate::config::Config, native: Vec<(String, String, Option<String>)>) -> Result<(), String> {
    use std::sync::atomic::Ordering::SeqCst;
    use tauri::Emitter;
    if RUNNING.load(SeqCst) {
        return Err("ALUNA Native is already running.".into());
    }
    if state.runner.busy() {
        return Err("The classic engine is busy.".into());
    }
    let game_dir = config.paths.game_dir.clone();
    let data_dir = config.paths.data_dir.clone();
    let here = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = here.parent().ok_or("No program folder.")?.join("native-engine");
    let engine = root.join("aluna-native.exe");
    let game = game_dir.join("game_scarlett_master.exe");
    if !engine.is_file() {
        return Err(format!("Not found: {}", engine.display()));
    }
    if !game.is_file() {
        return Err(format!("Not found: {}", game.display()));
    }
    let home = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from).ok_or("No LOCALAPPDATA.")?.join("ALUNA").join("native");
    std::fs::create_dir_all(&home).map_err(|e| e.to_string())?;
    let log_path = home.join("launcher-start.log");
    let log = std::fs::File::create(&log_path).map_err(|e| e.to_string())?;
    // Classic keeps the chosen folder's root, the legacy engines `nort` and `legacy`, Native `native`.
    let cache = config.paths.cache_dir.join("native");
    let old_cache = home.join("cache-tq");
    if old_cache.is_dir() && !cache.exists() {
        // Moves on the same drive; across drives Native builds its shaders again.
        let _ = std::fs::create_dir_all(&config.paths.cache_dir);
        let _ = std::fs::rename(&old_cache, &cache);
    }
    std::fs::create_dir_all(&cache).map_err(|e| format!("{}: {e}", cache.display()))?;
    // Both engines use the same saves. One copy is kept from before Native first touches them.
    let backup = data_dir.with_file_name(format!("{}-before-native", data_dir.file_name().unwrap_or_default().to_string_lossy()));
    if data_dir.is_dir() && !backup.exists() {
        copy_tree(&data_dir, &backup).map_err(|e| format!("Save backup failed: {e}"))?;
    }
    // The Native settings screen has the last word, over the classic launcher's switches.
    // Written before the plan: the plan reads settings.ini to choose the MFG Unlocker and XeSS frame generation.
    // Native has its own settings file and launch options: nothing is read from or written to Classic's.
    let option = |name: &str| native.iter().find(|c| c.0 == name).map(|c| c.1.clone());
    let file_values: Vec<_> = native.iter().filter(|c| !c.0.starts_with('@')).cloned().collect();
    // The game reads its settings in the title's folder, not in the data folder itself.
    let player = data_dir.join("7952987A");
    std::fs::create_dir_all(&player).map_err(|e| e.to_string())?;
    let settings = player.join("settings-native.ini");
    // A choice put back to "default" leaves the file; what F10 set on its own stays.
    let written = home.join("launcher-keys.txt");
    let mut lines: Vec<String> = std::fs::read_to_string(&settings).unwrap_or_default().lines().map(str::to_owned).collect();
    let before = std::fs::read_to_string(&written).unwrap_or_default();
    lines.retain(|line| !line.split_once('=').is_some_and(|(k, _)| before.lines().any(|old| old == k.trim())));
    if settings.is_file() {
        std::fs::write(&settings, lines.join("\r\n")).map_err(|e| e.to_string())?;
    }
    apply_native(&settings, &file_values)?;
    std::fs::write(&written, file_values.iter().map(|c| c.0.as_str()).collect::<Vec<_>>().join("\n")).map_err(|e| e.to_string())?;
    // The plan looks for settings.ini in the data folder: show it a folder that holds Native's.
    let plan_dir = home.join("plan");
    std::fs::create_dir_all(plan_dir.join("7952987A")).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(plan_dir.join("7952987A").join("settings.ini"));
    if settings.is_file() {
        std::fs::copy(&settings, plan_dir.join("7952987A").join("settings.ini")).map_err(|e| e.to_string())?;
    }
    let mut own = config.clone();
    // Native's own choices, over what belongs to this PC (language, DLC, display, the MFG Unlocker's place).
    own.launch = crate::config::LaunchOptions::default().with_local_from(&config.launch);
    own.launch.use_mfg_unlocker = config.launch.use_mfg_unlocker;
    own.paths.data_dir = plan_dir.clone();
    if let Some(console) = option("@console") {
        own.launch.console = console;
    }
    own.launch.stream_budget = option("@stream_budget").and_then(|v| v.parse().ok());
    own.launch.card_budget = option("@card_budget").and_then(|v| v.parse().ok());
    own.launch.skip_intro = option("@skip_intro").is_none_or(|v| v != "off");
    let launch = own.launch.clone();
    let (classic, aluna) = crate::process::native_plan(own).map_err(|e| format!("{e:#}"))?;
    let game_log = home.join("aluna.log");
    let native_log = home.join("aluna-native.log");
    let _ = std::fs::remove_file(&native_log);
    let mut command = std::process::Command::new(&engine);
    // Switches left in the PC's environment must not reach the engine.
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy().to_ascii_uppercase();
        if ["LARP_", "TEQUILA_", "SUSPECT_NATIVE_", "HUSTLER_", "ALUNA_"].iter().any(|p| name.starts_with(p)) {
            command.env_remove(&key);
        }
    }
    // Every launch option of the launcher, as the classic engine would get it.
    for (key, value) in classic.get_envs() {
        // Native keeps its own cache, data and shaders.
        if ["LARP_CACHE_DIR", "LARP_DATA_DIR", "LARP_SHADER_REPLACE", "LARP_LOG_FILE"].iter().any(|own| key == *own) {
            continue;
        }
        if let Some(value) = value {
            command.env(key, value);
        }
    }
    command.current_dir(&root)
        .args(classic.get_args().map(|a| if a == plan_dir.as_os_str() { data_dir.as_os_str() } else { a }))
        .env("LARP_ENGINE", "native")
        .env("LARP_GAME_DIR", &game_dir)
        .env("LARP_DATA_DIR", &data_dir)
        .env("LARP_SETTINGS_FILE", &settings)
        .env("LARP_LOG_FILE", &game_log)
        .env("LARP_CACHE_DIR", &cache)
        .stdin(std::process::Stdio::null())
        .stdout(log.try_clone().map_err(|e| e.to_string())?)
        .stderr(log);
    // Native makes 4x at the most; a 6x saved by Classic would turn its XeSS frame generation off.
    let too_many = classic.get_envs().any(|(key, value)| key == "LARP_XESS_FG" && value.is_some_and(|v| v == "5" || v == "6"));
    if too_many {
        command.env("LARP_XESS_FG", "4");
    }
    copy_unlocker_settings(&aluna, &root);
    // DLSS and its frame generation need NVIDIA's files: take them from wherever this install has them.
    let beside = here.parent().ok_or("No program folder.")?;
    for (variable, folder, needed) in [("LARP_STREAMLINE_DIR", "streamline", "sl.interposer.dll"), ("LARP_DLSS_PATH", "dlss", "")] {
        let found = [root.as_path(), aluna.as_path(), beside]
            .into_iter()
            .map(|base| base.join(folder))
            .find(|at| if needed.is_empty() { at.is_dir() } else { at.join(needed).is_file() });
        if let Some(found) = found {
            command.env(variable, found);
        } else if variable == "LARP_STREAMLINE_DIR"
            && option("frame_generation").is_some_and(|v| v != "off")
            && option("frame_generator").is_none_or(|v| v == "dlss")
        {
            return Err("DLSS Frame Generation needs the streamline folder (sl.interposer.dll). Run scripts\\get-runtimes.ps1, then build again.".into());
        }
    }
    // Native reads these as variables too.
    command.env("LARP_CONSOLE", &launch.console);
    if let Some(mb) = launch.stream_budget {
        command.env("LARP_STREAM_BUDGET_MB", mb.to_string());
    }
    if let Some(mb) = launch.card_budget {
        command.env("LARP_CARD_BUDGET_MB", mb.to_string());
    }
    if launch.skip_intro {
        command.env("LARP_SKIP_INTRO", "on");
    }
    crate::process::default_mods(&mut command, &aluna);
    for (key, value, var) in &native {
        let Some(var) = var.as_deref().filter(|v| v.starts_with("LARP_")) else { continue };
        // Engine switches from the Native screen go as variables only.
        if key.starts_with('@') {
            command.env(var, value);
            continue;
        }
        // The size is read only from the environment; the rest from the file, so F10 can still change it.
        if key == "resolution" {
            command.env(var, value);
        } else {
            command.env_remove(var);
        }
    }
    let ultrawide = aluna.join("ultrawide").join("uw-options.ini");
    if ultrawide.is_file() && !root.join("ultrawide").join("uw-options.ini").exists() {
        std::fs::create_dir_all(root.join("ultrawide")).map_err(|e| e.to_string())?;
        std::fs::copy(&ultrawide, root.join("ultrawide").join("uw-options.ini")).map_err(|e| e.to_string())?;
    }
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    // A start that fails does so early: report it instead of staying silent.
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(250));
        // The engine would go on with its classic version by itself: stop it and say why.
        let said = std::fs::read_to_string(&log_path).unwrap_or_default();
        if let Some(why) = said.lines().find_map(|line| line.split_once("native: not used:")) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("Native engine not used:{}", why.1));
        }
        if let Ok(Some(status)) = child.try_wait() {
            if status.success() {
                let _ = app.emit("native-exit", ());
                return Ok(());
            }
            let text = std::fs::read_to_string(&log_path).unwrap_or_default();
            let mut tail: Vec<&str> = text.lines().rev().take(8).collect();
            tail.reverse();
            return Err(format!("{status}\n{}", tail.join("\n")));
        }
    }
    // Tell the screen when the game closes, so its animations resume.
    RUNNING.store(true, SeqCst);
    // Watch to the end: preparing the shaders takes minutes, and a failure after it must be said.
    std::thread::spawn(move || {
        let failed = loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let said = std::fs::read_to_string(&log_path).unwrap_or_default();
            if said.contains("native: not used:") {
                let _ = child.kill();
                let _ = child.wait();
                break Some("Native did not start.".to_owned());
            }
            match child.try_wait() {
                Ok(Some(status)) => break (!status.success()).then(|| status.to_string()),
                Ok(None) => {}
                Err(e) => break Some(e.to_string()),
            }
        };
        RUNNING.store(false, SeqCst);
        if let Some(why) = failed {
            let text = format!("{why}\n{}\n{}\n\nLogs: {}", tail(&log_path), tail(&native_log), home.display());
            let _ = app.emit("native-failed", text);
        }
        let _ = app.emit("native-exit", ());
    });
    Ok(())
}

/// The MFG Unlocker keeps its settings beside the program that loads it. Native's program is in its own folder:
/// give it those of Classic, where it has none yet.
fn copy_unlocker_settings(classic: &std::path::Path, native: &std::path::Path) {
    for folder in ["", "MFG-Unlocker"] {
        for name in ["RTX40MFG-UI.ini", "RTXMFG-Universal.json"] {
            let (from, to) = (classic.join(folder).join(name), native.join(folder).join(name));
            if from.is_file() && !to.exists() && std::fs::create_dir_all(native.join(folder)).is_ok() {
                let _ = std::fs::copy(&from, &to);
            }
        }
    }
}

/// Puts each chosen `key = value` into the engine's settings.ini; every other line stays.
fn apply_native(path: &std::path::Path, chosen: &[(String, String, Option<String>)]) -> Result<(), String> {
    if chosen.is_empty() {
        return Ok(());
    }
    let old = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut lines: Vec<String> = old
        .lines()
        .filter(|line| !line.split_once('=').is_some_and(|(k, _)| chosen.iter().any(|c| c.0 == k.trim())))
        .map(str::to_owned)
        .collect();
    for (key, value, _) in chosen {
        if key.chars().chain(value.chars()).any(char::is_control) {
            return Err(format!("Bad setting: {key}"));
        }
        lines.push(format!("{key} = {value}"));
    }
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, lines.join("\r\n") + "\r\n").map_err(|e| format!("{}: {e}", path.display()))
}

fn tail(file: &std::path::Path) -> String {
    let bytes = std::fs::read(file).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let mut last: Vec<&str> = text.lines().rev().take(12).collect();
    last.reverse();
    last.join("\n")
}

fn copy_tree(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let name = entry.file_name();
        if kind.is_dir() && name != "logs" {
            copy_tree(&entry.path(), &to.join(name))?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), to.join(name))?;
        }
    }
    Ok(())
}
