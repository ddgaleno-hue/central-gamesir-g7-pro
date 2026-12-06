mod config;
mod dock_protocol;
mod firmware;
mod hardware;
mod jl_flasher;
mod nexus_bridge;
mod vault_ops;

use config::{AppConfig, DockBatteryStages};
use dock_protocol::{apply_dock_colors_live_usb_gip, build_patched_ufw_with_dock_colors};
use firmware::{
    all_profiles, check_inventory, extract_8k_archive_if_present, inspect_or_extract_msix_pkg,
    sha256_file, verified_local_tool, verify_g7pair, EditionInventory, EditionProfile,
    G7PairStatus, MsixExtractResult,
};
use hardware::{
    active_profiler_env_vars, close_conflicting_processes, conflicting_processes,
    developer_mode_enabled, measure_gamepad_polling_rate, read_first_gamepad, run_elevated,
    running_process_names_lower, scan_usb_candidates, set_rumble, smart_app_control_state,
    spawn_dynamic_recoil_loop, usbipd_exe_path, GamepadSnapshot, PollingBenchmarkResult,
    SmartAppControl, UsbCandidate,
};
use jl_flasher::{
    export_dock_lighting_manifest, extract_ufws_any_source, flash_ufw_native,
    inspect_native_engine, FlashProgressEvent, NativeEngineStatus,
};
use nexus_bridge::{
    ensure_unlocked_manifest, inspect_unlocked_nexus, register_and_launch_unlocked_nexus,
    UnlockedNexusStatus,
};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager, State};
use vault_ops::{
    create_safety_backup, download_and_unpack_official_package, list_safety_backups,
    prepare_dongle_guided_native, restore_safety_backup, BackupEntry, DownloadProgressEvent,
};

pub struct SharedState {
    pub config: Mutex<AppConfig>,
    pub recoil_active: Arc<AtomicBool>,
    pub active_game: Mutex<Option<String>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameWatcherEvent {
    pub game_label: String,
    pub profile_slot: String,
    pub dock_stages: DockBatteryStages,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppView {
    pub app_version: &'static str,
    pub config: AppConfig,
    pub developer_mode: bool,
    pub smart_app_control: SmartAppControl,
    pub profiler_vars: Vec<String>,
    pub usbipd_installed: bool,
    pub g7pair: G7PairStatus,
    pub unlocked_nexus: UnlockedNexusStatus,
    pub native_engine: NativeEngineStatus,
    pub devices: Vec<UsbCandidate>,
    pub conflicts: Vec<String>,
    pub inventory: Vec<EditionInventory>,
    pub profiles: Vec<EditionProfile>,
    pub backups: Vec<BackupEntry>,
    pub active_game: Option<String>,
    pub recoil_active: bool,
}

fn build_view(shared: &SharedState) -> AppView {
    let cfg = shared.config.lock().unwrap().clone();
    let native_engine = inspect_native_engine(&cfg.firmware_dir, &cfg.jl_dll_path);
    let unlocked_nexus = inspect_unlocked_nexus(&cfg.nexus_app_dir);
    let active_game = shared.active_game.lock().unwrap().clone();
    AppView {
        app_version: env!("CARGO_PKG_VERSION"),
        developer_mode: developer_mode_enabled(),
        smart_app_control: smart_app_control_state(),
        profiler_vars: active_profiler_env_vars(),
        usbipd_installed: usbipd_exe_path().is_file(),
        g7pair: verify_g7pair(&cfg.g7pair_dir),
        unlocked_nexus,
        native_engine,
        devices: scan_usb_candidates(),
        conflicts: conflicting_processes(),
        inventory: check_inventory(&cfg.firmware_dir),
        profiles: all_profiles(),
        backups: list_safety_backups(),
        active_game,
        recoil_active: shared.recoil_active.load(Ordering::SeqCst),
        config: cfg,
    }
}

#[tauri::command]
fn get_state(shared: State<'_, Arc<SharedState>>) -> AppView {
    build_view(&shared)
}

#[tauri::command]
fn poll_gamepad(shared: State<'_, Arc<SharedState>>) -> (GamepadSnapshot, bool) {
    (
        read_first_gamepad(),
        shared.recoil_active.load(Ordering::SeqCst),
    )
}

#[tauri::command]
async fn benchmark_polling_rate(duration_ms: u64) -> Result<PollingBenchmarkResult, String> {
    tauri::async_runtime::spawn_blocking(move || measure_gamepad_polling_rate(duration_ms))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn toggle_recoil_test(shared: State<'_, Arc<SharedState>>) -> Result<bool, String> {
    if shared.recoil_active.load(Ordering::SeqCst) {
        shared.recoil_active.store(false, Ordering::SeqCst);
        for slot in 0..4 {
            set_rumble(slot, 0, 0);
        }
        Ok(false)
    } else {
        spawn_dynamic_recoil_loop(shared.recoil_active.clone())?;
        Ok(true)
    }
}

#[tauri::command]
fn close_conflicts_safe(shared: State<'_, Arc<SharedState>>) -> Result<(AppView, String), String> {
    let closed = close_conflicting_processes()?;
    let msg = if closed.is_empty() {
        "Nenhum processo conflitante precisou ser encerrado.".to_string()
    } else {
        format!(
            "✓ {} processo(s) conflitante(s) encerrado(s) com segurança: {}!",
            closed.len(),
            closed.join(", ")
        )
    };
    Ok((build_view(&shared), msg))
}

#[tauri::command]
fn create_manual_backup(
    label: String,
    shared: State<'_, Arc<SharedState>>,
) -> Result<(AppView, String), String> {
    let cfg = shared.config.lock().unwrap().clone();
    let title = if label.trim().is_empty() {
        format!("Ponto Manual · {}", cfg.selected_edition)
    } else {
        label
    };
    let bkp = create_safety_backup(&title, None, &cfg)?;
    Ok((
        build_view(&shared),
        format!("✓ Backup '{}' salvo no Cofre!", bkp.label),
    ))
}

#[tauri::command]
fn restore_backup_snapshot(
    backup_id: String,
    shared: State<'_, Arc<SharedState>>,
) -> Result<(AppView, String), String> {
    let msg = {
        let mut cfg = shared.config.lock().unwrap();
        restore_safety_backup(&backup_id, &mut cfg)?
    };
    Ok((build_view(&shared), msg))
}

#[tauri::command]
fn save_automation_prefs(
    minimize_to_tray: bool,
    gamepad_nav_enabled: bool,
    game_watcher_enabled: bool,
    shared: State<'_, Arc<SharedState>>,
) -> Result<AppView, String> {
    {
        let mut cfg = shared.config.lock().unwrap();
        cfg.minimize_to_tray = minimize_to_tray;
        cfg.gamepad_nav_enabled = gamepad_nav_enabled;
        cfg.game_watcher_enabled = game_watcher_enabled;
        cfg.save()?;
    }
    Ok(build_view(&shared))
}

#[tauri::command]
fn add_game_rule(
    exe_name: String,
    label: String,
    profile_slot: String,
    shared: State<'_, Arc<SharedState>>,
) -> Result<(AppView, String), String> {
    let clean_exe = exe_name.trim().to_string();
    if clean_exe.is_empty() {
        return Err("Informe o nome do executável do jogo (ex: eldenring.exe).".into());
    }
    let clean_label = if label.trim().is_empty() {
        clean_exe.trim_end_matches(".exe").to_string()
    } else {
        label.trim().to_string()
    };
    {
        let mut cfg = shared.config.lock().unwrap();
        let stages = cfg.dock_stages.clone();
        cfg.game_rules
            .retain(|r| !r.exe_name.eq_ignore_ascii_case(&clean_exe));
        cfg.game_rules.push(config::GameAutoRule {
            exe_name: clean_exe.clone(),
            label: clean_label.clone(),
            profile_slot,
            dock_stages: stages,
        });
        cfg.save()?;
    }
    Ok((
        build_view(&shared),
        format!("✓ Regra automática criada para {} com as cores atuais da Doca!", clean_label),
    ))
}

#[tauri::command]
fn remove_game_rule(
    exe_name: String,
    shared: State<'_, Arc<SharedState>>,
) -> Result<AppView, String> {
    {
        let mut cfg = shared.config.lock().unwrap();
        cfg.game_rules
            .retain(|r| !r.exe_name.eq_ignore_ascii_case(&exe_name));
        cfg.save()?;
    }
    Ok(build_view(&shared))
}

#[tauri::command]
fn hide_to_tray(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("main") {
        win.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn save_prefs(
    selected_edition: String,
    selected_theme: String,
    dock_rgb: String,
    shared: State<'_, Arc<SharedState>>,
) -> Result<AppView, String> {
    {
        let mut cfg = shared.config.lock().unwrap();
        cfg.selected_edition = selected_edition;
        cfg.selected_theme = selected_theme;
        cfg.dock_rgb = dock_rgb.clone();
        cfg.dock_stages.s4_full = dock_rgb;
        cfg.dock_stages.sanitize();
        cfg.save()?;
    }
    Ok(build_view(&shared))
}

#[tauri::command]
fn save_dock_stages(
    mut stages: DockBatteryStages,
    shared: State<'_, Arc<SharedState>>,
) -> Result<(AppView, String), String> {
    stages.sanitize();
    let manifest_path = {
        let mut cfg = shared.config.lock().unwrap();
        if stages.s4_full != "ORIGINAL" {
            cfg.dock_rgb = stages.s4_full.clone();
        }
        cfg.dock_stages = stages.clone();
        cfg.save()?;
        export_dock_lighting_manifest(
            &cfg.firmware_dir,
            &cfg.selected_edition,
            &cfg.selected_theme,
            &cfg.dock_stages,
        )?
    };

    Ok((
        build_view(&shared),
        format!("✓ Perfil salvo em {}", manifest_path.display()),
    ))
}

#[tauri::command]
fn apply_dock_live_gip(
    mut stages: DockBatteryStages,
    shared: State<'_, Arc<SharedState>>,
) -> Result<(AppView, String), String> {
    stages.sanitize();
    {
        let mut cfg = shared.config.lock().unwrap();
        if stages.s4_full != "ORIGINAL" {
            cfg.dock_rgb = stages.s4_full.clone();
        }
        cfg.dock_stages = stages.clone();
        cfg.save()?;
        let _ = export_dock_lighting_manifest(
            &cfg.firmware_dir,
            &cfg.selected_edition,
            &cfg.selected_theme,
            &cfg.dock_stages,
        );
    }
    let msg = apply_dock_colors_live_usb_gip(&stages)?;
    Ok((build_view(&shared), msg))
}

#[tauri::command]
fn patch_ufw_dock_colors(
    ufw_path: String,
    mut stages: DockBatteryStages,
    shared: State<'_, Arc<SharedState>>,
) -> Result<(AppView, String, String), String> {
    stages.sanitize();
    let (fw_dir, cfg_snap) = {
        let mut cfg = shared.config.lock().unwrap();
        if stages.s4_full != "ORIGINAL" {
            cfg.dock_rgb = stages.s4_full.clone();
        }
        cfg.dock_stages = stages.clone();
        cfg.save()?;
        (cfg.firmware_dir.clone(), cfg.clone())
    };

    // Cofre Automático Pré-Patch (v6.3)
    let src_path = Path::new(&ufw_path);
    let _ = create_safety_backup("Auto-Backup Pré-Patch .UFW", Some(src_path), &cfg_snap);

    let out_file = build_patched_ufw_with_dock_colors(src_path, &fw_dir, &stages)?;
    let out_str = out_file.to_string_lossy().into_owned();
    let msg = format!(
        "✓ Backup criado + Container .UFW permanente gerado com CRCs JieLi recalculados: {}",
        out_file.file_name().unwrap_or_default().to_string_lossy()
    );
    Ok((build_view(&shared), out_str, msg))
}

#[tauri::command]
fn download_official_package(
    edition: String,
    app: tauri::AppHandle,
    shared: State<'_, Arc<SharedState>>,
) -> Result<String, String> {
    let fw_dir = shared.config.lock().unwrap().firmware_dir.clone();
    let ed_clone = edition.clone();
    std::thread::spawn(move || {
        if let Err(err) = download_and_unpack_official_package(app.clone(), ed_clone.clone(), fw_dir)
        {
            let _ = app.emit(
                "download-progress",
                DownloadProgressEvent {
                    edition: ed_clone,
                    percent: 0,
                    message: err.clone(),
                    done: true,
                    error: Some(err),
                },
            );
        }
    });
    Ok(format!(
        "Download oficial de {edition} iniciado em segundo plano!"
    ))
}

#[tauri::command]
fn prepare_dongle_native(shared: State<'_, Arc<SharedState>>) -> Result<String, String> {
    let g7dir = shared.config.lock().unwrap().g7pair_dir.clone();
    prepare_dongle_guided_native(&g7dir)
}

#[tauri::command]
fn set_firmware_dir(path: String, shared: State<'_, Arc<SharedState>>) -> Result<AppView, String> {
    let p = PathBuf::from(&path);
    std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
    {
        let mut cfg = shared.config.lock().unwrap();
        if cfg.jl_dll_path.is_none() {
            let candidate = p.join("JL_Upgrade_Gip.dll");
            if candidate.is_file() {
                cfg.jl_dll_path = Some(candidate);
            }
        }
        if cfg.nexus_app_dir.is_none() {
            let base = AppConfig::exe_base_dir();
            cfg.nexus_app_dir = AppConfig::discover_nexus_app_dir(&base, &p);
        }
        cfg.firmware_dir = p;
        cfg.save()?;
    }
    Ok(build_view(&shared))
}

#[tauri::command]
fn set_jl_dll_path(path: String, shared: State<'_, Arc<SharedState>>) -> Result<AppView, String> {
    let p = PathBuf::from(&path);
    if !p.is_file() {
        return Err("Selecione um arquivo JL_Upgrade_Gip.dll válido.".into());
    }
    {
        let mut cfg = shared.config.lock().unwrap();
        cfg.jl_dll_path = Some(p);
        cfg.save()?;
    }
    Ok(build_view(&shared))
}

#[tauri::command]
fn set_g7pair_dir(path: String, shared: State<'_, Arc<SharedState>>) -> Result<AppView, String> {
    let p = PathBuf::from(&path);
    if !p.join("G7Pair.exe").is_file() {
        return Err("A pasta selecionada não contém o G7Pair.exe.".into());
    }
    {
        let mut cfg = shared.config.lock().unwrap();
        cfg.g7pair_dir = Some(p);
        cfg.save()?;
    }
    Ok(build_view(&shared))
}

#[tauri::command]
fn set_nexus_app_dir(
    path: String,
    shared: State<'_, Arc<SharedState>>,
) -> Result<(AppView, String), String> {
    let raw_p = PathBuf::from(&path);
    let resolved = if raw_p.is_file() && raw_p.ends_with("AppxManifest.xml") {
        raw_p.parent().unwrap_or(Path::new(".")).to_path_buf()
    } else if raw_p.join("AppxManifest.xml").is_file() {
        raw_p
    } else if raw_p.join("app\\AppxManifest.xml").is_file() {
        raw_p.join("app")
    } else {
        return Err(
            "A pasta selecionada não contém AppxManifest.xml (nem subpasta app\\AppxManifest.xml)."
                .into(),
        );
    };

    ensure_unlocked_manifest(&resolved)?;

    {
        let mut cfg = shared.config.lock().unwrap();
        if cfg.jl_dll_path.is_none() {
            for rel in ["JL_Upgrade_Gip.dll", "FirmwarePackages\\JL_Upgrade_Gip.dll"] {
                let c = resolved.join(rel);
                if c.is_file() {
                    cfg.jl_dll_path = Some(c);
                    break;
                }
            }
        }
        if cfg.g7pair_dir.is_none() {
            if let Some(parent) = resolved.parent() {
                let gp = parent.join("g7pair");
                if gp.join("G7Pair.exe").is_file() {
                    cfg.g7pair_dir = Some(gp);
                }
            }
        }
        cfg.nexus_app_dir = Some(resolved);
        cfg.save()?;
    }

    let view = build_view(&shared);
    let ver = view
        .unlocked_nexus
        .version
        .clone()
        .unwrap_or_else(|| "Portátil".into());
    Ok((
        view,
        format!(
            "✓ GameSir Nexus Modificado ({ver}) vinculado e preparado para liberar atualizações!"
        ),
    ))
}

#[tauri::command]
fn launch_unlocked_nexus(shared: State<'_, Arc<SharedState>>) -> Result<String, String> {
    let dir = shared
        .config
        .lock()
        .unwrap()
        .nexus_app_dir
        .clone()
        .ok_or_else(|| {
            "Pasta do GameSir Nexus Modificado ainda não vinculada! Na aba Firmwares (Biblioteca), clique em 'Vincular Pasta'."
                .to_string()
        })?;

    register_and_launch_unlocked_nexus(&dir)
}

#[tauri::command]
fn extract_ufws_from_source(
    source_path: String,
    shared: State<'_, Arc<SharedState>>,
) -> Result<(AppView, String), String> {
    let fw_dir = shared.config.lock().unwrap().firmware_dir.clone();
    let out_dir = fw_dir.join("UFW_Oficiais");
    let files = extract_ufws_any_source(Path::new(&source_path), &out_dir)?;

    if let Some(src_parent) = Path::new(&source_path).parent() {
        for rel in ["JL_Upgrade_Gip.dll", "FirmwarePackages\\JL_Upgrade_Gip.dll"] {
            let cand = src_parent.join(rel);
            if cand.is_file() {
                let dest_dll = fw_dir.join("JL_Upgrade_Gip.dll");
                let _ = std::fs::copy(&cand, &dest_dll);
                if dest_dll.is_file() {
                    let mut cfg = shared.config.lock().unwrap();
                    cfg.jl_dll_path = Some(dest_dll);
                    let _ = cfg.save();
                }
                break;
            }
        }
        if src_parent.join("AppxManifest.xml").is_file() {
            let mut cfg = shared.config.lock().unwrap();
            if cfg.nexus_app_dir.is_none() {
                cfg.nexus_app_dir = Some(src_parent.to_path_buf());
                let _ = cfg.save();
            }
        }
    }

    let _ = tauri_plugin_opener::open_path(&out_dir, None::<&str>);
    let msg = format!(
        "✓ {} pacote(s) .UFW puros extraídos para {}!",
        files.len(),
        out_dir.display()
    );
    Ok((build_view(&shared), msg))
}

#[tauri::command]
fn start_native_ufw_flash(
    ufw_path: String,
    app: tauri::AppHandle,
    shared: State<'_, Arc<SharedState>>,
) -> Result<String, String> {
    let devs = scan_usb_candidates();
    if devs.is_empty() {
        return Err("Nenhum dispositivo GameSir (VID_3537) detectado! Conecte apenas o componente desta etapa direto na placa-mãe.".into());
    }
    if devs.len() > 1 {
        return Err(format!(
            "Bloqueio de segurança: {} dispositivos GameSir conectados simultaneamente! Deixe estritamente 1 conectado.",
            devs.len()
        ));
    }

    let cfg_snap = shared.config.lock().unwrap().clone();
    let dll = cfg_snap.jl_dll_path.clone().ok_or_else(|| {
        "Biblioteca JL_Upgrade_Gip.dll ainda não localizada. Vincule-a na aba Firmwares (Motor Nativo)."
            .to_string()
    })?;

    let ufw = PathBuf::from(&ufw_path);
    if !ufw.is_file() {
        return Err("Arquivo .ufw selecionado não encontrado.".into());
    }

    // Cofre Automático Pré-Flash (v6.3)
    let _ = create_safety_backup("Auto-Backup Pré-Gravação .UFW", Some(&ufw), &cfg_snap);

    std::thread::spawn(move || {
        if let Err(err) = flash_ufw_native(app.clone(), dll, ufw) {
            let _ = app.emit(
                "flash-progress",
                FlashProgressEvent {
                    stage: "error".into(),
                    percent: 0,
                    message: err.clone(),
                    done: true,
                    error: Some(err),
                },
            );
        }
    });

    Ok("Backup salvo no Cofre + Sessão nativa .UFW iniciada!".into())
}

#[tauri::command]
fn extract_8k_zip(shared: State<'_, Arc<SharedState>>) -> Result<String, String> {
    let fw_dir = shared.config.lock().unwrap().firmware_dir.clone();
    let count = extract_8k_archive_if_present(&fw_dir)?;
    Ok(format!(
        "Pacote 8K Torneios extraído com sucesso ({count} arquivo(s))!"
    ))
}

#[tauri::command]
fn launch_local_flasher(
    model: String,
    target: String,
    shared: State<'_, Arc<SharedState>>,
) -> Result<String, String> {
    let devs = scan_usb_candidates();
    if devs.is_empty() {
        return Err("Nenhum dispositivo GameSir G7 Pro (VID_3537) detectado! Conecte apenas o aparelho desta etapa direto na placa-mãe.".into());
    }
    if devs.len() > 1 {
        let zzz_warn = if model == "ZZZ" {
            " (Crítico no ZZZ: Controle e Receptor dividem o mesmo PID 105D!)"
        } else {
            ""
        };
        return Err(format!(
            "Bloqueio de segurança: {} dispositivos GameSir conectados simultaneamente{}! Deixe APENAS UM conectado.",
            devs.len(),
            zzz_warn
        ));
    }
    if !devs[0].can_flash_gip && model != "G7Pro8K" {
        return Err(format!(
            "Dispositivo em modo incompatível (PID_{}: {}).",
            devs[0].pid, devs[0].role_hint
        ));
    }

    let cfg_snap = shared.config.lock().unwrap().clone();
    let _ = create_safety_backup(
        &format!("Auto-Backup Pré-Flash Local ({model} {target})"),
        None,
        &cfg_snap,
    );

    let tool = verified_local_tool(&cfg_snap.firmware_dir, &model, &target)?;
    let work_dir = tool.parent().unwrap_or(Path::new("."));
    Command::new(&tool)
        .current_dir(work_dir)
        .spawn()
        .map_err(|e| format!("Falha ao abrir gravador: {e}"))?;

    let leaf = tool.file_name().and_then(|n| n.to_str()).unwrap_or("gravador");
    Ok(format!("Backup salvo + Gravador verificado iniciado: {leaf}"))
}

#[tauri::command]
fn launch_g7pair(shared: State<'_, Arc<SharedState>>) -> Result<String, String> {
    let dir = shared
        .config
        .lock()
        .unwrap()
        .g7pair_dir
        .clone()
        .ok_or_else(|| {
            "Pasta g7pair não configurada. Clique no ícone de engrenagem na aba Parear 2.4G para localizar a pasta g7pair."
                .to_string()
        })?;

    let exe = dir.join("G7Pair.exe");
    if !exe.is_file() {
        return Err("G7Pair.exe ausente na pasta configurada.".into());
    }

    let devs = scan_usb_candidates();
    if devs.len() > 1 {
        return Err(format!(
            "Há {} aparelhos GameSir conectados! Desconecte o cabo USB-C do controle primeiro (essencial no ZZZ pelo PID 105D).",
            devs.len()
        ));
    }

    Command::new(&exe)
        .arg("--lang")
        .arg("pt-BR")
        .current_dir(&dir)
        .spawn()
        .map_err(|e| format!("Erro ao iniciar G7Pair: {e}"))?;

    Ok("G7Pair iniciado em Português (--lang pt-BR).".into())
}

#[tauri::command]
fn usbipd_unbind() -> Result<String, String> {
    let usbipd = usbipd_exe_path();
    if !usbipd.is_file() {
        return Err("usbipd-win não encontrado em C:\\Program Files\\usbipd-win\\usbipd.exe.".into());
    }
    run_elevated(&usbipd.to_string_lossy(), "unbind --all")?;
    Ok("Comando 'usbipd unbind --all' enviado como Administrador! Desconecte o receptor por 2s e reconecte.".into())
}

#[tauri::command]
fn install_usbipd() -> Result<String, String> {
    run_elevated(
        "powershell.exe",
        "-NoExit -Command \"winget install --interactive --exact --id dorssel.usbipd-win --version 5.3.0\"",
    )?;
    Ok("Instalador do usbipd-win v5.3.0 iniciado via Winget!".into())
}

#[tauri::command]
fn verify_file_hash(path: String, expected: String) -> Result<(String, String), String> {
    let p = PathBuf::from(&path);
    let actual = sha256_file(&p)?;
    let exp = expected.trim();
    let verdict = if exp.is_empty() {
        "Sem referência".to_string()
    } else if actual.eq_ignore_ascii_case(exp) {
        "Coincide (Íntegro)".to_string()
    } else {
        "Divergente!".to_string()
    };
    Ok((actual, verdict))
}

#[tauri::command]
fn inspect_or_extract_msix(
    msix_path: String,
    extract: bool,
    shared: State<'_, Arc<SharedState>>,
) -> Result<MsixExtractResult, String> {
    let fw_dir = shared.config.lock().unwrap().firmware_dir.clone();
    let out = if extract {
        Some(fw_dir.join("UFW_Extraidos"))
    } else {
        None
    };
    let res = inspect_or_extract_msix_pkg(Path::new(&msix_path), out.as_deref())?;
    if let Some(dir) = &res.output_dir {
        if res.total_ufw > 0 {
            let _ = tauri_plugin_opener::open_path(dir, None::<&str>);
        }
    }
    Ok(res)
}

#[tauri::command]
fn open_folder(which: String, shared: State<'_, Arc<SharedState>>) -> Result<(), String> {
    let cfg = shared.config.lock().unwrap().clone();
    let target = match which.as_str() {
        "firmware" => {
            std::fs::create_dir_all(&cfg.firmware_dir).ok();
            cfg.firmware_dir
        }
        "g7pair" => cfg
            .g7pair_dir
            .ok_or_else(|| "Pasta g7pair não localizada.".to_string())?,
        "nexus" => cfg
            .nexus_app_dir
            .ok_or_else(|| "Pasta do Nexus Modificado não localizada.".to_string())?,
        "backups" => {
            let b = AppConfig::backups_dir();
            std::fs::create_dir_all(&b).ok();
            b
        }
        "appdata" => {
            let d = AppConfig::app_data_dir();
            std::fs::create_dir_all(&d).ok();
            d
        }
        _ => cfg.firmware_dir,
    };
    tauri_plugin_opener::open_path(target, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_system_link(target: String) -> Result<(), String> {
    let uri = match target.as_str() {
        "devmode" => "ms-settings:developers",
        "sac" => "windowsdefender://smartapp/",
        "apps" => "ms-settings:appsfeatures",
        "usbipd_github" => "https://github.com/dorssel/usbipd-win/releases/tag/v5.3.0",
        "gamepad_web" => "https://hardwaretester.com/gamepad",
        other if other.starts_with("http://") || other.starts_with("https://") => other,
        _ => return Err("Link não reconhecido.".into()),
    };
    tauri_plugin_opener::open_url(uri, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_report(dest_dir: String, shared: State<'_, Arc<SharedState>>) -> Result<String, String> {
    let view = build_view(&shared);
    let out_folder = PathBuf::from(&dest_dir);
    std::fs::create_dir_all(&out_folder).map_err(|e| e.to_string())?;
    let file_path = out_folder.join("g7pro-relatorio-suite-v7.0.json");
    let json = serde_json::to_string_pretty(&view).map_err(|e| e.to_string())?;
    std::fs::write(&file_path, json).map_err(|e| e.to_string())?;
    let _ = tauri_plugin_opener::open_path(&out_folder, None::<&str>);
    Ok(format!("Relatório salvo em {}", file_path.display()))
}

fn spawn_game_watcher_thread(app: tauri::AppHandle, shared: Arc<SharedState>) {
    std::thread::spawn(move || {
        let mut last_matched_exe = String::new();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(5));
            let (enabled, rules) = {
                let cfg = shared.config.lock().unwrap();
                (cfg.game_watcher_enabled, cfg.game_rules.clone())
            };
            if !enabled || rules.is_empty() {
                continue;
            }

            let procs = running_process_names_lower();
            let found_rule = rules
                .into_iter()
                .find(|r| procs.contains(&r.exe_name.to_lowercase()));

            match found_rule {
                Some(rule) => {
                    if !last_matched_exe.eq_ignore_ascii_case(&rule.exe_name) {
                        last_matched_exe = rule.exe_name.clone();
                        *shared.active_game.lock().unwrap() = Some(format!(
                            "{} ({})",
                            rule.label, rule.profile_slot
                        ));
                        {
                            let mut cfg = shared.config.lock().unwrap();
                            cfg.dock_stages = rule.dock_stages.clone();
                            if rule.dock_stages.s4_full != "ORIGINAL" {
                                cfg.dock_rgb = rule.dock_stages.s4_full.clone();
                            }
                            let _ = cfg.save();
                            let _ = export_dock_lighting_manifest(
                                &cfg.firmware_dir,
                                &cfg.selected_edition,
                                &cfg.selected_theme,
                                &cfg.dock_stages,
                            );
                        }
                        let _ = apply_dock_colors_live_usb_gip(&rule.dock_stages);
                        let _ = app.emit(
                            "game-profile-activated",
                            GameWatcherEvent {
                                game_label: rule.label,
                                profile_slot: rule.profile_slot,
                                dock_stages: rule.dock_stages,
                            },
                        );
                    }
                }
                None => {
                    if !last_matched_exe.is_empty() {
                        last_matched_exe.clear();
                        *shared.active_game.lock().unwrap() = None;
                    }
                }
            }
        }
    });
}

fn setup_system_tray(app: &tauri::App, shared: Arc<SharedState>) {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    let Ok(show_item) = MenuItem::with_id(app, "show", "Abrir Central GameSir G7 Pro", true, None::<&str>) else {
        return;
    };
    let Ok(led_item) = MenuItem::with_id(app, "apply_led", "Aplicar LED Doca via USB/GIP", true, None::<&str>) else {
        return;
    };
    let Ok(unbind_item) = MenuItem::with_id(app, "unbind", "Destravar Receptor (usbipd unbind)", true, None::<&str>) else {
        return;
    };
    let Ok(sep) = PredefinedMenuItem::separator(app) else {
        return;
    };
    let Ok(quit_item) = MenuItem::with_id(app, "quit", "Sair Completamente", true, None::<&str>) else {
        return;
    };

    let Ok(menu) = Menu::with_items(app, &[&show_item, &led_item, &unbind_item, &sep, &quit_item]) else {
        return;
    };

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("Central GameSir G7 Pro · v7.0")
        .on_menu_event(move |app_handle, event| match event.id.as_ref() {
            "show" => {
                if let Some(w) = app_handle.get_webview_window("main") {
                    let _ = w.show();
                    let _ = w.unminimize();
                    let _ = w.set_focus();
                }
            }
            "apply_led" => {
                let stages = shared.config.lock().unwrap().dock_stages.clone();
                let _ = apply_dock_colors_live_usb_gip(&stages);
            }
            "unbind" => {
                let usbipd = usbipd_exe_path();
                if usbipd.is_file() {
                    let _ = run_elevated(&usbipd.to_string_lossy(), "unbind --all");
                }
            }
            "quit" => {
                app_handle.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app_h = tray.app_handle();
                if let Some(w) = app_h.get_webview_window("main") {
                    let _ = w.show();
                    let _ = w.unminimize();
                    let _ = w.set_focus();
                }
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    let _ = builder.build(app);
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let shared = Arc::new(SharedState {
                config: Mutex::new(AppConfig::load()),
                recoil_active: Arc::new(AtomicBool::new(false)),
                active_game: Mutex::new(None),
            });
            app.manage(shared.clone());
            setup_system_tray(app, shared.clone());
            spawn_game_watcher_thread(app.handle().clone(), shared);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            poll_gamepad,
            benchmark_polling_rate,
            toggle_recoil_test,
            close_conflicts_safe,
            create_manual_backup,
            restore_backup_snapshot,
            save_automation_prefs,
            add_game_rule,
            remove_game_rule,
            hide_to_tray,
            save_prefs,
            save_dock_stages,
            apply_dock_live_gip,
            patch_ufw_dock_colors,
            download_official_package,
            prepare_dongle_native,
            set_firmware_dir,
            set_jl_dll_path,
            set_g7pair_dir,
            set_nexus_app_dir,
            launch_unlocked_nexus,
            extract_ufws_from_source,
            start_native_ufw_flash,
            extract_8k_zip,
            launch_local_flasher,
            launch_g7pair,
            usbipd_unbind,
            install_usbipd,
            verify_file_hash,
            inspect_or_extract_msix,
            open_folder,
            open_system_link,
            export_report
        ])
        .run(tauri::generate_context!())
        .expect("Erro ao iniciar Central GameSir G7 Pro Suite v7.0");
}
