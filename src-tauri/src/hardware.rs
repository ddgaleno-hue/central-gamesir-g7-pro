use regex::Regex;
use serde::Serialize;
use std::collections::HashSet;
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;
use winreg::enums::HKEY_LOCAL_MACHINE;
use winreg::RegKey;

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct XInputGamepad {
    buttons: u16,
    left_trigger: u8,
    right_trigger: u8,
    thumb_lx: i16,
    thumb_ly: i16,
    thumb_rx: i16,
    thumb_ry: i16,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct XInputState {
    packet_number: u32,
    gamepad: XInputGamepad,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct XInputVibration {
    left_motor_speed: u16,
    right_motor_speed: u16,
}

type FnXInputGetState = unsafe extern "system" fn(u32, *mut XInputState) -> u32;
type FnXInputSetState = unsafe extern "system" fn(u32, *mut XInputVibration) -> u32;

struct XInputApi {
    get_state: Option<FnXInputGetState>,
    set_state: Option<FnXInputSetState>,
}

unsafe impl Send for XInputApi {}
unsafe impl Sync for XInputApi {}

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryA(lp_lib_file_name: *const u8) -> *mut c_void;
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *mut c_void;
    fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> *mut c_void;
    fn Process32FirstW(h_snapshot: *mut c_void, lppe: *mut ProcessEntry32W) -> i32;
    fn Process32NextW(h_snapshot: *mut c_void, lppe: *mut ProcessEntry32W) -> i32;
    fn OpenProcess(dw_desired_access: u32, b_inherit_handle: i32, dw_process_id: u32) -> *mut c_void;
    fn TerminateProcess(h_process: *mut c_void, u_exit_code: u32) -> i32;
    fn CloseHandle(h_object: *mut c_void) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: *mut c_void,
        lp_operation: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show_cmd: i32,
    ) -> isize;
}

#[repr(C)]
struct ProcessEntry32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

fn xinput() -> &'static XInputApi {
    static API: OnceLock<XInputApi> = OnceLock::new();
    API.get_or_init(|| unsafe {
        let mut module = LoadLibraryA(b"xinput1_4.dll\0".as_ptr());
        if module.is_null() {
            module = LoadLibraryA(b"xinput1_3.dll\0".as_ptr());
        }
        if module.is_null() {
            return XInputApi {
                get_state: None,
                set_state: None,
            };
        }
        let get_ptr = GetProcAddress(module, b"XInputGetState\0".as_ptr());
        let set_ptr = GetProcAddress(module, b"XInputSetState\0".as_ptr());
        XInputApi {
            get_state: if get_ptr.is_null() {
                None
            } else {
                Some(std::mem::transmute(get_ptr))
            },
            set_state: if set_ptr.is_null() {
                None
            } else {
                Some(std::mem::transmute(set_ptr))
            },
        }
    })
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamepadSnapshot {
    pub connected: bool,
    pub slot: u32,
    pub packet: u32,
    pub buttons_mask: u16,
    pub pressed_buttons: Vec<&'static str>,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub thumb_lx: i16,
    pub thumb_ly: i16,
    pub thumb_rx: i16,
    pub thumb_ry: i16,
}

pub fn read_first_gamepad() -> GamepadSnapshot {
    let Some(get_state) = xinput().get_state else {
        return empty_gamepad();
    };
    for slot in 0..4u32 {
        let mut st = XInputState::default();
        let code = unsafe { get_state(slot, &mut st) };
        if code == 0 {
            let mask = st.gamepad.buttons;
            let map: &[(u16, &'static str)] = &[
                (0x1000, "A"),
                (0x2000, "B"),
                (0x4000, "X"),
                (0x8000, "Y"),
                (0x0100, "LB"),
                (0x0200, "RB"),
                (0x0020, "View"),
                (0x0010, "Menu"),
                (0x0040, "L3"),
                (0x0080, "R3"),
                (0x0001, "D-Up"),
                (0x0002, "D-Down"),
                (0x0004, "D-Left"),
                (0x0008, "D-Right"),
            ];
            let mut pressed = Vec::new();
            for (bit, name) in map {
                if (mask & bit) != 0 {
                    pressed.push(*name);
                }
            }
            return GamepadSnapshot {
                connected: true,
                slot,
                packet: st.packet_number,
                buttons_mask: mask,
                pressed_buttons: pressed,
                left_trigger: st.gamepad.left_trigger,
                right_trigger: st.gamepad.right_trigger,
                thumb_lx: st.gamepad.thumb_lx,
                thumb_ly: st.gamepad.thumb_ly,
                thumb_rx: st.gamepad.thumb_rx,
                thumb_ry: st.gamepad.thumb_ry,
            };
        }
    }
    empty_gamepad()
}

fn empty_gamepad() -> GamepadSnapshot {
    GamepadSnapshot {
        connected: false,
        slot: 99,
        packet: 0,
        buttons_mask: 0,
        pressed_buttons: Vec::new(),
        left_trigger: 0,
        right_trigger: 0,
        thumb_lx: 0,
        thumb_ly: 0,
        thumb_rx: 0,
        thumb_ry: 0,
    }
}

/// ETAPA 2 (v6.4) — Medidor Real de Polling Rate (Hz) & Jitter em Microssegundos
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PollingBenchmarkResult {
    pub samples: usize,
    pub duration_ms: u64,
    pub avg_hz: f64,
    pub avg_interval_ms: f64,
    pub min_interval_ms: f64,
    pub max_interval_ms: f64,
    pub jitter_us: f64,
    pub rating_tier: String,
}

pub fn measure_gamepad_polling_rate(duration_ms: u64) -> Result<PollingBenchmarkResult, String> {
    let Some(get_state) = xinput().get_state else {
        return Err("Biblioteca XInput indisponível no sistema.".into());
    };

    let mut active_slot = None;
    let mut initial_state = XInputState::default();
    for s in 0..4u32 {
        if unsafe { get_state(s, &mut initial_state) } == 0 {
            active_slot = Some(s);
            break;
        }
    }
    let Some(slot) = active_slot else {
        return Err("Nenhum controle XInput conectado! Ligue em 2.4G ou conecte por USB-C primeiro.".into());
    };

    let dur = duration_ms.clamp(800, 5000);
    let start = Instant::now();
    let mut last_packet = initial_state.packet_number;
    let mut last_tick = start;
    let mut intervals_us: Vec<f64> = Vec::with_capacity(4096);

    while start.elapsed().as_millis() < dur as u128 {
        let mut st = XInputState::default();
        if unsafe { get_state(slot, &mut st) } == 0 && st.packet_number != last_packet {
            let now = Instant::now();
            let dt_us = now.duration_since(last_tick).as_secs_f64() * 1_000_000.0;
            // Ignora saltos iniciais absurdos caso o analógico estivesse parado por >100ms
            if (40.0..=50_000.0).contains(&dt_us) {
                intervals_us.push(dt_us);
            }
            last_packet = st.packet_number;
            last_tick = now;
        }
        std::hint::spin_loop();
    }

    if intervals_us.len() < 12 {
        return Err(
            "Poucos pacotes recebidos! Gire continuamente o Analógico Esquerdo (LS) durante o teste para gerar tráfego máximo."
                .into(),
        );
    }

    let n = intervals_us.len() as f64;
    let mean_us = intervals_us.iter().sum::<f64>() / n;
    let min_us = intervals_us.iter().copied().fold(f64::INFINITY, f64::min);
    let max_us = intervals_us.iter().copied().fold(0.0f64, f64::max);
    let variance = intervals_us
        .iter()
        .map(|x| (x - mean_us).powi(2))
        .sum::<f64>()
        / n;
    let jitter_us = variance.sqrt();
    let avg_hz = if mean_us > 0.0 {
        1_000_000.0 / mean_us
    } else {
        0.0
    };

    let rating_tier = if avg_hz >= 3500.0 {
        "ULTRA 4K–8KHz TORNEIO".to_string()
    } else if avg_hz >= 850.0 {
        "1000Hz COMPETITIVO (1ms)".to_string()
    } else if avg_hz >= 420.0 {
        "500Hz RÁPIDO (2ms)".to_string()
    } else if avg_hz >= 210.0 {
        "250Hz PADRÃO XBOX (4ms)".to_string()
    } else {
        "125Hz BLUETOOTH / ECO (8ms)".to_string()
    };

    Ok(PollingBenchmarkResult {
        samples: intervals_us.len(),
        duration_ms: dur,
        avg_hz: (avg_hz * 10.0).round() / 10.0,
        avg_interval_ms: (mean_us / 10.0).round() / 100.0,
        min_interval_ms: (min_us / 10.0).round() / 100.0,
        max_interval_ms: (max_us / 10.0).round() / 100.0,
        jitter_us: (jitter_us * 10.0).round() / 10.0,
        rating_tier,
    })
}

pub fn set_rumble(slot: u32, left: u16, right: u16) {
    if slot > 3 {
        return;
    }
    if let Some(set_state) = xinput().set_state {
        let mut vib = XInputVibration {
            left_motor_speed: left,
            right_motor_speed: right,
        };
        unsafe {
            let _ = set_state(slot, &mut vib);
        }
    }
}

pub fn spawn_dynamic_recoil_loop(active_flag: Arc<AtomicBool>) -> Result<(), String> {
    let snap = read_first_gamepad();
    if !snap.connected {
        return Err("Nenhum controle XInput ativo! Conecte por USB-C ou ligue em modo 2.4G primeiro.".into());
    }
    active_flag.store(true, Ordering::SeqCst);
    std::thread::spawn(move || {
        let start = Instant::now();
        let mut last_slot = snap.slot;
        while active_flag.load(Ordering::SeqCst) && start.elapsed().as_secs_f32() < 8.0 {
            let cur = read_first_gamepad();
            if cur.connected {
                last_slot = cur.slot;
                let mut l_motor = (cur.left_trigger as u32 * 257).min(65535) as u16;
                let mut r_motor = (cur.right_trigger as u32 * 257).min(65535) as u16;
                if l_motor == 0 && r_motor == 0 {
                    l_motor = 0;
                    r_motor = 12000;
                }
                set_rumble(cur.slot, l_motor, r_motor);
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        set_rumble(last_slot, 0, 0);
        active_flag.store(false, Ordering::SeqCst);
    });
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsbCandidate {
    pub instance_id: String,
    pub vid: String,
    pub pid: String,
    pub serial: String,
    pub service: String,
    pub category: String,
    pub can_flash_gip: bool,
    pub role_hint: String,
    pub detected_edition: String,
    pub edition_key_hint: Option<String>,
    pub firmware_version: Option<String>,
}

fn parse_usb_bcd_revision(hw_ids: &[String]) -> Option<String> {
    let re_rev = Regex::new(r"(?i)REV_([0-9A-F]{4})").ok()?;
    for id in hw_ids {
        if let Some(cap) = re_rev.captures(id) {
            let rev = cap[1].to_uppercase();
            if rev == "0000" || rev == "0001" || rev == "0100" || rev == "FFFF" {
                continue;
            }
            let chars: Vec<char> = rev.chars().collect();
            if chars.len() == 4 && chars.iter().all(|c| c.is_ascii_digit()) {
                let d0 = chars[0];
                let d1 = chars[1];
                let d2 = chars[2];
                let d3 = chars[3];
                if d0 == '0' {
                    if d1 == '1' || d1 == '5' || d1 == '6' || d1 == '2' {
                        return Some(format!("{d1}.{d2}.{d3}"));
                    }
                    return Some(format!("{d1}.{d2}{d3}"));
                } else {
                    return Some(format!("{d0}{d1}.{d2}{d3}"));
                }
            }
            return Some(rev);
        }
    }
    None
}

fn detect_edition_and_key(
    vid: &str,
    pid: &str,
    fw_ver: Option<&str>,
    friendly: &str,
) -> (String, Option<String>) {
    let fname_up = friendly.to_uppercase();

    if let Some(v) = fw_ver {
        if v.starts_with("5.0.8")
            || v.starts_with("5.08")
            || fname_up.contains("8K")
            || fname_up.contains("AIMLABS")
        {
            return ("G7 Pro 8K PC (Torneios)".into(), Some("G7Pro8K".into()));
        }
        if v.starts_with("5.") {
            return ("Edição Wuchang: Fallen Feathers".into(), Some("Wuchang".into()));
        }
        if v.starts_with("6.") {
            return ("Edição Zenless Zone Zero (ZZZ)".into(), Some("ZZZ".into()));
        }
        if v.starts_with("1.") || v.starts_with("2.") {
            return ("Edição Stock Original (Tri-Mode)".into(), Some("Stock".into()));
        }
    }

    if vid == "0F0D" && pid == "01AB" {
        return ("Xbox GIP Compatível (0F0D:01AB)".into(), None);
    }
    match pid {
        "105D" | "105E" | "105F" => (
            "Edição Zenless Zone Zero (ZZZ)".into(),
            Some("ZZZ".into()),
        ),
        "10A7" => (
            "Edição Wuchang: Fallen Feathers".into(),
            Some("Wuchang".into()),
        ),
        "100A" => (
            "Edição Stock Original (18 Cores)".into(),
            Some("Stock".into()),
        ),
        "10A8" | "10A9" => (
            "Stock Original / Família G7 Pro (PID 10A8)".into(),
            Some("Stock".into()),
        ),
        "109C" => ("Receptor 2.4G XboxComposite".into(), None),
        "109D" => ("G7 Pro Receptor / Controle GIP".into(), None),
        "106C" | "10CB" => {
            if fname_up.contains("8K") {
                ("G7 Pro 8K PC".into(), Some("G7Pro8K".into()))
            } else {
                ("GameSir G7 Pro".into(), Some("Stock".into()))
            }
        }
        "6701" => ("Modo PC XInputHID (Pressione Xbox+Share)".into(), None),
        "5437" | "0575" => ("Modo Factory HID (G7Pair)".into(), None),
        _ => ("GameSir G7 Pro".into(), None),
    }
}

pub fn scan_usb_candidates() -> Vec<UsbCandidate> {
    let mut results = Vec::new();
    let mut seen = HashSet::new();

    let output = Command::new("pnputil.exe")
        .args(["/enum-devices", "/connected"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let Ok(out) = output else {
        return results;
    };

    let text = String::from_utf8_lossy(&out.stdout);
    let re = Regex::new(r"(?i)(USB\\VID_(3537|0F0D)&PID_([0-9A-F]{4})\\([^\s\r\n]+))").unwrap();
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);

    for cap in re.captures_iter(&text) {
        let full_id = cap[1].to_string();
        if full_id.to_uppercase().contains("&MI_") {
            continue;
        }
        let vid = cap[2].to_uppercase();
        let pid = cap[3].to_uppercase();
        if vid == "0F0D" && pid != "01AB" {
            continue;
        }
        let serial = cap[4].to_string();
        let dedup_key = format!("{vid}:{pid}:{}", serial.to_uppercase());
        if !seen.insert(dedup_key) {
            continue;
        }

        let reg_path = format!("SYSTEM\\CurrentControlSet\\Enum\\{full_id}");
        let mut service = String::new();
        let mut friendly = String::new();
        let mut hw_ids: Vec<String> = Vec::new();

        if let Ok(dev_key) = hklm.open_subkey(&reg_path) {
            service = dev_key.get_value::<String, _>("Service").unwrap_or_default();
            friendly = dev_key
                .get_value::<String, _>("FriendlyName")
                .or_else(|_| dev_key.get_value::<String, _>("DeviceDesc"))
                .unwrap_or_default();
            hw_ids = dev_key.get_value::<Vec<String>, _>("HardwareID").unwrap_or_default();
        }

        let firmware_version = parse_usb_bcd_revision(&hw_ids);
        let (detected_edition, edition_key_hint) =
            detect_edition_and_key(&vid, &pid, firmware_version.as_deref(), &friendly);
        let (category, can_flash_gip, role_hint) = classify_pid(
            &vid,
            &pid,
            &service,
            &friendly,
            &detected_edition,
            firmware_version.as_deref(),
        );

        results.push(UsbCandidate {
            instance_id: full_id,
            vid,
            pid,
            serial,
            service,
            category: category.into(),
            can_flash_gip,
            role_hint,
            detected_edition,
            edition_key_hint,
            firmware_version,
        });
    }
    results
}

fn classify_pid(
    vid: &str,
    pid: &str,
    service: &str,
    name: &str,
    detected_edition: &str,
    fw_ver: Option<&str>,
) -> (&'static str, bool, String) {
    let svc_up = service.to_uppercase();
    if svc_up.contains("VBOXUSB") || svc_up.contains("USBIP") {
        return (
            "USBIP_Preso",
            false,
            format!("PRESO AO DRIVER USBIP ({service}) — Use 'Destravar Receptor' em Parear 2.4G!"),
        );
    }
    let ver_suffix = fw_ver.map(|v| format!(" · FW v{v}")).unwrap_or_default();
    if vid == "0F0D" && pid == "01AB" {
        return (
            "XboxGip",
            true,
            format!("Modo Xbox GIP Compatível (0F0D:01AB{ver_suffix})"),
        );
    }
    match pid {
        "105D" => (
            "XboxGip",
            true,
            format!("{detected_edition}{ver_suffix} (PID 105D compartilhado)"),
        ),
        "105E" | "105F" => ("XboxGip", true, format!("{detected_edition}{ver_suffix} (Xbox GIP Nativo)")),
        "10A7" => ("XboxGip", true, format!("{detected_edition}{ver_suffix} (Xbox GIP Nativo)")),
        "10A8" | "10A9" => ("XboxGip", true, format!("{detected_edition}{ver_suffix} (Xbox GIP Nativo)")),
        "100A" => ("XboxGip", true, format!("{detected_edition}{ver_suffix} (Xbox GIP Nativo)")),
        "109D" => ("XboxGip", true, format!("G7 Pro Receptor / Controle{ver_suffix} (Xbox GIP Nativo)")),
        "109C" => (
            "XboxComposite",
            true,
            format!("Receptor 2.4G XboxComposite{ver_suffix} (PID 109C — suportado pelo G7Pair 0.4.6)"),
        ),
        "106C" | "10CB" => ("XboxGip", true, format!("{detected_edition}{ver_suffix} (Xbox GIP Nativo)")),
        "6701" => (
            "WrongMode",
            false,
            "Modo PC XInputHID / Avançado (Segure Xbox + Share por 3s p/ voltar ao Xbox GIP!)".into(),
        ),
        "0158" => (
            "WrongMode",
            false,
            "Modo PS4 / Android (Segure Xbox + Share por 3s p/ voltar ao Xbox GIP!)".into(),
        ),
        "0157" | "015A" => (
            "WrongMode",
            false,
            "Modo HID Alternativo (Alterne p/ Xbox GIP antes de gravar firmware)".into(),
        ),
        "5437" | "0575" => (
            "FactoryHid",
            false,
            "Modo Factory HID (Pronto p/ Read Addresses no G7Pair; NÃO grava firmware)".into(),
        ),
        _ => (
            "Candidate",
            true,
            if !name.is_empty() {
                format!("{detected_edition}{ver_suffix} ({name})")
            } else {
                format!("{detected_edition}{ver_suffix}")
            },
        ),
    }
}

pub fn developer_mode_enabled() -> bool {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    hklm.open_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AppModelUnlock")
        .and_then(|k| k.get_value::<u32, _>("AllowDevelopmentWithoutDevLicense"))
        .map(|v| v == 1)
        .unwrap_or(false)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartAppControl {
    pub code: i32,
    pub blocking: bool,
    pub label: String,
}

pub fn smart_app_control_state() -> SmartAppControl {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    if let Ok(key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Control\\CI\\Policy") {
        if let Ok(state) = key.get_value::<u32, _>("VerifiedAndReputablePolicyState") {
            return match state {
                0 => SmartAppControl {
                    code: 0,
                    blocking: false,
                    label: "Desativado (Ideal p/ Nexus Mod)".into(),
                },
                1 => SmartAppControl {
                    code: 1,
                    blocking: true,
                    label: "ATIVO (Pode bloquear apps não assinados no Windows 11)".into(),
                },
                2 => SmartAppControl {
                    code: 2,
                    blocking: false,
                    label: "Modo Avaliação".into(),
                },
                other => SmartAppControl {
                    code: other as i32,
                    blocking: false,
                    label: format!("Estado {other}"),
                },
            };
        }
    }
    SmartAppControl {
        code: -1,
        blocking: false,
        label: "Inativo / Windows 10".into(),
    }
}

pub fn active_profiler_env_vars() -> Vec<String> {
    let names = [
        "COR_ENABLE_PROFILING",
        "CORECLR_ENABLE_PROFILING",
        "HARMONY_LOG_FILE",
        "DNSPY_UNITY_DBG",
    ];
    names
        .iter()
        .filter(|k| std::env::var_os(k).is_some_and(|v| !v.is_empty()))
        .map(|s| (*s).to_string())
        .collect()
}

pub const CONFLICT_TARGETS: &[&str] = &[
    "gamesirnexus.exe",
    "hjc.gamesir.nexus2_0.exe",
    "gamesirconnect.exe",
    "gamesir_connect.exe",
    "steam.exe",
    "ds4windows.exe",
    "rewasd.exe",
    "rewasdgui.exe",
    "x360ce.exe",
    "joytokey.exe",
    "antimicrox.exe",
];

/// Lista todos os nomes de executáveis em execução no Windows (em minúsculas) para Game Watcher e Scanner
pub fn running_process_names_lower() -> HashSet<String> {
    let mut set = HashSet::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(0x0000_0002, 0);
        if snap.is_null() || snap == (-1isize as *mut c_void) {
            return set;
        }
        let mut entry: ProcessEntry32W = std::mem::zeroed();
        entry.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry
                    .sz_exe_file
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.sz_exe_file.len());
                let exe_name = String::from_utf16_lossy(&entry.sz_exe_file[..len]).to_lowercase();
                set.insert(exe_name);
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    set
}

pub fn conflicting_processes() -> Vec<String> {
    let mut found = Vec::new();
    let mut seen = HashSet::new();

    unsafe {
        let snap = CreateToolhelp32Snapshot(0x0000_0002, 0);
        if snap.is_null() || snap == (-1isize as *mut c_void) {
            return found;
        }
        let mut entry: ProcessEntry32W = std::mem::zeroed();
        entry.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry
                    .sz_exe_file
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.sz_exe_file.len());
                let exe_name = String::from_utf16_lossy(&entry.sz_exe_file[..len]);
                let lower = exe_name.to_lowercase();
                if CONFLICT_TARGETS.contains(&lower.as_str()) && seen.insert(lower) {
                    found.push(exe_name.trim_end_matches(".exe").to_string());
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    found
}

/// ETAPA 1 (v6.3) — Encerrador Seguro de Processos Conflitantes (1 Clique via Win32 API)
pub fn close_conflicting_processes() -> Result<Vec<String>, String> {
    let mut closed = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(0x0000_0002, 0);
        if snap.is_null() || snap == (-1isize as *mut c_void) {
            return Err("Falha ao abrir snapshot de processos Win32.".into());
        }
        let mut entry: ProcessEntry32W = std::mem::zeroed();
        entry.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry
                    .sz_exe_file
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.sz_exe_file.len());
                let exe_name = String::from_utf16_lossy(&entry.sz_exe_file[..len]);
                let lower = exe_name.to_lowercase();
                if CONFLICT_TARGETS.contains(&lower.as_str()) {
                    // PROCESS_TERMINATE = 0x0001
                    let h_proc = OpenProcess(0x0001, 0, entry.th32_process_id);
                    if !h_proc.is_null() {
                        if TerminateProcess(h_proc, 0) != 0 {
                            let clean = exe_name.trim_end_matches(".exe").to_string();
                            if !closed.contains(&clean) {
                                closed.push(clean);
                            }
                        }
                        CloseHandle(h_proc);
                    }
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    Ok(closed)
}

pub fn usbipd_exe_path() -> std::path::PathBuf {
    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".into());
    std::path::PathBuf::from(pf).join("usbipd-win").join("usbipd.exe")
}

pub fn run_elevated(file: &str, params: &str) -> Result<(), String> {
    fn wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    let op_w = wide_null("runas");
    let file_w = wide_null(file);
    let params_w = wide_null(params);
    let rc = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op_w.as_ptr(),
            file_w.as_ptr(),
            params_w.as_ptr(),
            std::ptr::null(),
            1,
        )
    };
    if rc <= 32 {
        return Err(format!("Elevação de Administrador recusada ou falhou (código {rc})."));
    }
    Ok(())
}
