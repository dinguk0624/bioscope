use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSnapshot {
    pub source_mode: String, // "live" | "partial" | "demo"
    pub scan_duration_ms: u64,
    pub platform: String,
    pub hostname: String,
    pub os_name: String,
    pub collected_at: String,
    pub detected_oem_theme: String, // "msi" | "asus" | "gigabyte" | "asrock" | "thinkpad" | "dell" | "hp" | "classic" | "apple-dark"
    pub detected_oem_label: String,
    pub bios: BiosInfo,
    pub baseboard: BaseboardInfo,
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub storage: Vec<StorageDevice>,
    pub hardware_devices: Vec<HardwareDevice>,
    pub boot_order: Vec<BootEntry>,
    pub security: SecurityInfo,
    pub audit: FirmwareAuditReport,
    pub smbios_tables: Vec<SmbiosSummaryRow>,
    pub settings: BiosSettingsState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareDevice {
    pub category: String, // "GPU" | "Network" | "Audio" | "PCIe" | "Storage" | "USB"
    pub slot: String,
    pub name: String,
    pub vendor: String,
    pub details: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirmwareAuditReport {
    pub score: u8,
    pub grade: String,
    pub summary: String,
    pub checks: Vec<AuditCheck>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditCheck {
    pub id: String,
    pub category: String, // "Security" | "Performance" | "Virtualization" | "Firmware"
    pub title: String,
    pub status: String, // "pass" | "warn" | "fail" | "info"
    pub detail: String,
    pub recommendation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiosInfo {
    pub vendor: String,
    pub version: String,
    pub release_date: String,
    pub firmware_type: String, // "UEFI" | "Legacy BIOS" | "Unknown"
    pub rom_size: String,
    pub smbios_version: String,
    pub characteristics: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseboardInfo {
    pub manufacturer: String,
    pub product: String,
    pub version: String,
    pub serial_number: String,
    pub chassis_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub brand: String,
    pub vendor: String,
    pub socket: String,
    pub physical_cores: usize,
    pub logical_threads: usize,
    pub base_clock_mhz: u64,
    pub max_clock_mhz: u64,
    pub architecture: String,
    pub virtualization_supported: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_mb: u64,
    pub speed_mhz: Option<u32>,
    pub slots: Vec<MemorySlot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorySlot {
    pub locator: String,
    pub populated: bool,
    pub size_mb: u64,
    pub speed_mhz: Option<u32>,
    pub memory_type: String,
    pub manufacturer: String,
    pub part_number: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageDevice {
    pub name: String,
    pub mount_point: String,
    pub kind: String,
    pub file_system: String,
    pub total_gb: f64,
    pub available_gb: f64,
    pub removable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootEntry {
    pub id: String,
    pub label: String,
    pub device_path: String,
    pub active: bool,
    pub order: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityInfo {
    pub secure_boot: String,
    pub tpm_status: String,
    pub virtualization: String,
    pub admin_password_set: bool,
    pub chassis_intrusion: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmbiosSummaryRow {
    pub handle: String,
    pub table_type: u8,
    pub name: String,
    pub summary: String,
    pub byte_length: usize,
    pub raw_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiosSettingsState {
    pub xmp_profile: String,
    pub virtualization_enabled: bool,
    pub secure_boot_enabled: bool,
    pub fast_boot: bool,
    pub tpm_enabled: bool,
    pub above_4g_decoding: bool,
    pub resizable_bar: bool,
    pub fan_profile: String,
    pub sata_mode: String,
    pub wake_on_lan: bool,
    pub power_on_ac_loss: String,
    pub boot_logo_display: String,
    pub numlock_state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryFrame {
    pub timestamp: String,
    pub uptime_secs: u64,
    pub cpu_usage_pct: f32,
    pub memory_used_mb: u64,
    pub memory_total_mb: u64,
    pub cpu_temp_c: f32,
    pub motherboard_temp_c: f32,
    pub cpu_fan_rpm: u32,
    pub chassis_fan_rpm: u32,
    pub vcore_v: f32,
    pub dram_v: f32,
    pub v3_3: f32,
    pub v5_0: f32,
    pub v12_0: f32,
    pub sensors_simulated: bool,
    pub sensor_source: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RebootRequest {
    pub confirm: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BootNextRequest {
    pub entry_id: String,
    pub confirm: bool,
}
