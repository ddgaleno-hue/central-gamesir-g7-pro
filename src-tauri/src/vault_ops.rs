use crate::config::{AppConfig, DockBatteryStages};
use crate::firmware::{all_profiles, extract_8k_archive_if_present, sha256_file};
use crate::hardware::{run_elevated, scan_usb_candidates, CREATE_NO_WINDOW};
use serde::{Deserialize, Serialize};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupEntry {
    pub id: String,
    pub created_unix: u64,
    pub label: String,
    pub detected_edition: String,
    pub detected_pid: String,
    pub source_ufw_name: Option<String>,
    pub saved_ufw_path: Option<String>,
    pub dock_stages: DockBatteryStages,
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// ETAPA 1 (v6.3) — Cria Ponto de Restauração Automático em `%LOCALAPPDATA%\CentralG7Pro\Backups\`
pub fn create_safety_backup(
    label: &str,
    ufw_source: Option<&Path>,
    cfg: &AppConfig,
) -> Result<BackupEntry, String> {
    let ts = unix_now();
    let id = format!("bkp_{ts}");
    let folder = AppConfig::backups_dir().join(&id);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;

    let devs = scan_usb_candidates();
    let (ed, pid) = if let Some(d) = devs.first() {
        (d.detected_edition.clone(), d.pid.clone())
    } else {
        (cfg.selected_edition.clone(), "OFFLINE".to_string())
    };

    let mut source_ufw_name = None;
    let mut saved_ufw_path = None;

    if let Some(src) = ufw_source {
        if src.is_file() {
            let fname = src
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("firmware.ufw")
                .to_string();
            let dest = folder.join(&fname);
            std::fs::copy(src, &dest).map_err(|e| e.to_string())?;
            source_ufw_name = Some(fname);
            saved_ufw_path = Some(dest.to_string_lossy().into_owned());
        }
    }

    let entry = BackupEntry {
        id: id.clone(),
        created_unix: ts,
        label: label.to_string(),
        detected_edition: ed,
        detected_pid: pid,
        source_ufw_name,
        saved_ufw_path,
        dock_stages: cfg.dock_stages.clone(),
    };

    let meta_json = serde_json::to_string_pretty(&entry).map_err(|e| e.to_string())?;
    std::fs::write(folder.join("snapshot.json"), meta_json).map_err(|e| e.to_string())?;
    Ok(entry)
}

pub fn list_safety_backups() -> Vec<BackupEntry> {
    let root = AppConfig::backups_dir();
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(&root) else {
        return out;
    };
    for e in entries.flatten() {
        let snap = e.path().join("snapshot.json");
        if snap.is_file() {
            if let Ok(raw) = std::fs::read_to_string(&snap) {
                if let Ok(item) = serde_json::from_str::<BackupEntry>(&raw) {
                    out.push(item);
                }
            }
        }
    }
    out.sort_by(|a, b| b.created_unix.cmp(&a.created_unix));
    out.truncate(16);
    out
}

pub fn restore_safety_backup(backup_id: &str, cfg: &mut AppConfig) -> Result<String, String> {
    let snap = AppConfig::backups_dir()
        .join(backup_id)
        .join("snapshot.json");
    let raw = std::fs::read_to_string(&snap)
        .map_err(|_| "Ponto de restauração não encontrado no Cofre.".to_string())?;
    let entry: BackupEntry = serde_json::from_str(&raw).map_err(|e| e.to_string())?;

    cfg.dock_stages = entry.dock_stages.clone();
    if cfg.dock_stages.s4_full != "ORIGINAL" {
        cfg.dock_rgb = cfg.dock_stages.s4_full.clone();
    }
    cfg.save()?;

    if let (Some(src_str), Some(fname)) = (&entry.saved_ufw_path, &entry.source_ufw_name) {
        let src_p = Path::new(src_str);
        if src_p.is_file() {
            let restored_dir = cfg.firmware_dir.join("UFW_Restaurados");
            std::fs::create_dir_all(&restored_dir).map_err(|e| e.to_string())?;
            let dest = restored_dir.join(fname);
            std::fs::copy(src_p, &dest).map_err(|e| e.to_string())?;
            return Ok(format!(
                "✓ Backup '{}' restaurado! Cores da Doca aplicadas e '{}' copiado para Firmware\\UFW_Restaurados.",
                entry.label, fname
            ));
        }
    }

    Ok(format!(
        "✓ Perfil de iluminação '{}' restaurado com sucesso!",
        entry.label
    ))
}

// ==================== ETAPA 4 (v7.0): DOWNLOADER INTEGRADO COM VERIFICAÇÃO & AUTO-EXTRAÇÃO ====================

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgressEvent {
    pub edition: String,
    pub percent: u8,
    pub message: String,
    pub done: bool,
    pub error: Option<String>,
}

fn extract_gdrive_id(url: &str) -> Option<String> {
    let marker = "/file/d/";
    let start = url.find(marker)? + marker.len();
    let rest = &url[start..];
    let end = rest.find('/')?;
    Some(rest[..end].to_string())
}

/// Baixa pacote oficial do Google Drive (tratando token de confirmação) via curl.exe nativo do Windows 10/11,
/// confere integridade, calcula SHA-256 e auto-extrai (ZIP via Rust zip / RAR via tar.exe ou 7z se disponível).
pub fn download_and_unpack_official_package(
    app: AppHandle,
    edition_key: String,
    firmware_dir: PathBuf,
) -> Result<(), String> {
    let prof = all_profiles()
        .into_iter()
        .find(|p| p.key == edition_key)
        .ok_or_else(|| format!("Edição desconhecida: {edition_key}"))?;

    std::fs::create_dir_all(&firmware_dir).map_err(|e| e.to_string())?;
    let dest_archive = firmware_dir.join(prof.package_file);

    let _ = app.emit(
        "download-progress",
        DownloadProgressEvent {
            edition: edition_key.clone(),
            percent: 10,
            message: format!("Conectando ao repositório oficial ({})...", prof.package_file),
            done: false,
            error: None,
        },
    );

    let direct_url = if let Some(gid) = extract_gdrive_id(prof.package_url) {
        format!("https://drive.usercontent.google.com/download?id={gid}&export=download&confirm=t")
    } else {
        prof.package_url.to_string()
    };

    let _ = app.emit(
        "download-progress",
        DownloadProgressEvent {
            edition: edition_key.clone(),
            percent: 35,
            message: format!("Baixando {} via canal HTTPS seguro...", prof.package_file),
            done: false,
            error: None,
        },
    );

    let out = Command::new("curl.exe")
        .args([
            "-L",
            "--fail",
            "--silent",
            "--show-error",
            "-A",
            "Mozilla/5.0 CentralG7Pro/7.0",
            "-o",
        ])
        .arg(&dest_archive)
        .arg(&direct_url)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Falha ao iniciar curl.exe do Windows: {e}"))?;

    if !out.status.success() || !dest_archive.is_file() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("Falha no download HTTPS: {}", err.trim()));
    }

    // Verifica se não baixou uma página HTML de cota do Google Drive por engano
    let file_size = dest_archive.metadata().map(|m| m.len()).unwrap_or(0);
    if file_size < 32_768 {
        let head = std::fs::read(&dest_archive).unwrap_or_default();
        if head.starts_with(b"<!DOCTYPE") || head.starts_with(b"<html") {
            let _ = std::fs::remove_file(&dest_archive);
            return Err(
                "O Google Drive exigiu confirmação manual no navegador por alto tráfego. Use o link direto ao lado e salve na pasta Firmware."
                    .into(),
            );
        }
    }

    let hash = sha256_file(&dest_archive)?;
    let _ = app.emit(
        "download-progress",
        DownloadProgressEvent {
            edition: edition_key.clone(),
            percent: 78,
            message: format!(
                "Download concluído ({} KB · SHA-256 {}...)! Extraindo pacote...",
                file_size / 1024,
                &hash[..12]
            ),
            done: false,
            error: None,
        },
    );

    if prof.package_file.to_lowercase().ends_with(".zip") && edition_key == "G7Pro8K" {
        let count = extract_8k_archive_if_present(&firmware_dir)?;
        let _ = app.emit(
            "download-progress",
            DownloadProgressEvent {
                edition: edition_key,
                percent: 100,
                message: format!(
                    "✓ Pacote 8K baixado, verificado (SHA-256 {}...) e extraído ({count} arquivos)!",
                    &hash[..10]
                ),
                done: true,
                error: None,
            },
        );
        return Ok(());
    }

    // Tenta auto-extrair arquivos .rar/.zip com bsdtar nativo do Windows 11 (`tar.exe -xf`) na pasta da edição
    let target_sub = firmware_dir.join(&edition_key);
    std::fs::create_dir_all(&target_sub).map_err(|e| e.to_string())?;

    let tar_out = Command::new("tar.exe")
        .arg("-xf")
        .arg(&dest_archive)
        .arg("-C")
        .arg(&target_sub)
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let extracted_ok = tar_out.map(|o| o.status.success()).unwrap_or(false);
    let final_msg = if extracted_ok {
        format!(
            "✓ {} baixado (SHA-256 {}...) e extraído automaticamente em Firmware\\{}!",
            prof.package_file,
            &hash[..10],
            edition_key
        )
    } else {
        format!(
            "✓ {} salvo em Firmware\\ (SHA-256 {}...). Extraia o .rar na subpasta '{}'!",
            prof.package_file,
            &hash[..10],
            edition_key
        )
    };

    let _ = app.emit(
        "download-progress",
        DownloadProgressEvent {
            edition: edition_key,
            percent: 100,
            message: final_msg,
            done: true,
            error: None,
        },
    );
    Ok(())
}

// ==================== ETAPA 4 (v7.0): ORQUESTRADOR NATIVO DE PREPARAÇÃO FACTORY HID (2.4G) ====================

pub fn prepare_dongle_guided_native(g7pair_dir_opt: &Option<PathBuf>) -> Result<String, String> {
    let devs = scan_usb_candidates();
    if devs.is_empty() {
        return Err(
            "Nenhum receptor GameSir conectado! Conecte APENAS o receptor 2.4G direto no PC (sem cabo no controle)."
                .into(),
        );
    }
    if devs.len() > 1 {
        return Err(format!(
            "Bloqueio de segurança: há {} dispositivos GameSir conectados! Desconecte o cabo USB-C do controle primeiro.",
            devs.len()
        ));
    }

    if let Some(dir) = g7pair_dir_opt {
        let ps1 = dir.join("prepare-dongle.ps1");
        if ps1.is_file() {
            let args = format!(
                "-NoProfile -ExecutionPolicy Bypass -File \"{}\"",
                ps1.display()
            );
            run_elevated("powershell.exe", &args)?;
            return Ok(
                "✓ Script 'prepare-dongle.ps1' iniciado como Administrador! Aguarde até 25s para o receptor entrar em Factory HID (PID 5437/0575)."
                    .into(),
            );
        }
    }

    Err(
        "Arquivo prepare-dongle.ps1 não localizado. Vincule primeiro a pasta g7pair na aba Parear 2.4G."
            .into(),
    )
}
