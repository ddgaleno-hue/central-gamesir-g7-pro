use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DockBatteryStages {
    /// <= 25% (1 barra na doca) — "#RRGGBB" ou "ORIGINAL"
    pub s1_low: String,
    /// 26% - 50% (3 barras na doca — limite físico #00GGBB) — "#00GGBB" ou "ORIGINAL"
    pub s2_mid: String,
    /// 51% - 75% (5 barras na doca) — "#RRGGBB" ou "ORIGINAL"
    pub s3_high: String,
    /// > 75% / Carga Cheia (5 barras fixas) — "#RRGGBB" ou "ORIGINAL"
    pub s4_full: String,
}

impl Default for DockBatteryStages {
    fn default() -> Self {
        Self {
            s1_low: "#FF3B30".into(),
            s2_mid: "#00D4FF".into(),
            s3_high: "#FFB347".into(),
            s4_full: "#4ADE80".into(),
        }
    }
}

impl DockBatteryStages {
    pub fn sanitize(&mut self) {
        self.s1_low = Self::clean_hex(&self.s1_low, false, "#FF3B30");
        self.s2_mid = Self::clean_hex(&self.s2_mid, true, "#00D4FF");
        self.s3_high = Self::clean_hex(&self.s3_high, false, "#FFB347");
        self.s4_full = Self::clean_hex(&self.s4_full, false, "#4ADE80");
    }

    fn clean_hex(raw: &str, clamp_red_zero: bool, fallback: &str) -> String {
        let trimmed = raw.trim().to_uppercase();
        if trimmed == "ORIGINAL" {
            return "ORIGINAL".into();
        }
        let hex = trimmed.trim_start_matches('#');
        if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            if clamp_red_zero {
                format!("#00{}", &hex[2..6])
            } else {
                format!("#{hex}")
            }
        } else {
            fallback.into()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAutoRule {
    pub exe_name: String,
    pub label: String,
    pub profile_slot: String,
    pub dock_stages: DockBatteryStages,
}

pub fn default_game_rules() -> Vec<GameAutoRule> {
    vec![
        GameAutoRule {
            exe_name: "ZenlessZoneZero.exe".into(),
            label: "Zenless Zone Zero".into(),
            profile_slot: "M1 · Combate Ágil".into(),
            dock_stages: DockBatteryStages {
                s1_low: "#FF2E54".into(),
                s2_mid: "#00F5D4".into(),
                s3_high: "#FF7A18".into(),
                s4_full: "#CCFF00".into(),
            },
        },
        GameAutoRule {
            exe_name: "Project_Plague-Win64-Shipping.exe".into(),
            label: "WUCHANG: Fallen Feathers".into(),
            profile_slot: "M2 · Soulslike".into(),
            dock_stages: DockBatteryStages {
                s1_low: "#FF5E3A".into(),
                s2_mid: "#00C8A0".into(),
                s3_high: "#EBB858".into(),
                s4_full: "#F5D07D".into(),
            },
        },
        GameAutoRule {
            exe_name: "cod.exe".into(),
            label: "Call of Duty / Warzone".into(),
            profile_slot: "M3 · FPS Hair Trigger".into(),
            dock_stages: DockBatteryStages {
                s1_low: "#FF3B30".into(),
                s2_mid: "#00E5FF".into(),
                s3_high: "#FF9F0A".into(),
                s4_full: "#00E5FF".into(),
            },
        },
        GameAutoRule {
            exe_name: "VALORANT-Win64-Shipping.exe".into(),
            label: "Valorant / Aimlabs".into(),
            profile_slot: "M4 · Precisão Sniper".into(),
            dock_stages: DockBatteryStages {
                s1_low: "#FF3B30".into(),
                s2_mid: "#00F0FF".into(),
                s3_high: "#38BDF8".into(),
                s4_full: "#22D3EE".into(),
            },
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub firmware_dir: PathBuf,
    #[serde(default)]
    pub jl_dll_path: Option<PathBuf>,
    #[serde(default)]
    pub g7pair_dir: Option<PathBuf>,
    #[serde(default)]
    pub nexus_app_dir: Option<PathBuf>,
    #[serde(default = "default_edition")]
    pub selected_edition: String,
    #[serde(default = "default_theme")]
    pub selected_theme: String,
    #[serde(default = "default_dock_rgb")]
    pub dock_rgb: String,
    #[serde(default)]
    pub dock_stages: DockBatteryStages,
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    #[serde(default = "default_true")]
    pub gamepad_nav_enabled: bool,
    #[serde(default = "default_true")]
    pub game_watcher_enabled: bool,
    #[serde(default = "default_game_rules")]
    pub game_rules: Vec<GameAutoRule>,
}

fn default_edition() -> String {
    "Wuchang".into()
}
fn default_theme() -> String {
    "standard".into()
}
fn default_dock_rgb() -> String {
    "#4ADE80".into()
}
fn default_true() -> bool {
    true
}

impl AppConfig {
    pub fn app_data_dir() -> PathBuf {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("CentralG7Pro")
    }

    pub fn backups_dir() -> PathBuf {
        Self::app_data_dir().join("Backups")
    }

    fn config_file() -> PathBuf {
        Self::app_data_dir().join("config.json")
    }

    pub fn exe_base_dir() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
    }

    pub fn candidate_roots(base: &Path) -> Vec<PathBuf> {
        let mut roots = vec![base.to_path_buf()];
        if let Ok(cwd) = std::env::current_dir() {
            roots.push(cwd);
        }
        let mut cur = base.parent();
        for _ in 0..4 {
            if let Some(p) = cur {
                roots.push(p.to_path_buf());
                cur = p.parent();
            }
        }
        roots
    }

    pub fn discover_firmware_dir(base: &Path) -> PathBuf {
        for r in Self::candidate_roots(base) {
            let c = r.join("Firmware");
            if c.is_dir() {
                return c;
            }
        }
        base.join("Firmware")
    }

    pub fn discover_jl_dll(base: &Path, fw_dir: &Path) -> Option<PathBuf> {
        let direct_candidates = [
            fw_dir.join("JL_Upgrade_Gip.dll"),
            fw_dir.join("drivers\\JL_Upgrade_Gip.dll"),
            fw_dir.join("UFW_Oficiais\\JL_Upgrade_Gip.dll"),
            fw_dir.join("NexusBridge\\JL_Upgrade_Gip.dll"),
            fw_dir.join("app\\JL_Upgrade_Gip.dll"),
        ];
        for c in direct_candidates {
            if c.is_file() {
                return Some(c);
            }
        }
        for r in Self::candidate_roots(base) {
            for rel in [
                "JL_Upgrade_Gip.dll",
                "Firmware\\JL_Upgrade_Gip.dll",
                "drivers\\JL_Upgrade_Gip.dll",
                "NexusBridge\\JL_Upgrade_Gip.dll",
                "app\\JL_Upgrade_Gip.dll",
                "app\\FirmwarePackages\\JL_Upgrade_Gip.dll",
            ] {
                let candidate = r.join(rel);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        None
    }

    pub fn discover_g7pair_dir(base: &Path, fw_dir: &Path) -> Option<PathBuf> {
        let fw_pair = fw_dir.join("g7pair");
        if fw_pair.join("G7Pair.exe").is_file() {
            return Some(fw_pair);
        }
        for r in Self::candidate_roots(base) {
            for rel in ["g7pair", "tools\\g7pair"] {
                let c = r.join(rel);
                if c.join("G7Pair.exe").is_file() {
                    return Some(c);
                }
            }
        }
        None
    }

    pub fn discover_nexus_app_dir(base: &Path, fw_dir: &Path) -> Option<PathBuf> {
        let fw_candidates = [
            fw_dir.join("NexusBridge"),
            fw_dir.join("NexusBridge\\app"),
            fw_dir.join("NexusMod"),
            fw_dir.join("app"),
        ];
        for c in fw_candidates {
            if c.join("AppxManifest.xml").is_file() {
                return Some(c);
            }
        }
        for r in Self::candidate_roots(base) {
            for rel in [
                "NexusBridge",
                "NexusBridge\\app",
                "NexusMod",
                "app",
                "GameSirNexusMod\\app",
            ] {
                let c = r.join(rel);
                if c.join("AppxManifest.xml").is_file() {
                    return Some(c);
                }
            }
        }
        None
    }

    pub fn load() -> Self {
        let base = Self::exe_base_dir();
        let path = Self::config_file();
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(mut cfg) = serde_json::from_str::<Self>(&raw) {
                if !cfg.firmware_dir.is_dir() {
                    cfg.firmware_dir = Self::discover_firmware_dir(&base);
                }
                if cfg.jl_dll_path.as_ref().map_or(true, |p| !p.is_file()) {
                    cfg.jl_dll_path = Self::discover_jl_dll(&base, &cfg.firmware_dir);
                }
                if cfg.g7pair_dir.as_ref().map_or(true, |p| !p.join("G7Pair.exe").is_file()) {
                    cfg.g7pair_dir = Self::discover_g7pair_dir(&base, &cfg.firmware_dir);
                }
                if cfg
                    .nexus_app_dir
                    .as_ref()
                    .map_or(true, |p| !p.join("AppxManifest.xml").is_file())
                {
                    cfg.nexus_app_dir = Self::discover_nexus_app_dir(&base, &cfg.firmware_dir);
                }
                if cfg.game_rules.is_empty() {
                    cfg.game_rules = default_game_rules();
                }
                cfg.dock_stages.sanitize();
                return cfg;
            }
        }

        let fw_dir = Self::discover_firmware_dir(&base);
        let jl_dll_path = Self::discover_jl_dll(&base, &fw_dir);
        let g7pair_dir = Self::discover_g7pair_dir(&base, &fw_dir);
        let nexus_app_dir = Self::discover_nexus_app_dir(&base, &fw_dir);

        Self {
            firmware_dir: fw_dir,
            jl_dll_path,
            g7pair_dir,
            nexus_app_dir,
            selected_edition: default_edition(),
            selected_theme: default_theme(),
            dock_rgb: default_dock_rgb(),
            dock_stages: DockBatteryStages::default(),
            minimize_to_tray: true,
            gamepad_nav_enabled: true,
            game_watcher_enabled: true,
            game_rules: default_game_rules(),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let dir = Self::app_data_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(Self::config_file(), json).map_err(|e| e.to_string())
    }
}
