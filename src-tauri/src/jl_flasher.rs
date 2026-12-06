use crate::config::DockBatteryStages;
use serde::Serialize;
use std::ffi::c_void;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> *mut c_void;
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *mut c_void;
    fn FreeLibrary(h_lib_module: *mut c_void) -> i32;
}

type FnLoadFirmwareData = unsafe extern "C" fn(*const u8, u32) -> i32;
type FnGetFirmwarePidVid = unsafe extern "C" fn(*mut u16, *mut u16) -> i32;
type FnGetFirmwareOrigCrc = unsafe extern "C" fn() -> u32;
type FnOpenDevice = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
type FnUpgradeDeviceByHandle =
    unsafe extern "C" fn(*mut c_void, Option<unsafe extern "C" fn(i32, i32)>) -> i32;
type FnCloseDevice = unsafe extern "C" fn(*mut c_void) -> i32;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UfwImageInfo {
    pub file_name: String,
    pub full_path: String,
    pub size_bytes: u64,
    pub role: String,
    pub edition_hint: String,
    pub version_hint: Option<String>,
    pub valid_jlufw: bool,
    pub vid: Option<String>,
    pub pid: Option<String>,
    pub crc: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeEngineStatus {
    pub jl_dll_present: bool,
    pub jl_dll_path: Option<String>,
    pub ufw_count: usize,
    pub ufw_catalog: Vec<UfwImageInfo>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FlashProgressEvent {
    pub stage: String,
    pub percent: u8,
    pub message: String,
    pub done: bool,
    pub error: Option<String>,
}

/// Decodifica um bloco do cabeçalho padrão JieLi JLUFW (LFSR CRC-CCITT 0x1021, semente 0xFFFF)
fn jl_lfsr_decode(src: &[u8], seed: u16) -> Vec<u8> {
    let mut out = Vec::with_capacity(src.len());
    let mut st = seed;
    for &b in src {
        out.push(b ^ (st as u8));
        if (st & 0x8000) != 0 {
            st = (st << 1) ^ 0x1021;
        } else {
            st <<= 1;
        }
    }
    out
}

/// Verifica assinatura oficial JieLi UFW ("JLUFW" no início do container)
pub fn is_valid_jlufw(buf: &[u8]) -> bool {
    buf.len() >= 0x50 && &buf[0..5] == b"JLUFW"
}

/// Lê o tamanho exato declarado no cabeçalho JLUFW (offset 0x10..0x50 decodificado -> u32 em +4)
pub fn parse_jlufw_declared_len(buf: &[u8]) -> Option<usize> {
    if !is_valid_jlufw(buf) {
        return None;
    }
    let hdr = jl_lfsr_decode(&buf[0x10..0x50], 0xFFFF);
    let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
    if (64_000..=4_000_000).contains(&len) {
        Some(len)
    } else {
        None
    }
}

/// Lê dica de versão e variante gravada no bloco inicial do container JLUFW (+0x410..+0x440)
pub fn parse_jlufw_version_and_tag(buf: &[u8]) -> (Option<String>, Option<String>) {
    if buf.len() < 0x450 || !is_valid_jlufw(buf) {
        return (None, None);
    }
    let ver_area = &buf[0x410..0x448];
    let ascii: String = ver_area
        .iter()
        .map(|&b| if (0x20..=0x7E).contains(&b) { b as char } else { '|' })
        .collect();
    let parts: Vec<&str> = ascii
        .split('|')
        .map(str::trim)
        .filter(|s| s.len() >= 3)
        .collect();

    let mut ver = None;
    let mut tag = None;
    for p in parts {
        if ver.is_none() && p.chars().next().is_some_and(|c| c.is_ascii_digit()) && p.contains('.') {
            ver = Some(p.to_string());
        } else if tag.is_none() && p.contains("JS_") {
            tag = Some(p.to_string());
        }
    }
    (ver, tag)
}

/// Extrai pacotes .ufw oficiais (JLUFW) de qualquer instalador .msix/.appx ou biblioteca/executável oficial
pub fn extract_ufws_any_source(source_path: &Path, out_dir: &Path) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;

    // Caso 1: Pacote ZIP / MSIX / APPX
    if let Ok(file) = File::open(source_path) {
        if let Ok(mut archive) = zip::ZipArchive::new(file) {
            let mut extracted = Vec::new();
            for i in 0..archive.len() {
                let Ok(mut entry) = archive.by_index(i) else { continue };
                let name = entry.name().replace('\\', "/");
                if !name.to_lowercase().ends_with(".ufw") || entry.size() == 0 {
                    continue;
                }
                let flat_name = name.split('/').skip(1).collect::<Vec<_>>().join("_");
                let out_name = if flat_name.is_empty() {
                    Path::new(&name)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("firmware.ufw")
                        .to_string()
                } else {
                    flat_name
                };
                let dest = out_dir.join(out_name);
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
                std::fs::write(&dest, &buf).map_err(|e| e.to_string())?;
                extracted.push(dest.to_string_lossy().into_owned());
            }
            if !extracted.is_empty() {
                return Ok(extracted);
            }
        }
    }

    // Caso 2: Varredura direta por containers JLUFW puros embutidos em DLL/EXE oficial
    let data = std::fs::read(source_path)
        .map_err(|e| format!("Não foi possível ler {}: {e}", source_path.display()))?;

    let needle = b"JLUFW\x00\x00\x00\x00\x00\x00\x00";
    let mut extracted = Vec::new();
    let mut pos = 0usize;
    let mut idx = 1usize;

    while pos + 0x60 < data.len() {
        let Some(rel) = data[pos..].windows(needle.len()).position(|w| w == needle) else {
            break;
        };
        let start = pos + rel;
        let rem = &data[start..];
        if let Some(decl_len) = parse_jlufw_declared_len(rem) {
            if start + decl_len <= data.len() {
                let slice = &data[start..start + decl_len];
                let (ver_opt, tag_opt) = parse_jlufw_version_and_tag(slice);
                let ver_clean = ver_opt.clone().unwrap_or_else(|| "x.xx".into());
                let tag_clean = tag_opt.unwrap_or_else(|| {
                    if decl_len < 1_500_000 {
                        "DG".into()
                    } else {
                        "DV".into()
                    }
                });

                let edition_prefix = if ver_clean.starts_with("5.") {
                    "Wuchang"
                } else if ver_clean.starts_with("6.") {
                    "ZZZ"
                } else if ver_clean.starts_with("1.") || ver_clean.starts_with("2.") {
                    "Stock"
                } else {
                    "G7Pro"
                };

                let role_label = if tag_clean.contains("DG") || decl_len < 1_500_000 {
                    "Receptor_DG"
                } else {
                    "Controle_DV"
                };

                let file_name = format!(
                    "{edition_prefix}_{role_label}_v{ver_clean}_{idx:02}.ufw"
                );
                let dest = out_dir.join(file_name);
                let mut f = File::create(&dest).map_err(|e| e.to_string())?;
                f.write_all(slice).map_err(|e| e.to_string())?;
                extracted.push(dest.to_string_lossy().into_owned());
                idx += 1;
                pos = start + decl_len;
                continue;
            }
        }
        pos = start + 16;
    }

    if extracted.is_empty() {
        return Err("Nenhum container oficial JLUFW (.ufw) foi encontrado no arquivo selecionado.".into());
    }
    Ok(extracted)
}

/// Lista todos os arquivos .ufw presentes na pasta Firmware
pub fn list_local_ufw_catalog(firmware_dir: &Path, jl_dll_path: Option<&Path>) -> Vec<UfwImageInfo> {
    let mut items = Vec::new();
    if !firmware_dir.is_dir() {
        return items;
    }
    let mut stack = vec![firmware_dir.to_path_buf()];

    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("ufw")) {
                let Ok(mut f) = File::open(&p) else { continue };
                let mut head = vec![0u8; 0x460];
                let n = f.read(&mut head).unwrap_or(0);
                head.truncate(n);

                let valid = is_valid_jlufw(&head);
                let (ver_hint, tag_hint) = parse_jlufw_version_and_tag(&head);
                let size_bytes = p.metadata().map(|m| m.len()).unwrap_or(0);
                let fname = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                let up = fname.to_uppercase();

                let role = if up.contains("_DG")
                    || up.contains("DONGLE")
                    || up.contains("RECEPTOR")
                    || tag_hint.as_deref().is_some_and(|t| t.contains("DG"))
                    || (size_bytes > 0 && size_bytes < 1_500_000)
                {
                    "Receiver".to_string()
                } else {
                    "Controller".to_string()
                };

                let edition_hint = if up.contains("WFF")
                    || up.contains("WUCHANG")
                    || ver_hint.as_deref().is_some_and(|v| v.starts_with("5."))
                {
                    "Wuchang".to_string()
                } else if up.contains("ZZZ")
                    || ver_hint.as_deref().is_some_and(|v| v.starts_with("6."))
                {
                    "ZZZ".to_string()
                } else {
                    "Stock".to_string()
                };

                let (vid, pid, crc) = jl_dll_path
                    .and_then(|dll| probe_ufw_with_jldll(dll, &p).ok())
                    .unwrap_or((None, None, None));

                items.push(UfwImageInfo {
                    file_name: fname,
                    full_path: p.to_string_lossy().into_owned(),
                    size_bytes,
                    role,
                    edition_hint,
                    version_hint: ver_hint,
                    valid_jlufw: valid,
                    vid,
                    pid,
                    crc,
                });
            }
        }
    }

    items.sort_by(|a, b| a.file_name.cmp(&b.file_name));
    items
}

pub fn inspect_native_engine(firmware_dir: &Path, jl_dll_opt: &Option<PathBuf>) -> NativeEngineStatus {
    let valid_dll = jl_dll_opt.as_ref().filter(|p| p.is_file());
    let catalog = list_local_ufw_catalog(firmware_dir, valid_dll.map(PathBuf::as_path));
    NativeEngineStatus {
        jl_dll_present: valid_dll.is_some(),
        jl_dll_path: valid_dll.map(|p| p.to_string_lossy().into_owned()),
        ufw_count: catalog.len(),
        ufw_catalog: catalog,
    }
}

#[cfg(target_os = "windows")]
pub fn probe_ufw_with_jldll(
    dll_path: &Path,
    ufw_path: &Path,
) -> Result<(Option<String>, Option<String>, Option<String>), String> {
    let bytes = std::fs::read(ufw_path).map_err(|e| e.to_string())?;
    let wide: Vec<u16> = dll_path
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let hmod = LoadLibraryW(wide.as_ptr());
        if hmod.is_null() {
            return Err("Falha ao carregar JL_Upgrade_Gip.dll".into());
        }
        let load_ptr = GetProcAddress(hmod, b"JL_loadFirmwareData\0".as_ptr());
        let pv_ptr = GetProcAddress(hmod, b"JL_getFirmwarePidVid\0".as_ptr());
        let crc_ptr = GetProcAddress(hmod, b"JL_getFirmwareOrigCRC\0".as_ptr());

        let mut out = (None, None, None);
        if !load_ptr.is_null() {
            let load_fn: FnLoadFirmwareData = std::mem::transmute(load_ptr);
            if load_fn(bytes.as_ptr(), bytes.len() as u32) == 0 {
                if !pv_ptr.is_null() {
                    let pv_fn: FnGetFirmwarePidVid = std::mem::transmute(pv_ptr);
                    let (mut pid, mut vid) = (0u16, 0u16);
                    if pv_fn(&mut pid, &mut vid) == 0 {
                        out.0 = Some(format!("{vid:04X}"));
                        out.1 = Some(format!("{pid:04X}"));
                    }
                }
                if !crc_ptr.is_null() {
                    let crc_fn: FnGetFirmwareOrigCrc = std::mem::transmute(crc_ptr);
                    out.2 = Some(format!("{:08X}", crc_fn()));
                }
            }
        }
        FreeLibrary(hmod);
        Ok(out)
    }
}

#[cfg(not(target_os = "windows"))]
pub fn probe_ufw_with_jldll(
    _dll_path: &Path,
    _ufw_path: &Path,
) -> Result<(Option<String>, Option<String>, Option<String>), String> {
    Ok((None, None, None))
}

static ACTIVE_APP: std::sync::Mutex<Option<AppHandle>> = std::sync::Mutex::new(None);

#[allow(dead_code)]
unsafe extern "C" fn on_jl_progress(_stage: i32, percent: i32) {
    let pct = percent.clamp(0, 100) as u8;
    if let Ok(guard) = ACTIVE_APP.lock() {
        if let Some(app) = guard.as_ref() {
            let _ = app.emit(
            "flash-progress",
                FlashProgressEvent {
                    stage: "writing".into(),
                    percent: pct,
                    message: format!("Gravando firmware JieLi AC695X via GIP... {pct}%"),
                    done: pct >= 100,
                    error: None,
                },
            );
        }
    }
}

#[cfg(target_os = "windows")]
pub fn flash_ufw_native(app: AppHandle, dll_path: PathBuf, ufw_path: PathBuf) -> Result<(), String> {
    let fw_bytes = std::fs::read(&ufw_path)
        .map_err(|e| format!("Não foi possível ler {}: {e}", ufw_path.display()))?;
    if !is_valid_jlufw(&fw_bytes) {
        return Err("Arquivo .ufw inválido (assinatura JLUFW ausente no cabeçalho).".into());
    }

    let _ = app.emit(
        "flash-progress",
        FlashProgressEvent {
            stage: "init".into(),
            percent: 6,
            message: "Inicializando motor nativo JL_Upgrade_Gip.dll e verificando CRC...".into(),
            done: false,
            error: None,
        },
    );

    let wide: Vec<u16> = dll_path
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let hmod = LoadLibraryW(wide.as_ptr());
        if hmod.is_null() {
            return Err(format!(
                "Não foi possível carregar {} (verifique VCRuntime x64).",
                dll_path.display()
            ));
        }

        let res = (|| -> Result<(), String> {
            let load_ptr = GetProcAddress(hmod, b"JL_loadFirmwareData\0".as_ptr());
            let open_ptr = GetProcAddress(hmod, b"JL_openDevice\0".as_ptr());
            let upg_ptr = GetProcAddress(hmod, b"JL_upgradeDeviceByHandle\0".as_ptr());
            let close_ptr = GetProcAddress(hmod, b"JL_closeDevice\0".as_ptr());

            if load_ptr.is_null() || open_ptr.is_null() || upg_ptr.is_null() || close_ptr.is_null()
            {
                return Err("Funções exportadas obrigatórias ausentes em JL_Upgrade_Gip.dll.".into());
            }

            let load_fn: FnLoadFirmwareData = std::mem::transmute(load_ptr);
            let open_fn: FnOpenDevice = std::mem::transmute(open_ptr);
            let upg_fn: FnUpgradeDeviceByHandle = std::mem::transmute(upg_ptr);
            let close_fn: FnCloseDevice = std::mem::transmute(close_ptr);

            if load_fn(fw_bytes.as_ptr(), fw_bytes.len() as u32) != 0 {
                return Err("JL_loadFirmwareData recusou os bytes da imagem .ufw.".into());
            }

            let _ = app.emit(
                "flash-progress",
                FlashProgressEvent {
                    stage: "open".into(),
                    percent: 15,
                    message: "Imagem .ufw íntegra! Abrindo canal Xbox GIP com o dispositivo...".into(),
                    done: false,
                    error: None,
                },
            );

            if let Ok(mut g) = ACTIVE_APP.lock() { *g = Some(app.clone()); }
            let handle = open_fn(std::ptr::null_mut());
            if handle.is_null() {
                if let Ok(mut g) = ACTIVE_APP.lock() { *g = None; }
                return Err(
                    "Canal GIP direto indisponível sem provedor WinRT D4X registrado. Use a aba 'Gravador Local Offline' ao lado ou mantenha D4XGaming.Devices.dll junto à JL_Upgrade_Gip.dll."
                        .into(),
                );
            }

            let rc = upg_fn(handle, Some(on_jl_progress));
            let _ = close_fn(handle);
            if let Ok(mut g) = ACTIVE_APP.lock() { *g = None; }

            if rc != 0 {
                return Err(format!("O motor JieLi retornou código de erro {rc}."));
            }

            let _ = app.emit(
                "flash-progress",
                FlashProgressEvent {
                    stage: "done".into(),
                    percent: 100,
                    message: "✓ Gravação .UFW concluída em 100% com sucesso!".into(),
                    done: true,
                    error: None,
                },
            );
            Ok(())
        })();

        FreeLibrary(hmod);
        res
    }
}

#[cfg(not(target_os = "windows"))]
pub fn flash_ufw_native(_app: AppHandle, _dll_path: PathBuf, _ufw_path: PathBuf) -> Result<(), String> {
    Err("Gravação nativa suportada apenas no Windows x64.".into())
}

/// Gera e exporta o manifesto/script de configuração GIP dos 4 estágios de LED da Doca na pasta Firmware
pub fn export_dock_lighting_manifest(
    firmware_dir: &Path,
    edition: &str,
    theme: &str,
    stages: &DockBatteryStages,
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(firmware_dir).map_err(|e| e.to_string())?;
    let out_file = firmware_dir.join("dock-lighting-profile.json");
    let payload = serde_json::json!({
        "schema": "central-g7-pro-dock-lighting-v6",
        "edition": edition,
        "controllerTheme": theme,
        "batteryStages": {
            "stage1_0_to_25_percent": {
                "barsLit": 1,
                "color": stages.s1_low,
                "mode": if stages.s1_low == "ORIGINAL" { "factory" } else { "custom_rgb24" }
            },
            "stage2_26_to_50_percent": {
                "barsLit": 3,
                "color": stages.s2_mid,
                "hardwareConstraint": "RedChannelLockedZero (#00GGBB)",
                "mode": if stages.s2_mid == "ORIGINAL" { "factory" } else { "custom_gb16" }
            },
            "stage3_51_to_75_percent": {
                "barsLit": 5,
                "color": stages.s3_high,
                "mode": if stages.s3_high == "ORIGINAL" { "factory" } else { "custom_rgb24" }
            },
            "stage4_76_to_100_percent": {
                "barsLit": 5,
                "color": stages.s4_full,
                "mode": if stages.s4_full == "ORIGINAL" { "factory" } else { "custom_rgb24" }
            }
        }
    });
    let txt = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
    std::fs::write(&out_file, txt).map_err(|e| e.to_string())?;
    Ok(out_file)
}
