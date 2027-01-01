use std::time::Instant;

use chrono::{Datelike, Utc};
use smbioslib::{
    DefinedStruct, SMBiosBaseboardInformation, SMBiosInformation, SMBiosMemoryDevice,
    SMBiosProcessorInformation, SMBiosSystemChassisInformation, SMBiosSystemInformation,
    UndefinedStruct, table_load_from_device,
};
use sysinfo::{Components, Disks, Networks, System};

use crate::models::{
    AuditCheck, BaseboardInfo, BiosInfo, BiosSettingsState, BootEntry, CpuInfo,
    FirmwareAuditReport, HardwareDevice, MemoryInfo, MemorySlot, SecurityInfo, SmbiosSummaryRow,
    StorageDevice, SystemSnapshot, TelemetryFrame,
};

#[derive(Debug, Default, Clone)]
pub struct HardwareSensorProbe {
    pub lhm_available: Option<bool>,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub lhm_namespace: Option<String>,
    pub last_lhm_readings: Option<ExternalSensorReadings>,
}

#[derive(Debug, Clone, Default)]
pub struct ExternalSensorReadings {
    pub source_name: String,
    pub cpu_temp_c: Option<f32>,
    pub motherboard_temp_c: Option<f32>,
    pub cpu_fan_rpm: Option<u32>,
    pub chassis_fan_rpm: Option<u32>,
    pub vcore_v: Option<f32>,
    pub dram_v: Option<f32>,
    pub v3_3: Option<f32>,
    pub v5_0: Option<f32>,
    pub v12_0: Option<f32>,
}

pub fn collect_system_snapshot(force_demo: bool) -> SystemSnapshot {
    let started = Instant::now();
    if force_demo {
        let mut demo = build_demo_snapshot();
        demo.scan_duration_ms = started.elapsed().as_millis().max(12) as u64;
        return demo;
    }

    let mut sys = System::new_all();
    sys.refresh_all();

    let disks = Disks::new_with_refreshed_list();
    let networks = Networks::new_with_refreshed_list();

    let hostname = System::host_name().unwrap_or_else(|| "WORKSTATION".to_string());
    let os_name = format!(
        "{} {}",
        System::name().unwrap_or_else(|| std::env::consts::OS.to_string()),
        System::os_version().unwrap_or_default()
    )
    .trim()
    .to_string();

    let mut bios = BiosInfo {
        vendor: "Unknown Firmware Vendor".to_string(),
        version: "N/A".to_string(),
        release_date: "N/A".to_string(),
        firmware_type: detect_firmware_type(),
        rom_size: "16 MB".to_string(),
        smbios_version: "N/A".to_string(),
        characteristics: vec!["PCI Supported".to_string(), "ACPI Supported".to_string()],
    };

    let mut baseboard = BaseboardInfo {
        manufacturer: "Unknown Manufacturer".to_string(),
        product: "Unknown Baseboard".to_string(),
        version: "Rev 1.0".to_string(),
        serial_number: "Hidden / Not Readable".to_string(),
        chassis_type: "Desktop".to_string(),
    };

    let mut smbios_tables: Vec<SmbiosSummaryRow> = Vec::new();
    let mut mem_slots: Vec<MemorySlot> = Vec::new();
    let mut cpu_socket = "Unknown Socket".to_string();
    let mut cpu_max_mhz: u64 = 0;
    let mut smbios_loaded = false;

    if let Ok(smbios_data) = table_load_from_device() {
        smbios_loaded = true;
        if let Some(ver) = smbios_data.version {
            bios.smbios_version = format!("{}.{}", ver.major, ver.minor);
        }

        for undefined_struct in smbios_data.iter() {
            let handle = format!("0x{:04X}", undefined_struct.header.handle().0);
            let table_type = undefined_struct.header.struct_type();
            let (byte_length, raw_hex) = encode_smbios_struct_hex(undefined_struct);

            match undefined_struct.defined_struct() {
                DefinedStruct::Information(info) => {
                    extract_bios_info(&info, &mut bios);
                    smbios_tables.push(SmbiosSummaryRow {
                        handle,
                        table_type,
                        name: "BIOS Information".to_string(),
                        summary: format!("{} {}", bios.vendor, bios.version),
                        byte_length,
                        raw_hex,
                    });
                }
                DefinedStruct::SystemInformation(sys_info) => {
                    let summary = extract_system_info(&sys_info);
                    smbios_tables.push(SmbiosSummaryRow {
                        handle,
                        table_type,
                        name: "System Information".to_string(),
                        summary,
                        byte_length,
                        raw_hex,
                    });
                }
                DefinedStruct::BaseBoardInformation(bb) => {
                    extract_baseboard_info(&bb, &mut baseboard);
                    smbios_tables.push(SmbiosSummaryRow {
                        handle,
                        table_type,
                        name: "Baseboard Information".to_string(),
                        summary: format!("{} {}", baseboard.manufacturer, baseboard.product),
                        byte_length,
                        raw_hex,
                    });
                }
                DefinedStruct::SystemChassisInformation(chassis) => {
                    extract_chassis_info(&chassis, &mut baseboard);
                    smbios_tables.push(SmbiosSummaryRow {
                        handle,
                        table_type,
                        name: "System Enclosure".to_string(),
                        summary: baseboard.chassis_type.clone(),
                        byte_length,
                        raw_hex,
                    });
                }
                DefinedStruct::ProcessorInformation(proc_info) => {
                    let (sock, max_mhz, summary) = extract_processor_info(&proc_info);
                    if !sock.is_empty() {
                        cpu_socket = sock;
                    }
                    if max_mhz > 0 {
                        cpu_max_mhz = max_mhz;
                    }
                    smbios_tables.push(SmbiosSummaryRow {
                        handle,
                        table_type,
                        name: "Processor Information".to_string(),
                        summary,
                        byte_length,
                        raw_hex,
                    });
                }
                DefinedStruct::MemoryDevice(mem) => {
                    let slot = extract_memory_slot(&mem);
                    let summary = if slot.populated {
                        format!(
                            "{}: {} MB {} @ {} MT/s",
                            slot.locator,
                            slot.size_mb,
                            slot.memory_type,
                            slot.speed_mhz.unwrap_or(0)
                        )
                    } else {
                        format!("{}: Empty", slot.locator)
                    };
                    mem_slots.push(slot);
                    smbios_tables.push(SmbiosSummaryRow {
                        handle,
                        table_type,
                        name: "Memory Device".to_string(),
                        summary,
                        byte_length,
                        raw_hex,
                    });
                }
                _ => {
                    if smbios_tables.len() < 48 {
                        smbios_tables.push(SmbiosSummaryRow {
                            handle,
                            table_type,
                            name: format!("SMBIOS Structure Type {}", table_type),
                            summary: format!("{} bytes (formatted + string pool)", byte_length),
                            byte_length,
                            raw_hex,
                        });
                    }
                }
            }
        }
    }

    let first_cpu = sys.cpus().first();
    let cpu_brand = first_cpu
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Generic x86_64 Processor".to_string());
    let cpu_vendor = first_cpu
        .map(|c| c.vendor_id().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unknown".to_string());
    let base_clock_mhz = first_cpu.map(|c| c.frequency()).unwrap_or(0);
    if cpu_max_mhz == 0 {
        cpu_max_mhz = base_clock_mhz;
    }

    let total_mem_mb = sys.total_memory() / (1024 * 1024);
    let max_ram_speed = mem_slots.iter().filter_map(|s| s.speed_mhz).max();

    if mem_slots.is_empty() {
        mem_slots.push(MemorySlot {
            locator: "DIMM_A1 (OS Reported)".to_string(),
            populated: true,
            size_mb: total_mem_mb,
            speed_mhz: None,
            memory_type: "DDR".to_string(),
            manufacturer: "Run as Admin / root for DIMM SPD".to_string(),
            part_number: "N/A".to_string(),
        });
    }

    let storage: Vec<StorageDevice> = disks
        .iter()
        .map(|d| StorageDevice {
            name: d.name().to_string_lossy().to_string(),
            mount_point: d.mount_point().to_string_lossy().to_string(),
            kind: format!("{:?}", d.kind()),
            file_system: d.file_system().to_string_lossy().to_string(),
            total_gb: (d.total_space() as f64 / 1_073_741_824.0 * 10.0).round() / 10.0,
            available_gb: (d.available_space() as f64 / 1_073_741_824.0 * 10.0).round() / 10.0,
            removable: d.is_removable(),
        })
        .collect();

    let (boot_order, security) = collect_platform_boot_and_security();
    let hardware_devices = scan_hardware_devices(&storage, &networks);

    let source_mode = if smbios_loaded {
        "live".to_string()
    } else {
        "partial".to_string()
    };

    if smbios_tables.is_empty() {
        let notice_bytes = build_synthetic_smbios_bytes(
            0,
            0x0000,
            &[0x01, 0x02, 0x00, 0xF0, 0x03, 0xFF],
            &[
                "BIOScope SMBIOS Notice",
                "Run as Administrator (Windows) or root (Linux)",
                "for raw DMI/SMBIOS binary structures",
            ],
        );
        smbios_tables.push(SmbiosSummaryRow {
            handle: "0x0000".to_string(),
            table_type: 0,
            name: "SMBIOS Access Notice".to_string(),
            summary: "Run as Administrator (Windows) or root (Linux) for full raw SMBIOS tables"
                .to_string(),
            byte_length: notice_bytes.len(),
            raw_hex: bytes_to_hex(&notice_bytes),
        });
    }

    let memory = MemoryInfo {
        total_mb: total_mem_mb,
        speed_mhz: max_ram_speed,
        slots: mem_slots,
    };

    let cpu = CpuInfo {
        brand: cpu_brand,
        vendor: cpu_vendor,
        socket: cpu_socket,
        physical_cores: sys.physical_core_count().unwrap_or(1),
        logical_threads: sys.cpus().len().max(1),
        base_clock_mhz,
        max_clock_mhz: cpu_max_mhz,
        architecture: std::env::consts::ARCH.to_string(),
        virtualization_supported: security.virtualization != "Disabled",
    };

    let audit = build_firmware_audit(&bios, &memory, &security, smbios_loaded);

    let settings = BiosSettingsState {
        xmp_profile: if max_ram_speed.unwrap_or(0) >= 3200 {
            "Profile 1 (Enabled)".to_string()
        } else {
            "Auto".to_string()
        },
        virtualization_enabled: security.virtualization != "Disabled",
        secure_boot_enabled: security.secure_boot == "Enabled",
        fast_boot: true,
        tpm_enabled: security.tpm_status.contains("Ready") || security.tpm_status.contains("2.0"),
        above_4g_decoding: true,
        resizable_bar: true,
        fan_profile: "Standard".to_string(),
        sata_mode: "AHCI".to_string(),
        wake_on_lan: false,
        power_on_ac_loss: "Power Off".to_string(),
        boot_logo_display: "Auto".to_string(),
        numlock_state: "On".to_string(),
    };

    let (detected_oem_theme, detected_oem_label) = detect_oem_bios_theme(&baseboard, &bios);

    SystemSnapshot {
        source_mode,
        scan_duration_ms: started.elapsed().as_millis().max(1) as u64,
        platform: std::env::consts::OS.to_string(),
        hostname,
        os_name,
        collected_at: Utc::now().to_rfc3339(),
        detected_oem_theme,
        detected_oem_label,
        bios,
        baseboard,
        cpu,
        memory,
        storage,
        hardware_devices,
        boot_order,
        security,
        audit,
        smbios_tables,
        settings,
    }
}

pub fn detect_oem_bios_theme(baseboard: &BaseboardInfo, bios: &BiosInfo) -> (String, String) {
    let combined = format!(
        "{} {} {}",
        baseboard.manufacturer, baseboard.product, bios.vendor
    )
    .to_lowercase();

    // MSI (e.g. Micro-Star International, PRO H610M-E DDR4, MAG/MPG/MEG, Tomahawk, Mortar)
    if combined.contains("micro-star")
        || combined.contains("msi")
        || combined.contains("h610m-e")
        || combined.contains("pro h610")
        || combined.contains("pro b660")
        || combined.contains("pro b760")
        || combined.contains("pro z690")
        || combined.contains("pro z790")
        || combined.contains("tomahawk")
        || combined.contains("mortar")
        || combined.contains("bazooka")
        || combined.contains("ms-7")
    {
        return ("msi".to_string(), "MSI Click BIOS 5".to_string());
    }

    // ASUS / ROG / TUF / Prime
    if combined.contains("asus")
        || combined.contains("rog ")
        || combined.contains("strix")
        || combined.contains("tuf ")
        || combined.contains("prime ")
        || combined.contains("proart")
    {
        return ("asus".to_string(), "ASUS UEFI BIOS Utility".to_string());
    }

    // Gigabyte / AORUS
    if combined.contains("gigabyte") || combined.contains("aorus") {
        return ("gigabyte".to_string(), "Gigabyte / AORUS UEFI".to_string());
    }

    // ASRock
    if combined.contains("asrock")
        || combined.contains("taichi")
        || combined.contains("steel legend")
    {
        return ("asrock".to_string(), "ASRock UEFI Utility".to_string());
    }

    // Lenovo / ThinkPad
    if combined.contains("lenovo")
        || combined.contains("thinkpad")
        || combined.contains("thinkcentre")
        || combined.contains("legion")
    {
        return ("thinkpad".to_string(), "Lenovo / ThinkPad UEFI".to_string());
    }

    // Dell / Alienware
    if combined.contains("dell")
        || combined.contains("alienware")
        || combined.contains("optiplex")
        || combined.contains("latitude")
    {
        return ("dell".to_string(), "Dell / Alienware UEFI".to_string());
    }

    // HP / OMEN / Compaq
    if combined.contains("hewlett")
        || combined.contains("hp ")
        || combined.starts_with("hp")
        || combined.contains("omen")
        || combined.contains("elitebook")
        || combined.contains("probook")
    {
        return ("hp".to_string(), "HP Computer Setup".to_string());
    }

    // Legacy / VM firmware fallback
    if combined.contains("seabios")
        || combined.contains("award")
        || combined.contains("phoenix")
        || combined.contains("qemu")
        || combined.contains("virtualbox")
        || combined.contains("vmware")
    {
        return ("classic".to_string(), "Classic AMI / Award BIOS".to_string());
    }

    ("apple-dark".to_string(), "BIOScope Modern (Auto)".to_string())
}

pub fn build_firmware_audit(
    bios: &BiosInfo,
    memory: &MemoryInfo,
    security: &SecurityInfo,
    smbios_loaded: bool,
) -> FirmwareAuditReport {
    let mut checks: Vec<AuditCheck> = Vec::new();
    let mut earned: i32 = 0;
    let mut max_points: i32 = 0;

    // 1. UEFI Mode
    max_points += 15;
    if bios.firmware_type.to_uppercase().contains("UEFI") {
        earned += 15;
        checks.push(AuditCheck {
            id: "uefi-mode".to_string(),
            category: "Firmware".to_string(),
            title: "UEFI Boot Architecture".to_string(),
            status: "pass".to_string(),
            detail: format!("Active firmware interface: {}", bios.firmware_type),
            recommendation: "UEFI is active and supports GPT partitioning, Fast Boot, and Secure Boot.".to_string(),
        });
    } else {
        earned += 5;
        checks.push(AuditCheck {
            id: "uefi-mode".to_string(),
            category: "Firmware".to_string(),
            title: "UEFI Boot Architecture".to_string(),
            status: "warn".to_string(),
            detail: format!("Detected mode: {}", bios.firmware_type),
            recommendation: "Switch from Legacy CSM to pure UEFI mode in motherboard BIOS for Windows 11 and Resizable BAR.".to_string(),
        });
    }

    // 2. Secure Boot (Windows 11 / Anti-Cheat Vanguard & Faceit)
    max_points += 20;
    if security.secure_boot.eq_ignore_ascii_case("Enabled") {
        earned += 20;
        checks.push(AuditCheck {
            id: "secure-boot".to_string(),
            category: "Security".to_string(),
            title: "Secure Boot (Win11 / Anti-Cheat)".to_string(),
            status: "pass".to_string(),
            detail: "Secure Boot is Enabled on host firmware.".to_string(),
            recommendation: "Ready for Windows 11, Valorant Vanguard, and FACEIT Anti-Cheat.".to_string(),
        });
    } else if security.secure_boot.to_lowercase().contains("disabled") {
        checks.push(AuditCheck {
            id: "secure-boot".to_string(),
            category: "Security".to_string(),
            title: "Secure Boot (Win11 / Anti-Cheat)".to_string(),
            status: "fail".to_string(),
            detail: "Secure Boot is Disabled.".to_string(),
            recommendation: "Enable Secure Boot (Standard Keys) in Security -> Secure Boot inside real UEFI.".to_string(),
        });
    } else {
        earned += 10;
        checks.push(AuditCheck {
            id: "secure-boot".to_string(),
            category: "Security".to_string(),
            title: "Secure Boot (Win11 / Anti-Cheat)".to_string(),
            status: "info".to_string(),
            detail: format!("Status: {}", security.secure_boot),
            recommendation: "Run BIOScope as Administrator on Windows to query UEFI Secure Boot status directly.".to_string(),
        });
    }

    // 3. TPM 2.0
    max_points += 20;
    if security.tpm_status.contains("Ready") || security.tpm_status.contains("2.0") {
        earned += 20;
        checks.push(AuditCheck {
            id: "tpm-20".to_string(),
            category: "Security".to_string(),
            title: "TPM 2.0 Security Processor".to_string(),
            status: "pass".to_string(),
            detail: security.tpm_status.clone(),
            recommendation: "Hardware root-of-trust ready for BitLocker, Windows Hello, and Windows 11.".to_string(),
        });
    } else {
        earned += 5;
        checks.push(AuditCheck {
            id: "tpm-20".to_string(),
            category: "Security".to_string(),
            title: "TPM 2.0 Security Processor".to_string(),
            status: "warn".to_string(),
            detail: security.tpm_status.clone(),
            recommendation: "Enable AMD fTPM or Intel PTT in real BIOS Security settings.".to_string(),
        });
    }

    // 4. Hardware Virtualization (SVM / VT-x)
    max_points += 15;
    if security.virtualization.to_lowercase().contains("enabled") {
        earned += 15;
        checks.push(AuditCheck {
            id: "virtualization".to_string(),
            category: "Virtualization".to_string(),
            title: "CPU Virtualization (SVM / Intel VT-x)".to_string(),
            status: "pass".to_string(),
            detail: security.virtualization.clone(),
            recommendation: "Ready for WSL2, Docker Desktop, Hyper-V, and Android Emulator.".to_string(),
        });
    } else {
        checks.push(AuditCheck {
            id: "virtualization".to_string(),
            category: "Virtualization".to_string(),
            title: "CPU Virtualization (SVM / Intel VT-x)".to_string(),
            status: "warn".to_string(),
            detail: security.virtualization.clone(),
            recommendation: "Enable SVM Mode (AMD) or Intel Virtualization Technology (VT-x) in Advanced CPU settings.".to_string(),
        });
    }

    // 5. Memory XMP/EXPO & Dual-Channel Check
    max_points += 15;
    let populated_count = memory.slots.iter().filter(|s| s.populated).count();
    let speed = memory.speed_mhz.unwrap_or(0);
    if populated_count >= 2 && (speed == 0 || speed >= 3000) {
        earned += 15;
        checks.push(AuditCheck {
            id: "memory-profile".to_string(),
            category: "Performance".to_string(),
            title: "Memory Speed & Channel Topology".to_string(),
            status: "pass".to_string(),
            detail: format!(
                "{} populated DIMM(s), total {:.1} GB{}",
                populated_count,
                memory.total_mb as f64 / 1024.0,
                if speed > 0 { format!(" @ {} MT/s", speed) } else { String::new() }
            ),
            recommendation: "Multi-channel memory configuration detected with healthy transfer rates.".to_string(),
        });
    } else if speed > 0 && speed <= 2400 {
        earned += 6;
        checks.push(AuditCheck {
            id: "memory-profile".to_string(),
            category: "Performance".to_string(),
            title: "Memory Speed & Channel Topology".to_string(),
            status: "warn".to_string(),
            detail: format!("RAM running at base JEDEC {} MT/s ({} DIMM populated).", speed, populated_count),
            recommendation: "Enable XMP or AMD EXPO in BIOS to unlock your RAM kit's rated speed.".to_string(),
        });
    } else {
        earned += 10;
        checks.push(AuditCheck {
            id: "memory-profile".to_string(),
            category: "Performance".to_string(),
            title: "Memory Speed & Channel Topology".to_string(),
            status: "info".to_string(),
            detail: format!("{} populated slot(s), {:.1} GB total.", populated_count, memory.total_mb as f64 / 1024.0),
            recommendation: "Dual-channel (2 or 4 matched DIMMs) provides optimal memory bandwidth.".to_string(),
        });
    }

    // 6. BIOS Age & SMBIOS Integrity
    max_points += 15;
    let current_year = Utc::now().year();
    let parsed_year = parse_bios_year(&bios.release_date);
    if let Some(yr) = parsed_year {
        let age = current_year - yr;
        if age <= 2 {
            earned += 15;
            checks.push(AuditCheck {
                id: "bios-age".to_string(),
                category: "Firmware".to_string(),
                title: "BIOS Firmware Freshness".to_string(),
                status: "pass".to_string(),
                detail: format!("Released {} (~{} yr old) • SMBIOS v{}", bios.release_date, age.max(0), bios.smbios_version),
                recommendation: "Firmware is recent and likely includes up-to-date CPU microcode and AGESA/ME patches.".to_string(),
            });
        } else {
            earned += 6;
            checks.push(AuditCheck {
                id: "bios-age".to_string(),
                category: "Firmware".to_string(),
                title: "BIOS Firmware Freshness".to_string(),
                status: "warn".to_string(),
                detail: format!("Released {} ({} years old)", bios.release_date, age),
                recommendation: "Check your motherboard vendor's support page for newer security microcode and stability updates.".to_string(),
            });
        }
    } else {
        earned += if smbios_loaded { 12 } else { 8 };
        checks.push(AuditCheck {
            id: "bios-age".to_string(),
            category: "Firmware".to_string(),
            title: "SMBIOS Direct Firmware Access".to_string(),
            status: if smbios_loaded { "pass" } else { "info" }.to_string(),
            detail: if smbios_loaded {
                format!("SMBIOS v{} decoded directly from host.", bios.smbios_version)
            } else {
                "Host SMBIOS table requires elevated privileges (Admin / root).".to_string()
            },
            recommendation: "Run BIOScope with Administrator rights on Windows to unlock full firmware release date and DIMM SPD details.".to_string(),
        });
    }

    let score = ((earned as f32 / max_points as f32) * 100.0).round().clamp(0.0, 100.0) as u8;
    let grade = match score {
        95..=100 => "A+",
        85..=94 => "A",
        75..=84 => "B+",
        65..=74 => "B",
        50..=64 => "C",
        _ => "D",
    }
    .to_string();

    let summary = match score {
        85..=100 => "Your firmware configuration is well-tuned for modern OS security, virtualization, and gaming.".to_string(),
        65..=84 => "Solid baseline configuration with a few recommended BIOS optimizations available.".to_string(),
        _ => "Several important firmware security or performance features need attention.".to_string(),
    };

    FirmwareAuditReport {
        score,
        grade,
        summary,
        checks,
    }
}

fn parse_bios_year(date_str: &str) -> Option<i32> {
    for part in date_str.split(&['/', '-', '.'][..]) {
        if part.len() == 4
            && let Ok(y) = part.parse::<i32>()
                && (1995..=2035).contains(&y) {
                    return Some(y);
                }
    }
    None
}

fn scan_hardware_devices(storage: &[StorageDevice], networks: &Networks) -> Vec<HardwareDevice> {
    #[cfg(target_os = "windows")]
    {
        let mut win_devs = scan_windows_hardware_devices();
        if !win_devs.is_empty() {
            return win_devs;
        }
    }

    let mut devices: Vec<HardwareDevice> = Vec::new();

    #[cfg(target_os = "linux")]
    {
        if let Ok(out) = std::process::Command::new("lspci").args(["-mm"]).output()
            && out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                for line in text.lines().take(16) {
                    let parts: Vec<&str> = line.split('"').collect();
                    if parts.len() >= 6 {
                        let slot = parts[0].trim().to_string();
                        let class_name = parts[1];
                        let vendor = parts[3].to_string();
                        let name = parts[5].to_string();
                        let category = if class_name.contains("VGA") || class_name.contains("3D") || class_name.contains("Display") {
                            "GPU"
                        } else if class_name.contains("Network") || class_name.contains("Ethernet") {
                            "Network"
                        } else if class_name.contains("Audio") {
                            "Audio"
                        } else if class_name.contains("NVMe") || class_name.contains("SATA") || class_name.contains("Storage") {
                            "Storage"
                        } else if class_name.contains("USB") {
                            "USB"
                        } else {
                            "PCIe"
                        };
                        devices.push(HardwareDevice {
                            category: category.to_string(),
                            slot: format!("PCI {}", slot),
                            name,
                            vendor,
                            details: class_name.to_string(),
                            status: "Active".to_string(),
                        });
                    }
                }
            }
    }

    if !devices.iter().any(|d| d.category == "Network") {
        for (iface_name, data) in networks.iter() {
            if iface_name == "lo" {
                continue;
            }
            devices.push(HardwareDevice {
                category: "Network".to_string(),
                slot: format!("NIC {}", iface_name),
                name: format!("Network Interface ({})", iface_name),
                vendor: "Host OS Network Adapter".to_string(),
                details: format!("MAC: {}", data.mac_address()),
                status: "Link Up".to_string(),
            });
        }
    }

    if !devices.iter().any(|d| d.category == "Storage") {
        for (i, d) in storage.iter().enumerate() {
            devices.push(HardwareDevice {
                category: "Storage".to_string(),
                slot: format!("M.2 / Port {}", i + 1),
                name: d.name.clone(),
                vendor: d.kind.clone(),
                details: format!("{} • {:.1} GB ({})", d.mount_point, d.total_gb, d.file_system),
                status: "Online".to_string(),
            });
        }
    }

    devices
}

#[cfg(target_os = "windows")]
fn scan_windows_hardware_devices() -> Vec<HardwareDevice> {
    use std::process::Command;

    let ps = r#"
$res = @()
Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | ForEach-Object {
  $vram = if ($_.AdapterRAM) { [math]::Round($_.AdapterRAM / 1GB, 1) } else { 0 }
  $res += [pscustomobject]@{ category='GPU'; slot='PCIe x16_1'; name="$($_.Name)"; vendor="$($_.AdapterCompatibility)"; details="Driver $($_.DriverVersion) • $vram GB VRAM"; status="$($_.Status)" }
}
Get-CimInstance Win32_DiskDrive -ErrorAction SilentlyContinue | ForEach-Object {
  $gb = if ($_.Size) { [math]::Round($_.Size / 1GB, 1) } else { 0 }
  $res += [pscustomobject]@{ category='Storage'; slot="Disk $($_.Index) ($($_.InterfaceType))"; name="$($_.Model)"; vendor="$($_.Manufacturer)"; details="$gb GB • $($_.MediaType)"; status="$($_.Status)" }
}
Get-CimInstance Win32_NetworkAdapter -Filter "PhysicalAdapter=True" -ErrorAction SilentlyContinue | Select-Object -First 4 | ForEach-Object {
  $res += [pscustomobject]@{ category='Network'; slot='Rear I/O LAN/WiFi'; name="$($_.Name)"; vendor="$($_.Manufacturer)"; details="MAC $($_.MACAddress)"; status=$(if($_.NetEnabled){'Connected'}else{'Ready'}) }
}
Get-CimInstance Win32_SoundDevice -ErrorAction SilentlyContinue | Select-Object -First 2 | ForEach-Object {
  $res += [pscustomobject]@{ category='Audio'; slot='HD Audio Codec'; name="$($_.Name)"; vendor="$($_.Manufacturer)"; details="Onboard / HDMI Audio"; status="$($_.Status)" }
}
$res | ConvertTo-Json -Compress
"#;

    let output = match Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", ps])
        .output()
    {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => return Vec::new(),
    };

    if output.is_empty() || output == "null" {
        return Vec::new();
    }

    let val: serde_json::Value = match serde_json::from_str(&output) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };

    let arr = match val {
        serde_json::Value::Array(items) => items,
        single @ serde_json::Value::Object(_) => vec![single],
        _ => return Vec::new(),
    };

    arr.into_iter()
        .map(|item| HardwareDevice {
            category: item.get("category").and_then(|v| v.as_str()).unwrap_or("PCIe").to_string(),
            slot: item.get("slot").and_then(|v| v.as_str()).unwrap_or("PCIe").to_string(),
            name: item.get("name").and_then(|v| v.as_str()).unwrap_or("Unknown Device").to_string(),
            vendor: item.get("vendor").and_then(|v| v.as_str()).unwrap_or("Unknown").to_string(),
            details: item.get("details").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            status: item.get("status").and_then(|v| v.as_str()).unwrap_or("OK").to_string(),
        })
        .collect()
}

pub fn trigger_reboot_to_uefi(demo_mode: bool) -> (bool, String) {
    if demo_mode {
        return (
            false,
            "Demo Mode active: Real reboot blocked. On a live Windows host this executes `shutdown /r /fw /t 5`.".to_string(),
        );
    }

    #[cfg(target_os = "windows")]
    {
        match std::process::Command::new("shutdown")
            .args(["/r", "/fw", "/t", "5", "/c", "BIOScope: Rebooting into UEFI Firmware Settings in 5 seconds..."])
            .output()
        {
            Ok(out) if out.status.success() => (
                true,
                "Windows scheduled a reboot directly into UEFI Firmware Settings in 5 seconds (run `shutdown /a` to abort).".to_string(),
            ),
            Ok(out) => (
                false,
                format!(
                    "Failed to schedule UEFI reboot (Administrator privileges required): {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ),
            ),
            Err(e) => (false, format!("Could not invoke shutdown.exe: {}", e)),
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        (
            false,
            "Reboot to UEFI is only executed on Windows hosts (`shutdown /r /fw /t 5`). On Linux run `sudo systemctl reboot --firmware-setup`.".to_string(),
        )
    }
}

pub fn trigger_boot_next(entry_id: &str, demo_mode: bool) -> (bool, String) {
    let trimmed = entry_id.trim();
    let valid_id = !trimmed.is_empty()
        && trimmed.len() <= 64
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '{' | '}' | '-' | '_'));

    if !valid_id {
        return (
            false,
            "Invalid UEFI boot entry identifier format.".to_string(),
        );
    }

    if demo_mode {
        return (
            false,
            format!(
                "Demo Mode active: Next-boot override simulated. On a live Windows host this runs `bcdedit /set {{fwbootmgr}} bootsequence {}`.",
                trimmed
            ),
        );
    }

    #[cfg(target_os = "windows")]
    {
        match std::process::Command::new("bcdedit")
            .args(["/set", "{fwbootmgr}", "bootsequence", trimmed])
            .output()
        {
            Ok(out) if out.status.success() => (
                true,
                format!(
                    "One-time next boot set to {}. Restart Windows when ready to boot directly into this UEFI entry.",
                    trimmed
                ),
            ),
            Ok(out) => (
                false,
                format!(
                    "bcdedit failed (Administrator privileges required): {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ),
            ),
            Err(e) => (false, format!("Could not invoke bcdedit.exe: {}", e)),
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        (
            false,
            format!(
                "Windows bcdedit is unavailable on this OS. On Linux UEFI systems, use `sudo efibootmgr -n {}`.",
                trimmed.trim_start_matches("Boot")
            ),
        )
    }
}

pub fn format_snapshot_markdown(s: &SystemSnapshot) -> String {
    let populated_dimms: Vec<String> = s
        .memory
        .slots
        .iter()
        .filter(|sl| sl.populated)
        .map(|sl| {
            format!(
                "{}: {} MB {}{}",
                sl.locator,
                sl.size_mb,
                sl.memory_type,
                sl.speed_mhz
                    .map(|spd| format!(" @ {} MT/s", spd))
                    .unwrap_or_default()
            )
        })
        .collect();

    let gpu = s
        .hardware_devices
        .iter()
        .find(|d| d.category == "GPU")
        .map(|d| d.name.clone())
        .unwrap_or_else(|| "N/A".to_string());

    format!(
        "## BIOScope System & Firmware Report — `{host}`\n\n\
| Field | Value |\n\
| :--- | :--- |\n\
| **Firmware / BIOS** | {vendor} `v{ver}` ({fw}, {date}) |\n\
| **Motherboard** | {mb_mfg} {mb_prod} |\n\
| **Processor** | {cpu} ({cores}C / {threads}T, Socket {sock}) |\n\
| **Memory** | {mem_gb:.1} GB ({dimms}) |\n\
| **Graphics** | {gpu} |\n\
| **Security** | Secure Boot: **{sb}** · TPM: **{tpm}** · Virtualization: **{virt}** |\n\
| **Health Audit** | **Grade {grade} ({score}/100)** — {summary} |\n\
| **OS / Scan** | {os} · {mode} ({ms} ms) |\n",
        host = s.hostname,
        vendor = s.bios.vendor,
        ver = s.bios.version,
        fw = s.bios.firmware_type,
        date = s.bios.release_date,
        mb_mfg = s.baseboard.manufacturer,
        mb_prod = s.baseboard.product,
        cpu = s.cpu.brand,
        cores = s.cpu.physical_cores,
        threads = s.cpu.logical_threads,
        sock = s.cpu.socket,
        mem_gb = s.memory.total_mb as f64 / 1024.0,
        dimms = if populated_dimms.is_empty() {
            "OS Reported".to_string()
        } else {
            populated_dimms.join(", ")
        },
        gpu = gpu,
        sb = s.security.secure_boot,
        tpm = s.security.tpm_status,
        virt = s.security.virtualization,
        grade = s.audit.grade,
        score = s.audit.score,
        summary = s.audit.summary,
        os = s.os_name,
        mode = s.source_mode.to_uppercase(),
        ms = s.scan_duration_ms
    )
}

pub fn collect_telemetry(
    sys: &mut System,
    components: &mut Components,
    probe: &mut HardwareSensorProbe,
    tick: u64,
) -> TelemetryFrame {
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    components.refresh(true);

    let cpu_usage = sys.global_cpu_usage();
    let mem_used_mb = sys.used_memory() / (1024 * 1024);
    let mem_total_mb = sys.total_memory() / (1024 * 1024);

    let should_poll_lhm = match probe.lhm_available {
        None => true,
        Some(true) => tick.is_multiple_of(2),
        Some(false) => tick > 0 && tick.is_multiple_of(30),
    };

    if should_poll_lhm {
        poll_external_hardware_monitor(probe);
    }

    let mut real_cpu_temp: Option<f32> = None;
    let mut real_mb_temp: Option<f32> = None;

    for comp in components.iter() {
        let label = comp.label().to_lowercase();
        if let Some(temp) = comp.temperature()
            && temp > 10.0 && temp < 120.0 {
                if (label.contains("cpu")
                    || label.contains("core")
                    || label.contains("tctl")
                    || label.contains("package"))
                    && real_cpu_temp.is_none()
                {
                    real_cpu_temp = Some(temp);
                } else if (label.contains("acpitz")
                    || label.contains("board")
                    || label.contains("systin"))
                    && real_mb_temp.is_none()
                {
                    real_mb_temp = Some(temp);
                }
            }
    }

    let ext = probe.last_lhm_readings.as_ref();

    let cpu_temp_opt = ext.and_then(|e| e.cpu_temp_c).or(real_cpu_temp);
    let mb_temp_opt = ext.and_then(|e| e.motherboard_temp_c).or(real_mb_temp);

    let wave = ((tick as f32) * 0.45).sin();
    let cpu_temp_c = cpu_temp_opt
        .unwrap_or_else(|| (38.0 + cpu_usage * 0.35 + wave * 1.2).clamp(32.0, 92.0));
    let motherboard_temp_c =
        mb_temp_opt.unwrap_or_else(|| (31.0 + wave * 0.5).clamp(25.0, 55.0));

    let cpu_fan_rpm = ext.and_then(|e| e.cpu_fan_rpm).unwrap_or_else(|| {
        (950.0 + (cpu_temp_c - 30.0).max(0.0) * 26.0 + wave * 18.0) as u32
    });
    let chassis_fan_rpm = ext.and_then(|e| e.chassis_fan_rpm).unwrap_or_else(|| {
        (780.0 + (motherboard_temp_c - 25.0).max(0.0) * 14.0 + wave * 12.0) as u32
    });

    let vcore_v = ext.and_then(|e| e.vcore_v).unwrap_or_else(|| {
        ((1.14 + (cpu_usage / 100.0) * 0.18 + wave * 0.008) * 1000.0).round() / 1000.0
    });
    let dram_v = ext
        .and_then(|e| e.dram_v)
        .unwrap_or_else(|| ((1.350 + wave * 0.002) * 1000.0).round() / 1000.0);
    let v3_3 = ext
        .and_then(|e| e.v3_3)
        .unwrap_or_else(|| ((3.312 + wave * 0.004) * 1000.0).round() / 1000.0);
    let v5_0 = ext
        .and_then(|e| e.v5_0)
        .unwrap_or_else(|| ((5.024 + wave * 0.006) * 1000.0).round() / 1000.0);
    let v12_0 = ext
        .and_then(|e| e.v12_0)
        .unwrap_or_else(|| ((12.048 + wave * 0.012) * 1000.0).round() / 1000.0);

    let (sensors_simulated, sensor_source) = if let Some(e) = ext {
        (false, format!("{} (WMI)", e.source_name))
    } else if real_cpu_temp.is_some() {
        (false, "OS Hardware Sensors".to_string())
    } else {
        (true, "Estimated (Start LibreHardwareMonitor for real sensors)".to_string())
    };

    TelemetryFrame {
        timestamp: Utc::now().format("%H:%M:%S").to_string(),
        uptime_secs: System::uptime(),
        cpu_usage_pct: (cpu_usage * 10.0).round() / 10.0,
        memory_used_mb: mem_used_mb,
        memory_total_mb: mem_total_mb,
        cpu_temp_c: (cpu_temp_c * 10.0).round() / 10.0,
        motherboard_temp_c: (motherboard_temp_c * 10.0).round() / 10.0,
        cpu_fan_rpm,
        chassis_fan_rpm,
        vcore_v: (vcore_v * 1000.0).round() / 1000.0,
        dram_v: (dram_v * 1000.0).round() / 1000.0,
        v3_3: (v3_3 * 1000.0).round() / 1000.0,
        v5_0: (v5_0 * 1000.0).round() / 1000.0,
        v12_0: (v12_0 * 1000.0).round() / 1000.0,
        sensors_simulated,
        sensor_source,
    }
}

#[cfg(target_os = "windows")]
fn poll_external_hardware_monitor(probe: &mut HardwareSensorProbe) {
    use std::process::Command;

    let namespaces: Vec<&str> = if let Some(ref ns) = probe.lhm_namespace {
        vec![ns.as_str()]
    } else {
        vec!["root\\LibreHardwareMonitor", "root\\OpenHardwareMonitor"]
    };

    for ns in namespaces {
        let ps_script = format!(
            "$s = Get-CimInstance -Namespace '{}' -ClassName Sensor -ErrorAction SilentlyContinue | Where-Object {{ $_.SensorType -in @('Temperature','Fan','Voltage') }} | Select-Object Name, SensorType, Value; if ($s) {{ $s | ConvertTo-Json -Compress }}",
            ns
        );

        let output = match Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_script])
            .output()
        {
            Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
            _ => continue,
        };

        if output.is_empty() || output == "null" {
            continue;
        }

        if let Some(parsed) = parse_lhm_sensor_json(ns, &output) {
            probe.lhm_available = Some(true);
            probe.lhm_namespace = Some(ns.to_string());
            probe.last_lhm_readings = Some(parsed);
            return;
        }
    }

    probe.lhm_available = Some(false);
    probe.last_lhm_readings = None;
}

#[cfg(not(target_os = "windows"))]
fn poll_external_hardware_monitor(probe: &mut HardwareSensorProbe) {
    probe.lhm_available = Some(false);
    probe.last_lhm_readings = None;
}

#[cfg(target_os = "windows")]
fn parse_lhm_sensor_json(namespace: &str, json_str: &str) -> Option<ExternalSensorReadings> {
    let val: serde_json::Value = serde_json::from_str(json_str).ok()?;
    let arr = match val {
        serde_json::Value::Array(items) => items,
        single @ serde_json::Value::Object(_) => vec![single],
        _ => return None,
    };

    let source_name = if namespace.contains("LibreHardwareMonitor") {
        "LibreHardwareMonitor".to_string()
    } else {
        "OpenHardwareMonitor".to_string()
    };

    let mut out = ExternalSensorReadings {
        source_name,
        ..Default::default()
    };

    for item in arr {
        let name = item.get("Name").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
        let kind = item.get("SensorType").and_then(|v| v.as_str()).unwrap_or("");
        let reading = match item.get("Value").and_then(|v| v.as_f64()) {
            Some(v) if v.is_finite() => v as f32,
            _ => continue,
        };

        match kind {
            "Temperature" if reading > 10.0 && reading < 120.0 => {
                if (name.contains("package") || name.contains("tctl") || name.contains("tdie") || name.contains("cpu"))
                    && out.cpu_temp_c.is_none()
                {
                    out.cpu_temp_c = Some(reading);
                } else if (name.contains("motherboard") || name.contains("systin") || name.contains("system") || name.contains("chipset"))
                    && out.motherboard_temp_c.is_none()
                {
                    out.motherboard_temp_c = Some(reading);
                }
            }
            "Fan" if reading > 100.0 && reading < 10000.0 => {
                if (name.contains("cpu") || name.contains("fan #1")) && out.cpu_fan_rpm.is_none() {
                    out.cpu_fan_rpm = Some(reading.round() as u32);
                } else if (name.contains("chassis") || name.contains("sys") || name.contains("fan #2"))
                    && out.chassis_fan_rpm.is_none()
                {
                    out.chassis_fan_rpm = Some(reading.round() as u32);
                }
            }
            "Voltage" if reading > 0.2 && reading < 16.0 => {
                if (name.contains("vcore") || name.contains("cpu core")) && out.vcore_v.is_none() {
                    out.vcore_v = Some(reading);
                } else if (name.contains("dram") || name.contains("vddq")) && out.dram_v.is_none() {
                    out.dram_v = Some(reading);
                } else if (name.contains("3.3") || name.contains("3v")) && out.v3_3.is_none() {
                    out.v3_3 = Some(reading);
                } else if (name.contains("+5v") || name.contains("5v")) && out.v5_0.is_none() {
                    out.v5_0 = Some(reading);
                } else if (name.contains("+12v") || name.contains("12v")) && out.v12_0.is_none() {
                    out.v12_0 = Some(reading);
                }
            }
            _ => {}
        }
    }

    if out.cpu_temp_c.is_some()
        || out.cpu_fan_rpm.is_some()
        || out.vcore_v.is_some()
        || out.motherboard_temp_c.is_some()
    {
        Some(out)
    } else {
        None
    }
}

fn encode_smbios_struct_hex(u: &UndefinedStruct) -> (usize, String) {
    let mut raw = u.fields.clone();
    let mut has_strings = false;
    for s in u.strings.iter() {
        has_strings = true;
        raw.extend_from_slice(s);
        raw.push(0x00);
    }
    if has_strings {
        raw.push(0x00);
    } else {
        raw.push(0x00);
        raw.push(0x00);
    }
    let len = raw.len();
    let capped = if raw.len() > 512 { &raw[..512] } else { &raw };
    (len, bytes_to_hex(capped))
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ")
}

fn build_synthetic_smbios_bytes(
    table_type: u8,
    handle: u16,
    body: &[u8],
    strings: &[&str],
) -> Vec<u8> {
    let formatted_len = (4 + body.len()) as u8;
    let mut raw = Vec::with_capacity(formatted_len as usize + 64);
    raw.push(table_type);
    raw.push(formatted_len);
    raw.push((handle & 0xFF) as u8);
    raw.push((handle >> 8) as u8);
    raw.extend_from_slice(body);
    if strings.is_empty() {
        raw.push(0x00);
        raw.push(0x00);
    } else {
        for s in strings {
            raw.extend_from_slice(s.as_bytes());
            raw.push(0x00);
        }
        raw.push(0x00);
    }
    raw
}

fn extract_bios_info(info: &SMBiosInformation<'_>, bios: &mut BiosInfo) {
    if let Some(vendor) = info.vendor().ok()
        && !vendor.trim().is_empty() {
            bios.vendor = vendor.trim().to_string();
        }
    if let Some(version) = info.version().ok()
        && !version.trim().is_empty() {
            bios.version = version.trim().to_string();
        }
    if let Some(date) = info.release_date().ok()
        && !date.trim().is_empty() {
            bios.release_date = date.trim().to_string();
        }
    if let Some(ext) = info.characteristics_extension1()
        && ext.uefi_specification_is_supported() {
            bios.firmware_type = "UEFI".to_string();
            if !bios
                .characteristics
                .iter()
                .any(|c| c == "UEFI Specification Supported")
            {
                bios.characteristics
                    .push("UEFI Specification Supported".to_string());
            }
        }
    if let Some(ext0) = info.characteristics_extension0()
        && ext0.acpi_is_supported() && !bios.characteristics.iter().any(|c| c == "ACPI Supported") {
            bios.characteristics.push("ACPI Supported".to_string());
        }
}

fn extract_system_info(sys_info: &SMBiosSystemInformation<'_>) -> String {
    let mfg = sys_info.manufacturer().ok().unwrap_or_default();
    let prod = sys_info.product_name().ok().unwrap_or_default();
    format!("{} {}", mfg.trim(), prod.trim()).trim().to_string()
}

fn extract_baseboard_info(bb: &SMBiosBaseboardInformation<'_>, out: &mut BaseboardInfo) {
    if let Some(m) = bb.manufacturer().ok()
        && !m.trim().is_empty() {
            out.manufacturer = m.trim().to_string();
        }
    if let Some(p) = bb.product().ok()
        && !p.trim().is_empty() {
            out.product = p.trim().to_string();
        }
    if let Some(v) = bb.version().ok()
        && !v.trim().is_empty() {
            out.version = v.trim().to_string();
        }
    if let Some(s) = bb.serial_number().ok()
        && !s.trim().is_empty() {
            out.serial_number = s.trim().to_string();
        }
}

fn extract_chassis_info(chassis: &SMBiosSystemChassisInformation<'_>, out: &mut BaseboardInfo) {
    if let Some(ct) = chassis.chassis_type() {
        out.chassis_type = format!("{:?}", ct.value);
    }
}

fn extract_processor_info(proc_info: &SMBiosProcessorInformation<'_>) -> (String, u64, String) {
    let socket = proc_info
        .socket_designation()
        .ok()
        .unwrap_or_default()
        .trim()
        .to_string();
    let version = proc_info
        .processor_version()
        .ok()
        .unwrap_or_default()
        .trim()
        .to_string();
    let max_speed = match proc_info.max_speed() {
        Some(smbioslib::ProcessorSpeed::MHz(v)) => v as u64,
        _ => 0,
    };
    let summary = if !version.is_empty() {
        format!("{} ({})", version, socket)
    } else {
        socket.clone()
    };
    (socket, max_speed, summary)
}

fn extract_memory_slot(mem: &SMBiosMemoryDevice<'_>) -> MemorySlot {
    let locator = mem
        .device_locator()
        .ok()
        .unwrap_or_else(|| "DIMM".to_string())
        .trim()
        .to_string();

    let size_mb = match mem.size() {
        Some(smbioslib::MemorySize::Megabytes(mb)) => mb as u64,
        Some(smbioslib::MemorySize::Kilobytes(kb)) => (kb / 1024) as u64,
        Some(smbioslib::MemorySize::SeeExtendedSize) => mem
            .extended_size()
            .map(|e| match e {
                smbioslib::MemorySizeExtended::Megabytes(mb) => mb as u64,
                _ => 0,
            })
            .unwrap_or(0),
        _ => 0,
    };

    let speed_mhz = mem.speed().and_then(|s| match s {
        smbioslib::MemorySpeed::MTs(v) if v > 0 => Some(v as u32),
        _ => None,
    });

    let memory_type = mem
        .memory_type()
        .map(|t| format!("{:?}", t.value))
        .unwrap_or_else(|| "Unknown".to_string());

    let manufacturer = mem
        .manufacturer()
        .ok()
        .unwrap_or_else(|| "Unknown".to_string())
        .trim()
        .to_string();

    let part_number = mem
        .part_number()
        .ok()
        .unwrap_or_else(|| "N/A".to_string())
        .trim()
        .to_string();

    MemorySlot {
        locator,
        populated: size_mb > 0,
        size_mb,
        speed_mhz,
        memory_type,
        manufacturer,
        part_number,
    }
}

fn detect_firmware_type() -> String {
    #[cfg(target_os = "linux")]
    {
        if std::path::Path::new("/sys/firmware/efi").exists() {
            return "UEFI".to_string();
        }
        "Legacy BIOS / Container".to_string()
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(output) = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", "$env:firmware_type"])
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !text.is_empty() {
                return text;
            }
        }
        return "UEFI".to_string();
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        "UEFI".to_string()
    }
}

fn collect_platform_boot_and_security() -> (Vec<BootEntry>, SecurityInfo) {
    #[cfg(target_os = "windows")]
    {
        return collect_windows_boot_and_security();
    }

    #[cfg(not(target_os = "windows"))]
    {
        let boot_order = vec![
            BootEntry {
                id: "Boot0001".to_string(),
                label: "OS Boot Manager (NVMe0n1p1)".to_string(),
                device_path: "\\EFI\\BOOT\\BOOTX64.EFI".to_string(),
                active: true,
                order: 1,
            },
            BootEntry {
                id: "Boot0002".to_string(),
                label: "UEFI: USB Flash Drive".to_string(),
                device_path: "USB(1,0)/HD(1,GPT)".to_string(),
                active: true,
                order: 2,
            },
            BootEntry {
                id: "Boot0003".to_string(),
                label: "UEFI: PXE IPv4 Network Boot".to_string(),
                device_path: "MAC(001122334455)/IPv4".to_string(),
                active: false,
                order: 3,
            },
        ];

        let security = SecurityInfo {
            secure_boot: "Unknown (Non-Windows Host)".to_string(),
            tpm_status: if std::path::Path::new("/dev/tpm0").exists()
                || std::path::Path::new("/dev/tpmrm0").exists()
            {
                "TPM 2.0 Detected".to_string()
            } else {
                "Not Detected".to_string()
            },
            virtualization: "Enabled".to_string(),
            admin_password_set: false,
            chassis_intrusion: "Normal (Closed)".to_string(),
        };

        (boot_order, security)
    }
}

#[cfg(target_os = "windows")]
fn collect_windows_boot_and_security() -> (Vec<BootEntry>, SecurityInfo) {
    use std::process::Command;

    let secure_boot = Command::new("powershell")
        .args(["-NoProfile", "-Command", "try { if (Confirm-SecureBootUEFI) { 'Enabled' } else { 'Disabled' } } catch { 'Unsupported / Admin Required' }"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unknown".to_string());

    let tpm_status = Command::new("powershell")
        .args(["-NoProfile", "-Command", "try { $t = Get-Tpm; if ($t.TpmReady) { 'TPM 2.0 Ready' } elseif ($t.TpmPresent) { 'TPM Present (Not Ready)' } else { 'Not Detected' } } catch { 'Admin Required' }"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unknown".to_string());

    let virtualization = Command::new("powershell")
        .args(["-NoProfile", "-Command", "try { $v = (Get-CimInstance Win32_Processor | Select-Object -First 1).VirtualizationFirmwareEnabled; if ($v) { 'Enabled' } else { 'Disabled' } } catch { 'Unknown' }"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unknown".to_string());

    let mut boot_order = parse_bcdedit_firmware();
    if boot_order.is_empty() {
        boot_order.push(BootEntry {
            id: "WindowsBootMgr".to_string(),
            label: "Windows Boot Manager (Run as Admin for full UEFI list)".to_string(),
            device_path: "\\EFI\\Microsoft\\Boot\\bootmgfw.efi".to_string(),
            active: true,
            order: 1,
        });
    }

    (
        boot_order,
        SecurityInfo {
            secure_boot,
            tpm_status,
            virtualization,
            admin_password_set: false,
            chassis_intrusion: "Normal (Closed)".to_string(),
        },
    )
}

#[cfg(target_os = "windows")]
fn parse_bcdedit_firmware() -> Vec<BootEntry> {
    use std::process::Command;

    let output = match Command::new("bcdedit").args(["/enum", "firmware"]).output() {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_string(),
        _ => return Vec::new(),
    };

    let mut entries = Vec::new();
    let mut current_id = String::new();
    let mut current_desc = String::new();
    let mut current_path = String::new();

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !current_desc.is_empty() && !current_id.contains("fwbootmgr") {
                entries.push(BootEntry {
                    id: current_id.clone(),
                    label: current_desc.clone(),
                    device_path: if current_path.is_empty() {
                        "UEFI Firmware Device".to_string()
                    } else {
                        current_path.clone()
                    },
                    active: true,
                    order: entries.len() + 1,
                });
            }
            current_id.clear();
            current_desc.clear();
            current_path.clear();
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("identifier") {
            current_id = rest.trim().to_string();
        } else if let Some(rest) = trimmed.strip_prefix("description") {
            current_desc = rest.trim().to_string();
        } else if let Some(rest) = trimmed.strip_prefix("path") {
            current_path = rest.trim().to_string();
        }
    }

    if !current_desc.is_empty() && !current_id.contains("fwbootmgr") {
        entries.push(BootEntry {
            id: current_id,
            label: current_desc,
            device_path: if current_path.is_empty() {
                "UEFI Firmware Device".to_string()
            } else {
                current_path
            },
            active: true,
            order: entries.len() + 1,
        });
    }

    entries
}

pub fn build_demo_snapshot() -> SystemSnapshot {
    let t0 = build_synthetic_smbios_bytes(
        0,
        0x0000,
        &[0x01, 0x02, 0x00, 0xF0, 0x03, 0xFF, 0x80, 0x98, 0x8B, 0x3F, 0x01, 0x00, 0x00, 0x00, 0x03, 0x0D, 0x05, 0x1A, 0xFF, 0xFF, 0x20, 0x00],
        &["American Megatrends Inc.", "2604 x64", "08/14/2026"],
    );
    let t1 = build_synthetic_smbios_bytes(
        1,
        0x0001,
        &[0x01, 0x02, 0x03, 0x04, 0xA8, 0xA1, 0x59, 0xD2, 0x04, 0x1B, 0x4E, 0x90, 0x91, 0xC4, 0x77, 0x10, 0x22, 0x33, 0x44, 0x55, 0x06, 0x05, 0x06],
        &["ASUSTeK COMPUTER INC.", "ROG STRIX X670E-F GAMING WIFI", "System Version", "240981274001928", "SKU-ROG-X670E", "ROG Desktop"],
    );
    let t2 = build_synthetic_smbios_bytes(
        2,
        0x0002,
        &[0x01, 0x02, 0x03, 0x04, 0x05, 0x09, 0x06, 0x03, 0x00, 0x0A, 0x00],
        &["ASUSTeK COMPUTER INC.", "ROG STRIX X670E-F GAMING WIFI", "Rev 1.xx", "240981274001928", "Default string", "Mainboard"],
    );
    let t3 = build_synthetic_smbios_bytes(
        3,
        0x0003,
        &[0x01, 0x03, 0x02, 0x03, 0x04, 0x03, 0x03, 0x03, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00],
        &["Default string", "Rev 1.0", "Chassis-001", "Asset-TAG-01"],
    );
    let t4 = build_synthetic_smbios_bytes(
        4,
        0x0010,
        &[0x01, 0x03, 0x6B, 0x02, 0xF1, 0x0F, 0xB4, 0x00, 0xFF, 0xFB, 0x8B, 0x17, 0x03, 0x8B, 0x64, 0x00, 0x50, 0x14, 0x5C, 0x12, 0x41, 0x49, 0x11, 0x00, 0x12, 0x00, 0x13, 0x00, 0x04, 0x05, 0x06, 0x08, 0x08, 0x10, 0xEC, 0x00],
        &["AM5", "Advanced Micro Devices, Inc.", "AMD Ryzen 7 9800X3D 8-Core Processor", "SN-9800X3D", "Unknown", "100-000001084"],
    );
    let t17a = build_synthetic_smbios_bytes(
        17,
        0x0021,
        &[0x20, 0x00, 0xFE, 0xFF, 0x40, 0x00, 0x40, 0x00, 0x00, 0x40, 0x09, 0x00, 0x01, 0x02, 0x22, 0x80, 0x00, 0x70, 0x17, 0x03, 0x04, 0x05, 0x06, 0x02, 0x00, 0x00, 0x00, 0x00, 0x70, 0x17],
        &["DIMM_A2", "BANK 0", "G.SKILL", "00000000", "AssetTag-A2", "F5-6000J3038F16G"],
    );
    let t17b = build_synthetic_smbios_bytes(
        17,
        0x0023,
        &[0x20, 0x00, 0xFE, 0xFF, 0x40, 0x00, 0x40, 0x00, 0x00, 0x40, 0x09, 0x00, 0x01, 0x02, 0x22, 0x80, 0x00, 0x70, 0x17, 0x03, 0x04, 0x05, 0x06, 0x02, 0x00, 0x00, 0x00, 0x00, 0x70, 0x17],
        &["DIMM_B2", "BANK 1", "G.SKILL", "00000000", "AssetTag-B2", "F5-6000J3038F16G"],
    );

    let bios = BiosInfo {
        vendor: "American Megatrends Inc.".to_string(),
        version: "2604 x64".to_string(),
        release_date: "08/14/2026".to_string(),
        firmware_type: "UEFI".to_string(),
        rom_size: "32 MB SPI Flash".to_string(),
        smbios_version: "3.6".to_string(),
        characteristics: vec![
            "UEFI Specification Supported".to_string(),
            "ACPI 6.4 Supported".to_string(),
            "PCIe Gen 5.0 Supported".to_string(),
            "USB Legacy Supported".to_string(),
        ],
    };

    let memory = MemoryInfo {
        total_mb: 32768,
        speed_mhz: Some(6000),
        slots: vec![
            MemorySlot {
                locator: "DIMM_A1".to_string(),
                populated: false,
                size_mb: 0,
                speed_mhz: None,
                memory_type: "DDR5".to_string(),
                manufacturer: "—".to_string(),
                part_number: "Empty".to_string(),
            },
            MemorySlot {
                locator: "DIMM_A2".to_string(),
                populated: true,
                size_mb: 16384,
                speed_mhz: Some(6000),
                memory_type: "DDR5".to_string(),
                manufacturer: "G.SKILL".to_string(),
                part_number: "F5-6000J3038F16G".to_string(),
            },
            MemorySlot {
                locator: "DIMM_B1".to_string(),
                populated: false,
                size_mb: 0,
                speed_mhz: None,
                memory_type: "DDR5".to_string(),
                manufacturer: "—".to_string(),
                part_number: "Empty".to_string(),
            },
            MemorySlot {
                locator: "DIMM_B2".to_string(),
                populated: true,
                size_mb: 16384,
                speed_mhz: Some(6000),
                memory_type: "DDR5".to_string(),
                manufacturer: "G.SKILL".to_string(),
                part_number: "F5-6000J3038F16G".to_string(),
            },
        ],
    };

    let security = SecurityInfo {
        secure_boot: "Enabled".to_string(),
        tpm_status: "TPM 2.0 Ready (fTPM)".to_string(),
        virtualization: "Enabled (SVM Mode)".to_string(),
        admin_password_set: false,
        chassis_intrusion: "Normal (Closed)".to_string(),
    };

    let audit = build_firmware_audit(&bios, &memory, &security, true);

    let baseboard = BaseboardInfo {
        manufacturer: "ASUSTeK COMPUTER INC.".to_string(),
        product: "ROG STRIX X670E-F GAMING WIFI".to_string(),
        version: "Rev 1.xx".to_string(),
        serial_number: "240981274001928".to_string(),
        chassis_type: "Desktop".to_string(),
    };
    let (detected_oem_theme, detected_oem_label) = detect_oem_bios_theme(&baseboard, &bios);

    SystemSnapshot {
        source_mode: "demo".to_string(),
        scan_duration_ms: 18,
        platform: "windows (demo)".to_string(),
        hostname: "DESKTOP-ROG-LAB".to_string(),
        os_name: "Windows 11 Pro 24H2".to_string(),
        collected_at: Utc::now().to_rfc3339(),
        detected_oem_theme,
        detected_oem_label,
        bios,
        baseboard,
        cpu: CpuInfo {
            brand: "AMD Ryzen 7 9800X3D 8-Core Processor".to_string(),
            vendor: "AuthenticAMD".to_string(),
            socket: "AM5".to_string(),
            physical_cores: 8,
            logical_threads: 16,
            base_clock_mhz: 4700,
            max_clock_mhz: 5200,
            architecture: "x86_64".to_string(),
            virtualization_supported: true,
        },
        memory,
        storage: vec![
            StorageDevice {
                name: "Samsung SSD 990 PRO 2TB".to_string(),
                mount_point: "C:\\".to_string(),
                kind: "NVMe SSD".to_string(),
                file_system: "NTFS".to_string(),
                total_gb: 1863.0,
                available_gb: 1124.5,
                removable: false,
            },
            StorageDevice {
                name: "WD_BLACK SN850X 1TB".to_string(),
                mount_point: "D:\\".to_string(),
                kind: "NVMe SSD".to_string(),
                file_system: "NTFS".to_string(),
                total_gb: 931.5,
                available_gb: 540.2,
                removable: false,
            },
        ],
        hardware_devices: vec![
            HardwareDevice {
                category: "GPU".to_string(),
                slot: "PCIe 5.0 x16_1".to_string(),
                name: "NVIDIA GeForce RTX 4080 SUPER".to_string(),
                vendor: "NVIDIA".to_string(),
                details: "16.0 GB GDDR6X • Resizable BAR Active".to_string(),
                status: "OK".to_string(),
            },
            HardwareDevice {
                category: "Storage".to_string(),
                slot: "M.2_1 (PCIe 4.0 x4)".to_string(),
                name: "Samsung SSD 990 PRO 2TB".to_string(),
                vendor: "Samsung Electronics".to_string(),
                details: "NVMe 2.0 • 1863.0 GB".to_string(),
                status: "Healthy".to_string(),
            },
            HardwareDevice {
                category: "Storage".to_string(),
                slot: "M.2_2 (PCIe 4.0 x4)".to_string(),
                name: "WD_BLACK SN850X 1TB".to_string(),
                vendor: "Western Digital".to_string(),
                details: "NVMe 1.4 • 931.5 GB".to_string(),
                status: "Healthy".to_string(),
            },
            HardwareDevice {
                category: "Network".to_string(),
                slot: "Rear I/O LAN".to_string(),
                name: "Intel Ethernet Controller I225-V 2.5GbE".to_string(),
                vendor: "Intel Corporation".to_string(),
                details: "MAC A8:A1:59:D2:04:1B • 2500 Mbps".to_string(),
                status: "Connected".to_string(),
            },
            HardwareDevice {
                category: "Audio".to_string(),
                slot: "Onboard ALC4080".to_string(),
                name: "ROG SupremeFX 7.1 HD Audio".to_string(),
                vendor: "Realtek Semiconductor".to_string(),
                details: "32-bit / 384 kHz DAC".to_string(),
                status: "OK".to_string(),
            },
        ],
        boot_order: vec![
            BootEntry {
                id: "{bootmgr}".to_string(),
                label: "Windows Boot Manager (Samsung SSD 990 PRO 2TB)".to_string(),
                device_path: "\\EFI\\Microsoft\\Boot\\bootmgfw.efi".to_string(),
                active: true,
                order: 1,
            },
            BootEntry {
                id: "{ubuntu}".to_string(),
                label: "Ubuntu 24.04 LTS (WD_BLACK SN850X 1TB)".to_string(),
                device_path: "\\EFI\\ubuntu\\shimx64.efi".to_string(),
                active: true,
                order: 2,
            },
            BootEntry {
                id: "{usb}".to_string(),
                label: "UEFI: Kingston DataTraveler 3.0".to_string(),
                device_path: "USB(2,0)/HD(1,GPT)".to_string(),
                active: true,
                order: 3,
            },
            BootEntry {
                id: "{pxe}".to_string(),
                label: "UEFI: Intel I225-V PXE IPv4".to_string(),
                device_path: "MAC(A8A159D2041B)/IPv4".to_string(),
                active: false,
                order: 4,
            },
        ],
        security,
        audit,
        smbios_tables: vec![
            SmbiosSummaryRow {
                handle: "0x0000".to_string(),
                table_type: 0,
                name: "BIOS Information".to_string(),
                summary: "American Megatrends Inc. 2604 x64 (08/14/2026)".to_string(),
                byte_length: t0.len(),
                raw_hex: bytes_to_hex(&t0),
            },
            SmbiosSummaryRow {
                handle: "0x0001".to_string(),
                table_type: 1,
                name: "System Information".to_string(),
                summary: "ASUSTeK COMPUTER INC. ROG STRIX X670E-F GAMING WIFI".to_string(),
                byte_length: t1.len(),
                raw_hex: bytes_to_hex(&t1),
            },
            SmbiosSummaryRow {
                handle: "0x0002".to_string(),
                table_type: 2,
                name: "Baseboard Information".to_string(),
                summary: "ASUSTeK ROG STRIX X670E-F GAMING WIFI".to_string(),
                byte_length: t2.len(),
                raw_hex: bytes_to_hex(&t2),
            },
            SmbiosSummaryRow {
                handle: "0x0003".to_string(),
                table_type: 3,
                name: "System Enclosure".to_string(),
                summary: "Desktop".to_string(),
                byte_length: t3.len(),
                raw_hex: bytes_to_hex(&t3),
            },
            SmbiosSummaryRow {
                handle: "0x0010".to_string(),
                table_type: 4,
                name: "Processor Information".to_string(),
                summary: "AMD Ryzen 7 9800X3D 8-Core Processor (AM5)".to_string(),
                byte_length: t4.len(),
                raw_hex: bytes_to_hex(&t4),
            },
            SmbiosSummaryRow {
                handle: "0x0021".to_string(),
                table_type: 17,
                name: "Memory Device".to_string(),
                summary: "DIMM_A2: 16384 MB DDR5 @ 6000 MT/s".to_string(),
                byte_length: t17a.len(),
                raw_hex: bytes_to_hex(&t17a),
            },
            SmbiosSummaryRow {
                handle: "0x0023".to_string(),
                table_type: 17,
                name: "Memory Device".to_string(),
                summary: "DIMM_B2: 16384 MB DDR5 @ 6000 MT/s".to_string(),
                byte_length: t17b.len(),
                raw_hex: bytes_to_hex(&t17b),
            },
        ],
        settings: BiosSettingsState {
            xmp_profile: "EXPO I (DDR5-6000)".to_string(),
            virtualization_enabled: true,
            secure_boot_enabled: true,
            fast_boot: true,
            tpm_enabled: true,
            above_4g_decoding: true,
            resizable_bar: true,
            fan_profile: "Standard".to_string(),
            sata_mode: "AHCI".to_string(),
            wake_on_lan: false,
            power_on_ac_loss: "Power Off".to_string(),
            boot_logo_display: "Auto".to_string(),
            numlock_state: "On".to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(manufacturer: &str, product: &str) -> BaseboardInfo {
        BaseboardInfo {
            manufacturer: manufacturer.to_string(),
            product: product.to_string(),
            version: "1.0".to_string(),
            serial_number: "TEST".to_string(),
            chassis_type: "Desktop".to_string(),
        }
    }

    fn bios(vendor: &str, firmware_type: &str) -> BiosInfo {
        BiosInfo {
            vendor: vendor.to_string(),
            version: "1.00".to_string(),
            release_date: "01/01/2026".to_string(),
            firmware_type: firmware_type.to_string(),
            smbios_version: "3.6".to_string(),
            rom_size: "32 MB".to_string(),
            characteristics: vec!["UEFI Supported".to_string()],
        }
    }

    #[test]
    fn detect_oem_bios_theme_matches_real_motherboard_vendors() {
        let ami = bios("American Megatrends International, LLC.", "UEFI");

        assert_eq!(
            detect_oem_bios_theme(&board("Micro-Star International Co., Ltd.", "PRO H610M-E DDR4 (MS-7D48)"), &ami),
            ("msi".to_string(), "MSI Click BIOS 5".to_string())
        );
        assert_eq!(
            detect_oem_bios_theme(&board("ASUSTeK COMPUTER INC.", "ROG STRIX X670E-F GAMING WIFI"), &ami),
            ("asus".to_string(), "ASUS UEFI BIOS Utility".to_string())
        );
        assert_eq!(
            detect_oem_bios_theme(&board("Gigabyte Technology Co., Ltd.", "B650 AORUS ELITE AX"), &ami),
            ("gigabyte".to_string(), "Gigabyte / AORUS UEFI".to_string())
        );
        assert_eq!(
            detect_oem_bios_theme(&board("ASRock", "B650M Pro RS"), &ami),
            ("asrock".to_string(), "ASRock UEFI Utility".to_string())
        );
        assert_eq!(
            detect_oem_bios_theme(&board("LENOVO", "ThinkPad X1 Carbon Gen 12"), &ami),
            ("thinkpad".to_string(), "Lenovo / ThinkPad UEFI".to_string())
        );
        assert_eq!(
            detect_oem_bios_theme(&board("Dell Inc.", "OptiPlex 7010"), &ami),
            ("dell".to_string(), "Dell / Alienware UEFI".to_string())
        );
        assert_eq!(
            detect_oem_bios_theme(&board("HP", "OMEN 45L"), &ami),
            ("hp".to_string(), "HP Computer Setup".to_string())
        );
        assert_eq!(
            detect_oem_bios_theme(&board("Unknown OEM", "Generic Board"), &ami),
            ("apple-dark".to_string(), "BIOScope Modern (Auto)".to_string())
        );
    }

    #[test]
    fn firmware_audit_distinguishes_hardened_uefi_from_degraded_legacy_host() {
        let demo = build_demo_snapshot();
        assert_eq!(demo.audit.grade, "A+");
        assert!(demo.audit.score >= 90);

        let legacy_bios = bios("SeaBIOS", "Legacy BIOS");
        let single_dimm = MemoryInfo {
            total_mb: 8192,
            speed_mhz: Some(2133),
            slots: vec![MemorySlot {
                locator: "DIMM_A1".to_string(),
                populated: true,
                size_mb: 8192,
                speed_mhz: Some(2133),
                memory_type: "DDR4".to_string(),
                manufacturer: "Generic".to_string(),
                part_number: "GEN-8G".to_string(),
            }],
        };
        let weak_sec = SecurityInfo {
            secure_boot: "Disabled".to_string(),
            tpm_status: "Not Detected".to_string(),
            virtualization: "Disabled".to_string(),
            admin_password_set: false,
            chassis_intrusion: "Normal".to_string(),
        };

        let degraded = build_firmware_audit(&legacy_bios, &single_dimm, &weak_sec, false);
        assert!(degraded.score < demo.audit.score);
        assert_ne!(degraded.grade, "A+");
        assert!(degraded.checks.iter().any(|c| c.status == "warn" || c.status == "fail"));
    }

    #[test]
    fn demo_snapshot_and_markdown_export_satisfy_public_contract() {
        let snap = build_demo_snapshot();
        assert_eq!(snap.source_mode, "demo");
        assert_eq!(snap.detected_oem_theme, "asus");
        assert!(!snap.smbios_tables.is_empty());
        assert!(!snap.hardware_devices.is_empty());

        let md = format_snapshot_markdown(&snap);
        assert!(md.contains("BIOScope"));
        assert!(md.contains(&snap.baseboard.product));
        assert!(md.contains(&snap.cpu.brand));
    }

    #[test]
    fn boot_next_demo_mode_and_invalid_ids_are_safely_rejected() {
        let (ok, msg) = trigger_boot_next("0001", true);
        assert!(!ok);
        assert!(msg.to_lowercase().contains("demo"));

        let (ok_bad, msg_bad) = trigger_boot_next("0001; shutdown /r", true);
        assert!(!ok_bad);
        assert!(msg_bad.to_lowercase().contains("invalid"));
    }
}

