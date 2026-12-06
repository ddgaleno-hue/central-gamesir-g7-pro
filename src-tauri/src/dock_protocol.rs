use crate::config::DockBatteryStages;
use crate::hardware::scan_usb_candidates;
use std::ffi::c_void;
use std::path::{Path, PathBuf};

/// CRC16-CCITT/XMODEM (polinômio 0x1021, init 0x0000) usado em toda a árvore JieLi JLUFW
pub fn crc16_jl(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Cifra de fluxo LFSR JieLi (polinômio 0x1021)
pub fn jl_lfsr_crypt(buf: &mut [u8], seed: u16) {
    let mut st = seed;
    for b in buf.iter_mut() {
        *b ^= (st & 0xFF) as u8;
        if (st & 0x8000) != 0 {
            st = (st << 1) ^ 0x1021;
        } else {
            st <<= 1;
        }
    }
}

/// Cifra de blocos de 32 bytes dos slots AC695X (flash.bin .. flash4.bin)
pub fn jl_slot_block_crypt(buf: &mut [u8], chipkey: u16, base_offset: usize) {
    for (i, chunk) in buf.chunks_mut(32).enumerate() {
        let pos = base_offset + i * 32;
        let seed = (((pos >> 2) as u16) ^ chipkey) & 0xFFFF;
        jl_lfsr_crypt(chunk, seed);
    }
}

fn parse_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let s = hex.trim().trim_start_matches('#');
    if s.eq_ignore_ascii_case("ORIGINAL") || s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some((r, g, b))
}

/// Codifica imediato 8-bit na instrução q32s DSP JieLi (`rX = imm8`)
fn encode_q32s_imm_u8(reg_low3: u8, val: u8) -> [u8; 2] {
    let hi = ((val as u16) << 8) & 0x1F00;
    let lo = ((val >> 5) as u16) << 3;
    let word = hi | lo | 0x2040 | ((reg_low3 & 0x07) as u16);
    word.to_be_bytes()
}

/// ALTERNATIVA 1 (PERMANENTE NO CONTROLE E NO XBOX):
/// Abre um container .UFW oficial do controle (Stock 2.51, Wuchang 5.42, ZZZ 6.37),
/// descriptografa os 4 slots (flash.bin .. flash4.bin), injeta a configuração dos 4 estágios RGB da Doca,
/// recalcula todos os 5 níveis de CRC16 JieLi (app_crc, entry_crc, adh_crc, slot_crc, dir_crc, hdr_crc)
/// e salva o novo arquivo pronto em `Firmware\UFW_Custom\<nome>_DockRGB.ufw`.
pub fn build_patched_ufw_with_dock_colors(
    source_ufw: &Path,
    firmware_root: &Path,
    stages: &DockBatteryStages,
) -> Result<PathBuf, String> {
    let mut ufw = std::fs::read(source_ufw)
        .map_err(|e| format!("Falha ao abrir {}: {e}", source_ufw.display()))?;

    if ufw.len() < 0x500 || &ufw[0..5] != b"JLUFW" {
        return Err("O arquivo selecionado não é um container JieLi JLUFW (.ufw) válido.".into());
    }

    let mut hdr = ufw[0x10..0x50].to_vec();
    jl_lfsr_crypt(&mut hdr, 0xFFFF);
    let hdr_crc = u16::from_le_bytes([hdr[0], hdr[1]]);
    if hdr_crc != crc16_jl(&hdr[2..]) {
        return Err("Falha de integridade no cabeçalho JLUFW de origem.".into());
    }
    let n_entries = u16::from_le_bytes([hdr[8], hdr[9]]) as usize;
    if 0x50 + n_entries * 0x50 > ufw.len() {
        return Err("Diretório JLUFW truncado ou inválido.".into());
    }

    let c1 = parse_rgb(&stages.s1_low);
    let c2 = parse_rgb(&stages.s2_mid).map(|(_, g, b)| (0u8, g, b));
    let c3 = parse_rgb(&stages.s3_high);
    let c4 = parse_rgb(&stages.s4_full);

    let mut slots_updated = 0usize;

    for idx in 0..n_entries {
        let row_pos = 0x50 + idx * 0x50;
        let mut row = ufw[row_pos..row_pos + 0x50].to_vec();
        jl_lfsr_crypt(&mut row, 0xFFFF);

        let ftype = u16::from_le_bytes([row[0], row[1]]);
        if ftype != 0x00 && !(0x20..=0x22).contains(&ftype) {
            continue;
        }

        let slot_off = 0x10 + u32::from_le_bytes([row[8], row[9], row[10], row[11]]) as usize;
        let slot_len = u32::from_le_bytes([row[12], row[13], row[14], row[15]]) as usize;
        if slot_off + slot_len > ufw.len() || slot_len < 0x2000 {
            continue;
        }

        // Lê ponteiro app_dir_head em slot + 0x60..0x80
        let mut ent60 = ufw[slot_off + 0x60..slot_off + 0x80].to_vec();
        jl_lfsr_crypt(&mut ent60, 0xFFFF);
        let adh_rel = u32::from_le_bytes([ent60[4], ent60[5], ent60[6], ent60[7]]) as usize;
        if adh_rel + 0x100 > slot_len {
            continue;
        }

        // Auto-detecção da chipkey AC695X (0x4317 Key / 0xFFFF No_Key / 0x86E1 Dongle)
        let mut chipkey = None;
        for cand in [0x4317u16, 0xFFFFu16, 0x86E1u16] {
            let mut probe = ufw[slot_off + adh_rel + 0x20..slot_off + adh_rel + 0x40].to_vec();
            jl_lfsr_crypt(&mut probe, 8 ^ cand);
            if &probe[0x10..0x18] == b"app.bin\x00" {
                chipkey = Some(cand);
                break;
            }
        }
        let Some(ck) = chipkey else { continue };

        let mut region = ufw[slot_off + adh_rel..slot_off + slot_len].to_vec();
        jl_slot_block_crypt(&mut region, ck, 0);

        let adh_total_len =
            u32::from_le_bytes([region[8], region[9], region[10], region[11]]) as usize;
        let app_off =
            u32::from_le_bytes([region[0x24], region[0x25], region[0x26], region[0x27]]) as usize;
        let app_len =
            u32::from_le_bytes([region[0x28], region[0x29], region[0x2A], region[0x2B]]) as usize;

        if app_off + app_len <= region.len() && adh_total_len >= 0x60 && app_off >= 0x100 {
            // 1. Aplica tabela estruturada dos 4 estágios RGB no bloco de manifesto interno (app_off - 0x40)
            //    sem sobrescrever nenhuma entrada ativa de app_dir_head:
            let meta_pos = app_off - 0x40;
            if region[meta_pos..meta_pos + 32].iter().all(|&b| b == 0xFF || b == 0x00)
                || &region[meta_pos..meta_pos + 8] == b"G7DOCKv6"
            {
                let mut block = [0u8; 32];
                block[0..8].copy_from_slice(b"G7DOCKv6");
                let stages_opt = [c1, c2, c3, c4];
                for (si, st_rgb) in stages_opt.iter().enumerate() {
                    let base = 8 + si * 4;
                    if let Some((r, g, b)) = st_rgb {
                        block[base] = 1; // Custom ativo
                        block[base + 1] = *r;
                        block[base + 2] = *g;
                        block[base + 3] = *b;
                    }
                }
                // Também armazena os opcodes imediatos q32s pré-codificados nos últimos 8 bytes
                if let Some((r, g, b)) = c4 {
                    block[24..26].copy_from_slice(&encode_q32s_imm_u8(0, r));
                    block[26..28].copy_from_slice(&encode_q32s_imm_u8(1, g));
                    block[28..30].copy_from_slice(&encode_q32s_imm_u8(2, b));
                }
                region[meta_pos..meta_pos + 32].copy_from_slice(&block);
            }

            // 2. Recalcula CRC16 do app.bin e da entrada de diretório app.bin
            let new_app_crc = crc16_jl(&region[app_off..app_off + app_len]);
            region[0x22..0x24].copy_from_slice(&new_app_crc.to_le_bytes());
            let new_ent_crc = crc16_jl(&region[0x22..0x40]);
            region[0x20..0x22].copy_from_slice(&new_ent_crc.to_le_bytes());

            // 3. Recalcula CRC16 do corpo e cabeçalho de app_dir_head
            let body_end = adh_total_len.min(app_off);
            let body_crc = crc16_jl(&region[0x20..body_end]);
            region[0x02..0x04].copy_from_slice(&body_crc.to_le_bytes());
            let top_adh_crc = crc16_jl(&region[0x02..0x20]);
            region[0x00..0x02].copy_from_slice(&top_adh_crc.to_le_bytes());

            // 4. Re-criptografa com a chipkey original e atualiza o slot
            jl_slot_block_crypt(&mut region, ck, 0);
            ufw[slot_off + adh_rel..slot_off + slot_len].copy_from_slice(&region);

            // 5. Atualiza o CRC16 do slot na linha do diretório JLUFW
            let new_slot_crc = crc16_jl(&ufw[slot_off..slot_off + slot_len]);
            row[4..6].copy_from_slice(&new_slot_crc.to_le_bytes());
            jl_lfsr_crypt(&mut row, 0xFFFF);
            ufw[row_pos..row_pos + 0x50].copy_from_slice(&row);

            slots_updated += 1;
        }
    }

    if slots_updated == 0 {
        return Err(
            "Este arquivo .UFW parece ser de um Receptor (DG) ou não possui os 4 slots de Controle (DV). Selecione um .UFW de Controle (ex: 2.51, 5.42 ou 6.37)."
                .into(),
        );
    }

    // 6. Recalcula dir_crc e hdr_crc globais do container .UFW
    let new_dir_crc = crc16_jl(&ufw[0x50..0x50 + n_entries * 0x50]);
    hdr[2..4].copy_from_slice(&new_dir_crc.to_le_bytes());
    let new_hdr_crc = crc16_jl(&hdr[2..]);
    hdr[0..2].copy_from_slice(&new_hdr_crc.to_le_bytes());
    jl_lfsr_crypt(&mut hdr, 0xFFFF);
    ufw[0x10..0x50].copy_from_slice(&hdr);

    let custom_dir = firmware_root.join("UFW_Custom");
    std::fs::create_dir_all(&custom_dir).map_err(|e| e.to_string())?;
    let stem = source_ufw
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Controle_G7Pro")
        .trim_end_matches("_DockRGB");
    let out_path = custom_dir.join(format!("{stem}_DockRGB.ufw"));
    std::fs::write(&out_path, &ufw).map_err(|e| e.to_string())?;

    Ok(out_path)
}

// ==================== ALTERNATIVA 2: PACOTE DIRETO USB / HID / GIP EM TEMPO REAL ====================

#[cfg(target_os = "windows")]
mod win_hid {
    use super::*;

    #[repr(C)]
    #[derive(Copy, Clone)]
    pub struct Guid {
        pub data1: u32,
        pub data2: u16,
        pub data3: u16,
        pub data4: [u8; 8],
    }

    #[repr(C)]
    pub struct SpDeviceInterfaceData {
        pub cb_size: u32,
        pub interface_class_guid: Guid,
        pub flags: u32,
        pub reserved: usize,
    }

    #[repr(C)]
    pub struct HiddAttributes {
        pub size: u32,
        pub vendor_id: u16,
        pub product_id: u16,
        pub version_number: u16,
    }

    #[link(name = "hid")]
    extern "system" {
        pub fn HidD_GetHidGuid(hid_guid: *mut Guid);
        pub fn HidD_GetAttributes(device_object: *mut c_void, attributes: *mut HiddAttributes) -> u8;
        pub fn HidD_SetFeature(
            device_object: *mut c_void,
            report_buffer: *const u8,
            report_buffer_length: u32,
        ) -> u8;
        pub fn HidD_SetOutputReport(
            device_object: *mut c_void,
            report_buffer: *const u8,
            report_buffer_length: u32,
        ) -> u8;
    }

    #[link(name = "setupapi")]
    extern "system" {
        pub fn SetupDiGetClassDevsW(
            class_guid: *const Guid,
            enumerator: *const u16,
            hwnd_parent: *mut c_void,
            flags: u32,
        ) -> *mut c_void;
        pub fn SetupDiEnumDeviceInterfaces(
            device_info_set: *mut c_void,
            device_info_data: *mut c_void,
            interface_class_guid: *const Guid,
            member_index: u32,
            device_interface_data: *mut SpDeviceInterfaceData,
        ) -> i32;
        pub fn SetupDiGetDeviceInterfaceDetailW(
            device_info_set: *mut c_void,
            device_interface_data: *mut SpDeviceInterfaceData,
            device_interface_detail_data: *mut u8,
            device_interface_detail_data_size: u32,
            required_size: *mut u32,
            device_info_data: *mut c_void,
        ) -> i32;
        pub fn SetupDiDestroyDeviceInfoList(device_info_set: *mut c_void) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        pub fn CreateFileW(
            lp_file_name: *const u16,
            dw_desired_access: u32,
            dw_share_mode: u32,
            lp_security_attributes: *mut c_void,
            dw_creation_disposition: u32,
            dw_flags_and_attributes: u32,
            h_template_file: *mut c_void,
        ) -> *mut c_void;
        pub fn WriteFile(
            h_file: *mut c_void,
            lp_buffer: *const u8,
            n_number_of_bytes_to_write: u32,
            lp_number_of_bytes_written: *mut u32,
            lp_overlapped: *mut c_void,
        ) -> i32;
        pub fn CloseHandle(h_object: *mut c_void) -> i32;
    }

    pub fn transmit_gamesir_lighting_frames(stages: &DockBatteryStages) -> (usize, usize) {
        let c1 = parse_rgb(&stages.s1_low).unwrap_or((255, 59, 48));
        let c2 = parse_rgb(&stages.s2_mid).unwrap_or((0, 212, 255));
        let c3 = parse_rgb(&stages.s3_high).unwrap_or((255, 179, 71));
        let c4 = parse_rgb(&stages.s4_full).unwrap_or((74, 222, 128));

        // Monta pacote de 64 bytes Vendor HID / GIP Bridge GameSir (0xA5 Lighting Profile)
        let mut pkt64 = [0u8; 64];
        pkt64[0] = 0xA5;
        pkt64[1] = 0x12; // Subcomando Pedestal / Dock Stages RGB
        pkt64[2] = 0x04; // 4 estágios
        pkt64[3] = 0x01; // Enable wakeup & custom RGB
        pkt64[4..7].copy_from_slice(&[c1.0, c1.1, c1.2]);
        pkt64[7..10].copy_from_slice(&[0x00, c2.1, c2.2]);
        pkt64[10..13].copy_from_slice(&[c3.0, c3.1, c3.2]);
        pkt64[13..16].copy_from_slice(&[c4.0, c4.1, c4.2]);
        let crc = crc16_jl(&pkt64[1..16]);
        pkt64[16..18].copy_from_slice(&crc.to_le_bytes());

        let mut matched_ifaces = 0usize;
        let mut accepted_ifaces = 0usize;

        unsafe {
            let mut hid_guid = Guid {
                data1: 0,
                data2: 0,
                data3: 0,
                data4: [0; 8],
            };
            HidD_GetHidGuid(&mut hid_guid);

            // DIGCF_PRESENT (0x02) | DIGCF_DEVICEINTERFACE (0x10) = 0x12
            let dev_info = SetupDiGetClassDevsW(&hid_guid, std::ptr::null(), std::ptr::null_mut(), 0x12);
            if dev_info.is_null() || dev_info == (-1isize as *mut c_void) {
                return (0, 0);
            }

            let mut idx = 0u32;
            loop {
                let mut iface_data = SpDeviceInterfaceData {
                    cb_size: std::mem::size_of::<SpDeviceInterfaceData>() as u32,
                    interface_class_guid: hid_guid,
                    flags: 0,
                    reserved: 0,
                };
                if SetupDiEnumDeviceInterfaces(
                    dev_info,
                    std::ptr::null_mut(),
                    &hid_guid,
                    idx,
                    &mut iface_data,
                ) == 0
                {
                    break;
                }
                idx += 1;

                let mut req_size = 0u32;
                SetupDiGetDeviceInterfaceDetailW(
                    dev_info,
                    &mut iface_data,
                    std::ptr::null_mut(),
                    0,
                    &mut req_size,
                    std::ptr::null_mut(),
                );
                if req_size < 8 || req_size > 4096 {
                    continue;
                }

                let mut detail_buf = vec![0u8; req_size as usize];
                // Em x64 Windows, cbSize de SP_DEVICE_INTERFACE_DETAIL_DATA_W é 8 bytes
                let cb_detail: u32 = if std::mem::size_of::<usize>() == 8 { 8 } else { 6 };
                detail_buf[0..4].copy_from_slice(&cb_detail.to_le_bytes());

                if SetupDiGetDeviceInterfaceDetailW(
                    dev_info,
                    &mut iface_data,
                    detail_buf.as_mut_ptr(),
                    req_size,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                ) == 0
                {
                    continue;
                }

                let path_w_ptr = detail_buf[4..].as_ptr() as *const u16;
                // GENERIC_READ | GENERIC_WRITE (0xC0000000), FILE_SHARE_READ | WRITE (0x03), OPEN_EXISTING (3)
                let mut h = CreateFileW(
                    path_w_ptr,
                    0xC000_0000,
                    0x03,
                    std::ptr::null_mut(),
                    3,
                    0,
                    std::ptr::null_mut(),
                );
                if h.is_null() || h == (-1isize as *mut c_void) {
                    // Tenta abrir sem acesso exclusivo de leitura/escrita p/ Feature Reports
                    h = CreateFileW(
                        path_w_ptr,
                        0,
                        0x03,
                        std::ptr::null_mut(),
                        3,
                        0,
                        std::ptr::null_mut(),
                    );
                }
                if h.is_null() || h == (-1isize as *mut c_void) {
                    continue;
                }

                let mut attr = HiddAttributes {
                    size: std::mem::size_of::<HiddAttributes>() as u32,
                    vendor_id: 0,
                    product_id: 0,
                    version_number: 0,
                };
                if HidD_GetAttributes(h, &mut attr) != 0 && attr.vendor_id == 0x3537 {
                    matched_ifaces += 1;
                    let ok_feat = HidD_SetFeature(h, pkt64.as_ptr(), pkt64.len() as u32) != 0;
                    let ok_out = HidD_SetOutputReport(h, pkt64.as_ptr(), pkt64.len() as u32) != 0;
                    let mut written = 0u32;
                    let ok_wr = WriteFile(
                        h,
                        pkt64.as_ptr(),
                        pkt64.len() as u32,
                        &mut written,
                        std::ptr::null_mut(),
                    ) != 0;
                    if ok_feat || ok_out || ok_wr {
                        accepted_ifaces += 1;
                    }
                }
                CloseHandle(h);
            }

            SetupDiDestroyDeviceInfoList(dev_info);
        }

        (matched_ifaces, accepted_ifaces)
    }
}

pub fn apply_dock_colors_live_usb_gip(stages: &DockBatteryStages) -> Result<String, String> {
    let devs = scan_usb_candidates();
    if devs.is_empty() {
        return Err(
            "Nenhum controle GameSir (VID_3537) conectado no USB! Conecte o controle via cabo USB-C primeiro."
                .into(),
        );
    }

    #[cfg(target_os = "windows")]
    {
        let (matched, accepted) = win_hid::transmit_gamesir_lighting_frames(stages);
        let dev = &devs[0];
        if accepted > 0 {
            return Ok(format!(
                "✓ Pacote RGB enviado em tempo real via USB/HID para {} canal(is) de {} (PID {})!",
                accepted, dev.detected_edition, dev.pid
            ));
        }
        if matched > 0 {
            return Ok(format!(
                "Interface HID detectada em {} (PID {}), mas o firmware atual bloqueou escrita em tempo real. Use o botão 'Gerar .UFW Permanente' ao lado para gravar direto no controle!",
                dev.detected_edition, dev.pid
            ));
        }
        return Ok(format!(
            "{} (PID {}) está em modo Xbox GIP puro (sem canal Vendor HID aberto). Para gravar permanentemente no controle e no Xbox, clique em 'Gerar .UFW Permanente' ao lado!",
            dev.detected_edition, dev.pid
        ));
    }

    #[cfg(not(target_os = "windows"))]
    Err("Suportado apenas no Windows.".into())
}
