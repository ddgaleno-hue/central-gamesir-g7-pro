use regex::Regex;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditionProfile {
    pub key: &'static str,
    pub name: &'static str,
    pub short_tag: &'static str,
    pub version_badge: &'static str,
    pub updater: &'static str,
    pub updater_url: &'static str,
    pub manual_url: &'static str,
    pub package_label: &'static str,
    pub package_url: &'static str,
    pub package_file: &'static str,
    pub package_note: &'static str,
    pub cross_flash_info: &'static str,
    pub receiver_version: Option<&'static str>,
    pub controller_version: Option<&'static str>,
    pub pid_protected: bool,
}

pub struct RecoverySpec {
    pub folder: &'static str,
    pub receiver_file: Option<&'static str>,
    pub receiver_sha256: Option<&'static str>,
    pub controller_file: Option<&'static str>,
    pub controller_sha256: Option<&'static str>,
}

pub fn all_profiles() -> Vec<EditionProfile> {
    vec![
        EditionProfile {
            key: "Wuchang",
            name: "G7 Pro Wuchang: Fallen Feathers",
            short_tag: "WUCHANG",
            version_badge: "5.4.2 / 5.1.9 · STANDALONE",
            updater: "GameSir Nexus",
            updater_url: "https://apps.microsoft.com/detail/9pmjkf5nstdr",
            manual_url: "https://gamesir.com/support/manuals/gamesir-g7-pro-wuchang-wireless-controller",
            package_label: "Pacote Oficial Recuperação Wuchang",
            package_url: "https://drive.google.com/file/d/1jHdA1OJnj-lCQrfHqujVzdLEVh6yPcp-/view?usp=drive_link",
            package_file: "Wuchang-GameSir-Recuperacao.rar",
            package_note: "Suporta gravação direta de pacotes .UFW (5.4.2 / 5.1.9) pelo Motor Nativo JieLi ou recuperação local verificada por SHA-256 (5.2.1 / 5.1.2) — 100% independente.",
            cross_flash_info: "Motor Nativo .UFW (5.4.2 / 5.1.9) + Gravador Local Verificado (5.2.1 / 5.1.2)",
            receiver_version: Some("5.1.2 / 5.1.9"),
            controller_version: Some("5.2.1 / 5.4.2"),
            pid_protected: true,
        },
        EditionProfile {
            key: "ZZZ",
            name: "G7 Pro Zenless Zone Zero (ZZZ)",
            short_tag: "ZENLESS ZONE ZERO",
            version_badge: "6.3.7 / 6.1.3 · STANDALONE",
            updater: "GameSir Nexus",
            updater_url: "https://apps.microsoft.com/detail/9pmjkf5nstdr",
            manual_url: "https://gamesir.com/support/manuals/gamesir-g7prozzz",
            package_label: "Pacote Oficial Zenless Zone Zero",
            package_url: "https://drive.google.com/file/d/14UBuZEhu_AMBS7qNyntaZP0jeS352Ycv/view?usp=drive_link",
            package_file: "G7-Pro-ZZZ-GameSir-Recuperacao.rar",
            package_note: "Suporte nativo a .UFW (6.3.7 / 6.1.3) e recuperação local (6.14 / 6.06). ATENÇÃO: Receptor e Controle ZZZ compartilham o mesmo PID 105D — conecte UM por vez.",
            cross_flash_info: "Motor Nativo .UFW (6.3.7 / 6.1.3) · Trava Anti-Colisão PID 105D ativa",
            receiver_version: Some("6.06 / 6.1.3"),
            controller_version: Some("6.14 / 6.3.7"),
            pid_protected: true,
        },
        EditionProfile {
            key: "Stock",
            name: "G7 Pro Tri-Mode (Stock / 18 Cores)",
            short_tag: "STOCK TRI-MODE",
            version_badge: "2.5.1 / 1.85 · PID ENABLED",
            updater: "GameSir Nexus",
            updater_url: "https://apps.microsoft.com/detail/9pmjkf5nstdr",
            manual_url: "https://gamesir.com/support/manuals/gamesir-g7-pro-sunset-boulevard-ocean-breeze-edition",
            package_label: "Pacote Oficial Stock Tri-Mode",
            package_url: "https://drive.google.com/file/d/1wbNI03umg1DE-hbuNp1j9an0r2EbeEpU/view?usp=drive_link",
            package_file: "G7-Pro-Stock-GameSir-Recuperacao.rar",
            package_note: "Vantagem exclusiva: os gravadores locais Stock (1.35 / 1.85) são PID Enabled e restauram qualquer Wuchang/ZZZ para o Stock original de fábrica sem depender de terceiros!",
            cross_flash_info: "Restauração direta PID Enabled (1.35 / 1.85) + Pacotes .UFW Stock (1.55 / 2.51)",
            receiver_version: Some("1.35 / 1.55"),
            controller_version: Some("1.85 / 2.51"),
            pid_protected: false,
        },
        EditionProfile {
            key: "G7Pro8K",
            name: "G7 Pro 8K PC (Aimlabs / CE)",
            short_tag: "8K PC TORNEIOS",
            version_badge: "V5.08 CE · 8000 HZ",
            updater: "GameSir Connect",
            updater_url: "https://apps.microsoft.com/detail/xpfmnz2f440g2l",
            manual_url: "https://gamesir.com/support/manuals/gamesir-g7-pro-aimlabs-edition",
            package_label: "Pacote Oficial 8K Torneios (V5.08)",
            package_url: "https://drive.google.com/file/d/12vk8kZauJTRG9D_Q8IT34pfPZ9Wl8tcX/view?usp=drive_link",
            package_file: "G7-Pro-8K-PC-GameSir-Torneios.zip",
            package_note: "O gravador local GS_G7_Pro_CE_DV_V508.exe atualiza o controle para o modo Torneios (desativa macro e turbo). Para atualização regular, use o GameSir Connect.",
            cross_flash_info: "Hardware dedicado 8000Hz PC (Gravador Local V5.08 + GameSir Connect)",
            receiver_version: None,
            controller_version: Some("5.08 CE"),
            pid_protected: true,
        },
    ]
}

pub fn recovery_spec(model: &str) -> Option<RecoverySpec> {
    match model {
        "Wuchang" => Some(RecoverySpec {
            folder: "Wuchang",
            receiver_file: Some("G7 Pro WFF Dongle 5.12 Flash Tool - PID Protected.exe"),
            receiver_sha256: Some("5040FE4C38311FC7971FF390A331D1B38B9ECD537075619C396278E7BE381EB1"),
            controller_file: Some("G7 Pro WFF 5.21 Flash Tool - PID Protected.exe"),
            controller_sha256: Some("99664FCD2BD4E1F05B39A8F26C007F5AAFD6E172A02EB39EDDB2BADCFD8AF2F3"),
        }),
        "ZZZ" => Some(RecoverySpec {
            folder: "ZZZ",
            receiver_file: Some("G7 Pro ZZZ Dongle 6.06 Flash Tool - PID Protected.exe"),
            receiver_sha256: Some("317D9B381D7B916FCFA4624BD14DE43ECE93C7822900BBBAB3C612DD591EC624"),
            controller_file: Some("G7 Pro ZZZ 6.14 Flash Tool - PID Protected.exe"),
            controller_sha256: Some("DF3BDFCC8135848C1EE503203772606A41AB12C77CF2277FE7D119B79875DF40"),
        }),
        "Stock" => Some(RecoverySpec {
            folder: "Stock",
            receiver_file: Some("G7 Pro file and tutorial\\G7 Pro Tri-Mode Dongle 1.35 Updater - PID Enabled-TCV.exe"),
            receiver_sha256: Some("1F82CDE8683842FD379AC158973FED8F7B0557F209A8E5BE57FF5D01C22112C6"),
            controller_file: Some("G7 Pro file and tutorial\\G7 Pro Tri-Mode 1.85 Updater - PID Enabled.exe"),
            controller_sha256: Some("5D8AFDFB09647A6958EE5C7B5993B1085F6881902A25D0AD8B663D5711A7E29C"),
        }),
        "G7Pro8K" => Some(RecoverySpec {
            folder: "G7-Pro-8K-PC-GameSir-Torneios",
            receiver_file: None,
            receiver_sha256: None,
            controller_file: Some("GS_G7_Pro_CE_DV_V508.exe"),
            controller_sha256: None,
        }),
        _ => None,
    }
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = File::open(path).map_err(|e| format!("Falha ao abrir {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:X}", hasher.finalize()))
}

fn find_file_recursive(dir: &Path, target_leaf_lower: &str, max_depth: usize) -> Option<PathBuf> {
    if max_depth == 0 || !dir.is_dir() {
        return None;
    }
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                let nl = name.to_lowercase();
                if nl == target_leaf_lower
                    || (target_leaf_lower.contains("gs_g7_pro_ce_dv_v508")
                        && nl.contains("gs_g7_pro_ce_dv_v508")
                        && nl.ends_with(".exe"))
                {
                    return Some(path);
                }
            }
        } else if path.is_dir() {
            if let Some(found) = find_file_recursive(&path, target_leaf_lower, max_depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

pub fn resolve_local_tool(firmware_root: &Path, model: &str, target: &str) -> Option<PathBuf> {
    let spec = recovery_spec(model)?;
    let rel_file = match target {
        "Receiver" => spec.receiver_file?,
        "Controller" => spec.controller_file?,
        _ => return None,
    };

    let direct = firmware_root.join(spec.folder).join(rel_file);
    if direct.is_file() {
        return Some(direct);
    }

    let leaf = Path::new(rel_file).file_name()?.to_str()?.to_lowercase();
    if let Some(in_sub) = find_file_recursive(&firmware_root.join(spec.folder), &leaf, 4) {
        return Some(in_sub);
    }
    find_file_recursive(firmware_root, &leaf, 3)
}

pub fn verified_local_tool(
    firmware_root: &Path,
    model: &str,
    target: &str,
) -> Result<PathBuf, String> {
    if model == "G7Pro8K"
        && target == "Controller"
        && resolve_local_tool(firmware_root, model, target).is_none()
    {
        let _ = extract_8k_archive_if_present(firmware_root);
    }
    let spec = recovery_spec(model).ok_or_else(|| format!("Modelo desconhecido: {model}"))?;
    let expected_hash = match target {
        "Receiver" => spec.receiver_sha256,
        "Controller" => spec.controller_sha256,
        _ => return Err("Alvo inválido.".into()),
    };
    let path = resolve_local_tool(firmware_root, model, target).ok_or_else(|| {
        format!(
            "Gravador local ({model} - {target}) não encontrado em {}. Extraia o pacote correspondente na pasta Firmware.",
            firmware_root.display()
        )
    })?;

    if let Some(exp) = expected_hash {
        let actual = sha256_file(&path)?;
        if !actual.eq_ignore_ascii_case(exp) {
            return Err(format!(
                "Falha de integridade SHA-256 em {}: esperado {}, obtido {}.",
                path.display(),
                exp,
                actual
            ));
        }
    }
    Ok(path)
}

pub fn extract_8k_archive_if_present(firmware_root: &Path) -> Result<usize, String> {
    let zip_path = firmware_root.join("G7-Pro-8K-PC-GameSir-Torneios.zip");
    if !zip_path.is_file() {
        return Err(format!(
            "Arquivo {} não encontrado na pasta Firmware.",
            zip_path.display()
        ));
    }
    let dest_dir = firmware_root.join("G7-Pro-8K-PC-GameSir-Torneios");
    std::fs::create_dir_all(&dest_dir).map_err(|e| e.to_string())?;

    let file = File::open(&zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("ZIP inválido: {e}"))?;
    let mut count = 0usize;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(safe_rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let out_path = dest_dir.join(safe_rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
        } else {
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut out_file = File::create(&out_path).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out_file).map_err(|e| e.to_string())?;
            count += 1;
        }
    }
    Ok(count)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditionInventory {
    pub model: String,
    pub receiver_ready: bool,
    pub receiver_path: Option<String>,
    pub controller_ready: bool,
    pub controller_path: Option<String>,
    pub archive_present: bool,
}

pub fn check_inventory(firmware_root: &Path) -> Vec<EditionInventory> {
    all_profiles()
        .into_iter()
        .map(|p| {
            let rx = resolve_local_tool(firmware_root, p.key, "Receiver");
            let tx = resolve_local_tool(firmware_root, p.key, "Controller");
            let arch = firmware_root.join(p.package_file).is_file();
            EditionInventory {
                model: p.key.to_string(),
                receiver_ready: rx.is_some(),
                receiver_path: rx.map(|x| x.to_string_lossy().into_owned()),
                controller_ready: tx.is_some(),
                controller_path: tx.map(|x| x.to_string_lossy().into_owned()),
                archive_present: arch,
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct G7PairStatus {
    pub status: String,
    pub version: Option<String>,
    pub directory: Option<String>,
}

pub fn verify_g7pair(dir_opt: &Option<PathBuf>) -> G7PairStatus {
    let Some(dir) = dir_opt else {
        return G7PairStatus {
            status: "ausente".into(),
            version: None,
            directory: None,
        };
    };
    let pair_exe = dir.join("G7Pair.exe");
    let prep_ps1 = dir.join("prepare-dongle.ps1");
    if !pair_exe.is_file() || !prep_ps1.is_file() {
        return G7PairStatus {
            status: "ausente".into(),
            version: None,
            directory: Some(dir.to_string_lossy().into_owned()),
        };
    }

    let Ok(prep_hash) = sha256_file(&prep_ps1) else {
        return G7PairStatus {
            status: "erro".into(),
            version: None,
            directory: None,
        };
    };
    let Ok(exe_hash) = sha256_file(&pair_exe) else {
        return G7PairStatus {
            status: "erro".into(),
            version: None,
            directory: None,
        };
    };

    let prep_ok =
        prep_hash.eq_ignore_ascii_case("A785FFB885DD2CA617FF9260774579D00398E92B3CF885AC386BBCF658AFDB97");
    let ver = if exe_hash
        .eq_ignore_ascii_case("54BE61D4E627D5BFA3AF977042E010819B0B44AD83D9FC38E5585F6E92C71208")
    {
        Some("0.4.6".to_string())
    } else if exe_hash
        .eq_ignore_ascii_case("686BB4C8E82DCEB3472D33D26FFF350B93F689C9E05AD2C059E470EDD9800B01")
    {
        Some("0.4.5".to_string())
    } else {
        None
    };

    if prep_ok && ver.is_some() {
        G7PairStatus {
            status: "verificado".into(),
            version: ver,
            directory: Some(dir.to_string_lossy().into_owned()),
        }
    } else {
        G7PairStatus {
            status: "divergente".into(),
            version: Some("custom".into()),
            directory: Some(dir.to_string_lossy().into_owned()),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MsixExtractResult {
    pub total_ufw: usize,
    pub g7_dongle_versions: Vec<String>,
    pub g7_controller_versions: Vec<String>,
    pub output_dir: Option<String>,
}

pub fn inspect_or_extract_msix_pkg(
    msix_path: &Path,
    extract_root: Option<&Path>,
) -> Result<MsixExtractResult, String> {
    let file = File::open(msix_path).map_err(|e| format!("Não foi possível abrir o MSIX: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("Arquivo MSIX/ZIP inválido: {e}"))?;

    let re = Regex::new(r"^FirmwarePackages/G7Pro/([^/]+)/.*_(DG|DV)_V([0-9])([0-9])([0-9])_.*\.ufw$")
        .unwrap();
    let mut total_ufw = 0usize;
    let mut dg = Vec::new();
    let mut dv = Vec::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().replace('\\', "/");
        if !name.to_lowercase().ends_with(".ufw") || entry.size() == 0 {
            continue;
        }
        total_ufw += 1;
        if let Some(cap) = re.captures(&name) {
            let label = format!("{}:{}.{}.{}", &cap[1], &cap[3], &cap[4], &cap[5]);
            if &cap[2] == "DG" {
                if !dg.contains(&label) {
                    dg.push(label);
                }
            } else if !dv.contains(&label) {
                dv.push(label);
            }
        }
        if let Some(out_base) = extract_root {
            if let Some(safe_rel) = entry.enclosed_name().map(|p| p.to_path_buf()) {
                let dest = out_base.join(safe_rel);
                if let Some(p) = dest.parent() {
                    std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
                let mut out_f = File::create(&dest).map_err(|e| e.to_string())?;
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
                out_f.write_all(&buf).map_err(|e| e.to_string())?;
            }
        }
    }

    dg.sort();
    dv.sort();
    Ok(MsixExtractResult {
        total_ufw,
        g7_dongle_versions: dg,
        g7_controller_versions: dv,
        output_dir: extract_root.map(|p| p.to_string_lossy().into_owned()),
    })
}
