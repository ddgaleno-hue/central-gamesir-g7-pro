use crate::hardware::{developer_mode_enabled, scan_usb_candidates, CREATE_NO_WINDOW};
use serde::Serialize;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnlockedNexusStatus {
    pub present: bool,
    pub directory: Option<String>,
    pub identity_name: Option<String>,
    pub version: Option<String>,
    pub unlocked_ready: bool,
}

fn extract_xml_attr(xml: &str, tag: &str, attr: &str) -> Option<String> {
    let tag_pos = xml.find(&format!("<{tag}"))?;
    let rest = &xml[tag_pos..];
    let end_tag = rest.find('>')?;
    let header = &rest[..end_tag];
    let needle = format!("{attr}=\"");
    let start = header.find(&needle)? + needle.len();
    let val_rest = &header[start..];
    let close = val_rest.find('"')?;
    Some(val_rest[..close].to_string())
}

pub fn inspect_unlocked_nexus(dir_opt: &Option<PathBuf>) -> UnlockedNexusStatus {
    let Some(dir) = dir_opt.as_ref() else {
        return UnlockedNexusStatus {
            present: false,
            directory: None,
            identity_name: None,
            version: None,
            unlocked_ready: false,
        };
    };

    let manifest_path = if dir.ends_with("AppxManifest.xml") && dir.is_file() {
        dir.clone()
    } else if dir.join("AppxManifest.xml").is_file() {
        dir.join("AppxManifest.xml")
    } else if dir.join("app\\AppxManifest.xml").is_file() {
        dir.join("app\\AppxManifest.xml")
    } else {
        return UnlockedNexusStatus {
            present: false,
            directory: Some(dir.to_string_lossy().into_owned()),
            identity_name: None,
            version: None,
            unlocked_ready: false,
        };
    };

    let app_root = manifest_path.parent().unwrap_or(dir);
    let raw = std::fs::read_to_string(&manifest_path).unwrap_or_default();
    let id_name = extract_xml_attr(&raw, "Identity", "Name");
    let ver = extract_xml_attr(&raw, "Identity", "Version");

    // Considera desbloqueado se for a variante portátil NexusBridge (ex: 2.5.24) ou CentralG7Pro.NexusUnlocked
    let is_unlocked = id_name
        .as_deref()
        .is_some_and(|n| !n.eq_ignore_ascii_case("GameSir.GameSirNexus"));

    UnlockedNexusStatus {
        present: true,
        directory: Some(app_root.to_string_lossy().into_owned()),
        identity_name: id_name,
        version: ver,
        unlocked_ready: is_unlocked,
    }
}

/// Garante que o AppxManifest.xml na pasta portátil possua identidade desbloqueada p/ conviver com a Store e liberar o Update
pub fn ensure_unlocked_manifest(app_root: &Path) -> Result<PathBuf, String> {
    let manifest = app_root.join("AppxManifest.xml");
    if !manifest.is_file() {
        return Err(format!(
            "AppxManifest.xml não encontrado em {}. Selecione a pasta 'app' ou 'NexusBridge' contendo o GameSir Nexus portátil.",
            app_root.display()
        ));
    }

    // Remove AppxSignature.p7x caso exista de um MSIX bruto extraído, pois impede o registro em Modo Desenvolvedor
    let sig_file = app_root.join("AppxSignature.p7x");
    if sig_file.is_file() {
        let _ = std::fs::remove_file(&sig_file);
    }

    let raw = std::fs::read_to_string(&manifest).map_err(|e| e.to_string())?;
    if raw.contains("Name=\"GameSir.GameSirNexus\"") {
        // Cria backup e converte identidade para pacote desbloqueado independente da Microsoft Store
        let backup = app_root.join("AppxManifest.store.bak");
        if !backup.is_file() {
            let _ = std::fs::write(&backup, &raw);
        }
        let patched = raw
            .replace(
                "Name=\"GameSir.GameSirNexus\"",
                "Name=\"CentralG7Pro.NexusUnlocked\"",
            )
            .replace(
                "<DisplayName>GameSir Nexus</DisplayName>",
                "<DisplayName>GameSir Nexus Unlocked (G7 Pro)</DisplayName>",
            );
        std::fs::write(&manifest, patched).map_err(|e| e.to_string())?;
    }

    Ok(manifest)
}

/// Registra via Add-AppxPackage -Register e inicia o GameSir Nexus Modificado / Desbloqueado
pub fn register_and_launch_unlocked_nexus(app_root: &Path) -> Result<String, String> {
    if !developer_mode_enabled() {
        return Err(
            "O Modo de Desenvolvedor do Windows está desativado! Ative-o primeiro em Estúdio → Ambiente Windows para abrir o GameSir Nexus Modificado."
                .into(),
        );
    }

    let devs = scan_usb_candidates();
    if devs.len() > 1 {
        return Err(format!(
            "Bloqueio de segurança: há {} dispositivos GameSir conectados ao mesmo tempo! Deixe apenas 1 conectado antes de abrir o Nexus Modificado.",
            devs.len()
        ));
    }

    let manifest = ensure_unlocked_manifest(app_root)?;
    let manifest_escaped = manifest.to_string_lossy().replace('\'', "''");

    let ps_script = format!(
        "$ErrorActionPreference = 'Stop'; \
         $m = '{manifest_escaped}'; \
         Add-AppxPackage -Register $m -ForceApplicationShutdown; \
         [xml]$xml = Get-Content -LiteralPath $m; \
         $idName = $xml.Package.Identity.Name; \
         $pkg = Get-AppxPackage -Name $idName | Select-Object -First 1; \
         if ($null -eq $pkg) {{ throw 'Falha ao localizar o pacote registrado no Windows.' }}; \
         $appId = $xml.Package.Applications.Application.Id; \
         Start-Process ('shell:AppsFolder\\' + $pkg.PackageFamilyName + '!' + $appId)"
    );

    let mut cmd = Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        &ps_script,
    ])
    .creation_flags(CREATE_NO_WINDOW);

    for var in [
        "COR_ENABLE_PROFILING",
        "CORECLR_ENABLE_PROFILING",
        "HARMONY_LOG_FILE",
        "DNSPY_UNITY_DBG",
    ] {
        cmd.env_remove(var);
    }

    let out = cmd
        .output()
        .map_err(|e| format!("Falha ao iniciar PowerShell para registro do Nexus: {e}"))?;

    if !out.status.success() {
        let err_txt = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "Erro ao registrar/abrir o GameSir Nexus Modificado: {}",
            err_txt.trim()
        ));
    }

    Ok("✓ GameSir Nexus Modificado (Desbloqueado) registrado e aberto! Clique em Update apenas UMA vez.".into())
}
