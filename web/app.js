// BIOScope v0.2.0 Frontend — Interactive Browser BIOS / UEFI Setup Utility
// Real host scanning via local Rust BIOScope Agent (/api/system, /api/refresh, /api/reboot-uefi, /ws/telemetry)
// Features:
//  1. Automated Firmware & Gaming Readiness Audit (A+..D)
//  2. Interactive "Board Explorer" SVG Motherboard Map
//  3. Web Audio POST Buzzer & Retro Menu Beeps (F6)
//  4. Draggable Interactive Q-Fan Curve Editor
//  5. 5 OEM BIOS/UEFI Themes (F7) + Retro CRT Scanlines (F8)
//  6. BIOS Snapshot Diff (Before/After) + Safe Restart to Real Windows UEFI

const TABS = ["main", "audit", "board", "advanced", "monitor", "boot", "security", "smbios", "diff", "exit"];

const THEMES = [
  { id: "classic", label: "Classic BIOS" },
  { id: "uefi", label: "Modern UEFI" },
  { id: "rog", label: "ASUS ROG" },
  { id: "msi", label: "MSI Click" },
  { id: "thinkpad", label: "ThinkPad" }
];

const FAN_PRESETS = {
  Silent: [
    { temp: 30, duty: 15 },
    { temp: 55, duty: 30 },
    { temp: 75, duty: 60 },
    { temp: 88, duty: 95 }
  ],
  Standard: [
    { temp: 30, duty: 25 },
    { temp: 50, duty: 45 },
    { temp: 70, duty: 75 },
    { temp: 85, duty: 100 }
  ],
  Turbo: [
    { temp: 30, duty: 40 },
    { temp: 48, duty: 65 },
    { temp: 65, duty: 90 },
    { temp: 78, duty: 100 }
  ],
  "Full Speed": [
    { temp: 30, duty: 100 },
    { temp: 50, duty: 100 },
    { temp: 70, duty: 100 },
    { temp: 85, duty: 100 }
  ]
};

function makeSyntheticHex(type, handle, body, strings) {
  const bytes = [type, 4 + body.length, handle & 0xff, (handle >> 8) & 0xff, ...body];
  for (const s of strings) {
    for (let i = 0; i < s.length; i += 1) bytes.push(s.charCodeAt(i) & 0x7f);
    bytes.push(0);
  }
  bytes.push(0);
  return {
    byte_length: bytes.length,
    raw_hex: bytes.map((b) => b.toString(16).toUpperCase().padStart(2, "0")).join(" ")
  };
}

const DEMO_SNAPSHOT = {
  source_mode: "demo",
  scan_duration_ms: 18,
  platform: "windows (static demo)",
  hostname: "DESKTOP-ROG-LAB",
  os_name: "Windows 11 Pro 24H2",
  collected_at: new Date().toISOString(),
  bios: {
    vendor: "American Megatrends Inc.",
    version: "2604 x64",
    release_date: "08/14/2026",
    firmware_type: "UEFI",
    rom_size: "32 MB SPI Flash",
    smbios_version: "3.6",
    characteristics: [
      "UEFI Specification Supported",
      "ACPI 6.4 Supported",
      "PCIe Gen 5.0 Supported",
      "USB Legacy Supported"
    ]
  },
  baseboard: {
    manufacturer: "ASUSTeK COMPUTER INC.",
    product: "ROG STRIX X670E-F GAMING WIFI",
    version: "Rev 1.xx",
    serial_number: "240981274001928",
    chassis_type: "Desktop"
  },
  cpu: {
    brand: "AMD Ryzen 7 9800X3D 8-Core Processor",
    vendor: "AuthenticAMD",
    socket: "AM5",
    physical_cores: 8,
    logical_threads: 16,
    base_clock_mhz: 4700,
    max_clock_mhz: 5200,
    architecture: "x86_64",
    virtualization_supported: true
  },
  memory: {
    total_mb: 32768,
    speed_mhz: 6000,
    slots: [
      { locator: "DIMM_A1", populated: false, size_mb: 0, speed_mhz: null, memory_type: "DDR5", manufacturer: "—", part_number: "Empty" },
      { locator: "DIMM_A2", populated: true, size_mb: 16384, speed_mhz: 6000, memory_type: "DDR5", manufacturer: "G.SKILL", part_number: "F5-6000J3038F16G" },
      { locator: "DIMM_B1", populated: false, size_mb: 0, speed_mhz: null, memory_type: "DDR5", manufacturer: "—", part_number: "Empty" },
      { locator: "DIMM_B2", populated: true, size_mb: 16384, speed_mhz: 6000, memory_type: "DDR5", manufacturer: "G.SKILL", part_number: "F5-6000J3038F16G" }
    ]
  },
  storage: [
    { name: "Samsung SSD 990 PRO 2TB", mount_point: "C:\\", kind: "NVMe SSD", file_system: "NTFS", total_gb: 1863.0, available_gb: 1124.5, removable: false },
    { name: "WD_BLACK SN850X 1TB", mount_point: "D:\\", kind: "NVMe SSD", file_system: "NTFS", total_gb: 931.5, available_gb: 540.2, removable: false }
  ],
  hardware_devices: [
    { category: "GPU", slot: "PCIe 5.0 x16_1", name: "NVIDIA GeForce RTX 4080 SUPER", vendor: "NVIDIA", details: "16.0 GB GDDR6X • Resizable BAR Active", status: "OK" },
    { category: "Storage", slot: "M.2_1 (PCIe 4.0 x4)", name: "Samsung SSD 990 PRO 2TB", vendor: "Samsung Electronics", details: "NVMe 2.0 • 1863.0 GB", status: "Healthy" },
    { category: "Storage", slot: "M.2_2 (PCIe 4.0 x4)", name: "WD_BLACK SN850X 1TB", vendor: "Western Digital", details: "NVMe 1.4 • 931.5 GB", status: "Healthy" },
    { category: "Network", slot: "Rear I/O LAN", name: "Intel Ethernet Controller I225-V 2.5GbE", vendor: "Intel Corporation", details: "MAC A8:A1:59:D2:04:1B • 2500 Mbps", status: "Connected" },
    { category: "Audio", slot: "Onboard ALC4080", name: "ROG SupremeFX 7.1 HD Audio", vendor: "Realtek Semiconductor", details: "32-bit / 384 kHz DAC", status: "OK" }
  ],
  boot_order: [
    { id: "{bootmgr}", label: "Windows Boot Manager (Samsung SSD 990 PRO 2TB)", device_path: "\\EFI\\Microsoft\\Boot\\bootmgfw.efi", active: true, order: 1 },
    { id: "{ubuntu}", label: "Ubuntu 24.04 LTS (WD_BLACK SN850X 1TB)", device_path: "\\EFI\\ubuntu\\shimx64.efi", active: true, order: 2 },
    { id: "{usb}", label: "UEFI: Kingston DataTraveler 3.0", device_path: "USB(2,0)/HD(1,GPT)", active: true, order: 3 },
    { id: "{pxe}", label: "UEFI: Intel I225-V PXE IPv4", device_path: "MAC(A8A159D2041B)/IPv4", active: false, order: 4 }
  ],
  security: {
    secure_boot: "Enabled",
    tpm_status: "TPM 2.0 Ready (fTPM)",
    virtualization: "Enabled (SVM Mode)",
    admin_password_set: false,
    chassis_intrusion: "Normal (Closed)"
  },
  audit: {
    score: 100,
    grade: "A+",
    summary: "Your firmware configuration is well-tuned for modern OS security, virtualization, and gaming.",
    checks: [
      { id: "uefi-mode", category: "Firmware", title: "UEFI Boot Architecture", status: "pass", detail: "Active firmware interface: UEFI", recommendation: "UEFI is active and supports GPT partitioning, Fast Boot, and Secure Boot." },
      { id: "secure-boot", category: "Security", title: "Secure Boot (Win11 / Anti-Cheat)", status: "pass", detail: "Secure Boot is Enabled on host firmware.", recommendation: "Ready for Windows 11, Valorant Vanguard, and FACEIT Anti-Cheat." },
      { id: "tpm-20", category: "Security", title: "TPM 2.0 Security Processor", status: "pass", detail: "TPM 2.0 Ready (fTPM)", recommendation: "Hardware root-of-trust ready for BitLocker, Windows Hello, and Windows 11." },
      { id: "virtualization", category: "Virtualization", title: "CPU Virtualization (SVM / Intel VT-x)", status: "pass", detail: "Enabled (SVM Mode)", recommendation: "Ready for WSL2, Docker Desktop, Hyper-V, and Android Emulator." },
      { id: "memory-profile", category: "Performance", title: "Memory Speed & Channel Topology", status: "pass", detail: "2 populated DIMM(s), total 32.0 GB @ 6000 MT/s", recommendation: "Multi-channel memory configuration detected with healthy transfer rates." },
      { id: "bios-age", category: "Firmware", title: "BIOS Firmware Freshness", status: "pass", detail: "Released 08/14/2026 (~0 yr old) • SMBIOS v3.6", recommendation: "Firmware is recent and includes up-to-date CPU microcode and AGESA patches." }
    ]
  },
  smbios_tables: [
    {
      handle: "0x0000",
      table_type: 0,
      name: "BIOS Information",
      summary: "American Megatrends Inc. 2604 x64 (08/14/2026)",
      ...makeSyntheticHex(0, 0x0000, [0x01, 0x02, 0x00, 0xf0, 0x03, 0xff, 0x80, 0x98, 0x8b, 0x3f, 0x01, 0x00, 0x00, 0x00, 0x03, 0x0d, 0x05, 0x1a], ["American Megatrends Inc.", "2604 x64", "08/14/2026"])
    },
    {
      handle: "0x0001",
      table_type: 1,
      name: "System Information",
      summary: "ASUSTeK COMPUTER INC. ROG STRIX X670E-F GAMING WIFI",
      ...makeSyntheticHex(1, 0x0001, [0x01, 0x02, 0x03, 0x04, 0xa8, 0xa1, 0x59, 0xd2, 0x04, 0x1b, 0x4e, 0x90], ["ASUSTeK COMPUTER INC.", "ROG STRIX X670E-F GAMING WIFI", "Rev 1.xx", "240981274001928"])
    },
    {
      handle: "0x0002",
      table_type: 2,
      name: "Baseboard Information",
      summary: "ASUSTeK ROG STRIX X670E-F GAMING WIFI",
      ...makeSyntheticHex(2, 0x0002, [0x01, 0x02, 0x03, 0x04, 0x05, 0x09, 0x06, 0x03, 0x00, 0x0a, 0x00], ["ASUSTeK COMPUTER INC.", "ROG STRIX X670E-F GAMING WIFI", "Rev 1.xx", "240981274001928"])
    },
    {
      handle: "0x0010",
      table_type: 4,
      name: "Processor Information",
      summary: "AMD Ryzen 7 9800X3D 8-Core Processor (AM5)",
      ...makeSyntheticHex(4, 0x0010, [0x01, 0x03, 0x6b, 0x02, 0xf1, 0x0f, 0xb4, 0x00, 0x50, 0x14, 0x5c, 0x12, 0x08, 0x08, 0x10], ["AM5", "Advanced Micro Devices, Inc.", "AMD Ryzen 7 9800X3D 8-Core Processor"])
    },
    {
      handle: "0x0021",
      table_type: 17,
      name: "Memory Device",
      summary: "DIMM_A2: 16384 MB DDR5 @ 6000 MT/s",
      ...makeSyntheticHex(17, 0x0021, [0x20, 0x00, 0xfe, 0xff, 0x40, 0x00, 0x40, 0x00, 0x00, 0x40, 0x09, 0x00, 0x01, 0x02, 0x22, 0x70, 0x17], ["DIMM_A2", "BANK 0", "G.SKILL", "F5-6000J3038F16G"])
    },
    {
      handle: "0x0023",
      table_type: 17,
      name: "Memory Device",
      summary: "DIMM_B2: 16384 MB DDR5 @ 6000 MT/s",
      ...makeSyntheticHex(17, 0x0023, [0x20, 0x00, 0xfe, 0xff, 0x40, 0x00, 0x40, 0x00, 0x00, 0x40, 0x09, 0x00, 0x01, 0x02, 0x22, 0x70, 0x17], ["DIMM_B2", "BANK 1", "G.SKILL", "F5-6000J3038F16G"])
    }
  ],
  settings: {
    xmp_profile: "EXPO I (DDR5-6000)",
    virtualization_enabled: true,
    secure_boot_enabled: true,
    fast_boot: true,
    tpm_enabled: true,
    above_4g_decoding: true,
    resizable_bar: true,
    fan_profile: "Standard",
    sata_mode: "AHCI",
    wake_on_lan: false,
    power_on_ac_loss: "Power Off",
    boot_logo_display: "Auto",
    numlock_state: "On"
  }
};

const SETTING_DEFS = {
  xmp_profile: {
    label: "Memory Overclock Profile (XMP / EXPO)",
    options: ["Disabled (JEDEC)", "Auto", "Profile 1 (Enabled)", "EXPO I (DDR5-6000)", "EXPO II (Tight Timings)"],
    help: "Loads factory-tested high-speed memory frequency and timings stored in the DIMM SPD chip."
  },
  virtualization_enabled: {
    label: "CPU Virtualization (SVM / Intel VT-x)",
    options: [true, false],
    help: "Enables hardware-assisted virtualization required for WSL2, Hyper-V, Docker, VirtualBox, and QEMU."
  },
  above_4g_decoding: {
    label: "Above 4G Decoding",
    options: [true, false],
    help: "Allows 64-bit PCIe devices (modern GPUs and NVMe adapters) to be decoded in address space above 4 GB."
  },
  resizable_bar: {
    label: "Re-Size BAR Support (Smart Access Memory)",
    options: [true, false],
    help: "Allows the CPU to access the entire GPU framebuffer at once, improving frame rates in supported titles."
  },
  sata_mode: {
    label: "SATA Mode Selection",
    options: ["AHCI", "RAID"],
    help: "Configures onboard SATA controller mode. AHCI is standard for individual SSD/HDD drives."
  },
  wake_on_lan: {
    label: "Power On By PCI-E / Wake-on-LAN",
    options: [false, true],
    help: "Allows the computer to wake from S5 soft-off state when receiving a network Magic Packet."
  },
  power_on_ac_loss: {
    label: "Restore AC Power Loss",
    options: ["Power Off", "Power On", "Last State"],
    help: "Defines system behavior when AC power returns after an unexpected power outage."
  },
  numlock_state: {
    label: "Bootup NumLock State",
    options: ["On", "Off"],
    help: "Selects whether the keyboard NumLock key is enabled automatically during system boot."
  },
  fan_profile: {
    label: "Q-Fan / Thermal Profile",
    options: ["Silent", "Standard", "Turbo", "Full Speed"],
    help: "Controls the PWM fan curve for CPU and chassis fans based on real-time thermal sensor feedback."
  },
  fast_boot: {
    label: "Fast Boot",
    options: [true, false],
    help: "Skips selected hardware POST checks to reduce cold boot time into Windows."
  },
  boot_logo_display: {
    label: "Full Screen Boot Logo",
    options: ["Auto", "Disabled (Show POST)", "Enabled"],
    help: "Displays motherboard splash logo instead of verbose POST hardware detection messages."
  },
  secure_boot_enabled: {
    label: "Secure Boot State (Sandbox)",
    options: [true, false],
    help: "Verifies digital signatures of UEFI bootloaders before OS launch to block rootkits and bootkits."
  },
  tpm_enabled: {
    label: "TPM 2.0 Security Device (fTPM / PTT)",
    options: [true, false],
    help: "Trusted Platform Module required for Windows 11, BitLocker disk encryption, and Windows Hello."
  }
};

// ==========================================================================
// Web Audio API PC Speaker / POST Buzzer Engine (Zero External Audio Files)
// ==========================================================================
class BiosSpeaker {
  constructor() {
    this.ctx = null;
    this.enabled = localStorage.getItem("bioscope-audio") !== "off";
  }

  ensureContext() {
    if (!this.enabled) return null;
    if (!this.ctx && (window.AudioContext || window.webkitAudioContext)) {
      const AudioCtx = window.AudioContext || window.webkitAudioContext;
      this.ctx = new AudioCtx();
    }
    if (this.ctx && this.ctx.state === "suspended") {
      this.ctx.resume().catch(() => {});
    }
    return this.ctx;
  }

  tone(freq, durationMs, volume = 0.045, type = "square") {
    const ctx = this.ensureContext();
    if (!ctx) return;
    try {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = type;
      osc.frequency.setValueAtTime(freq, ctx.currentTime);
      gain.gain.setValueAtTime(volume, ctx.currentTime);
      gain.gain.exponentialRampToValueAtTime(0.0001, ctx.currentTime + durationMs / 1000);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start();
      osc.stop(ctx.currentTime + durationMs / 1000 + 0.01);
    } catch {
      // ignore autoplay block before user interaction
    }
  }

  postBeep() {
    this.tone(880, 145, 0.05, "square");
  }

  tick() {
    this.tone(1320, 16, 0.02, "square");
  }

  confirm() {
    this.tone(740, 45, 0.035, "square");
    setTimeout(() => this.tone(1046, 75, 0.035, "square"), 55);
  }

  toggle() {
    this.enabled = !this.enabled;
    localStorage.setItem("bioscope-audio", this.enabled ? "on" : "off");
    if (this.enabled) this.confirm();
    return this.enabled;
  }
}

const speaker = new BiosSpeaker();

const state = {
  snapshot: null,
  originalSettings: null,
  settings: null,
  bootOrder: [],
  activeTab: "main",
  selectedIndex: 0,
  theme: localStorage.getItem("bioscope-theme") || "classic",
  crt: localStorage.getItem("bioscope-crt") === "on",
  telemetry: null,
  tempHistory: [],
  smbiosFilter: "",
  selectedSmbiosHandle: null,
  selectedBoardZone: "cpu",
  fanCurve: structuredClone(FAN_PRESETS.Standard),
  diffBaseline: null,
  diffTarget: null, // null means "Current Live Scan"
  postDismissed: false,
  ws: null,
  fallbackTimer: null
};

// DOM references
const postScreen = document.getElementById("post-screen");
const postLog = document.getElementById("post-log");
const biosShell = document.getElementById("bios-shell");
const panelContent = document.getElementById("panel-content");
const helpTitle = document.getElementById("help-title");
const helpDescription = document.getElementById("help-description");
const biosModal = document.getElementById("bios-modal");
const modalTitle = document.getElementById("modal-title");
const modalBody = document.getElementById("modal-body");
const modalActions = document.getElementById("modal-actions");

// Fallback light-dismiss for browsers without <dialog closedby> (Modern Web Guidance)
if (!("closedBy" in HTMLDialogElement.prototype)) {
  const outside = (e, dialog) => {
    const r = dialog.getBoundingClientRect();
    return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
  };
  let pressedOutside = false;
  biosModal.addEventListener("pointerdown", (e) => {
    pressedOutside = outside(e, biosModal);
  });
  biosModal.addEventListener("pointerup", (e) => {
    if (pressedOutside && outside(e, biosModal)) biosModal.close();
  });
}

biosModal.addEventListener("close", () => {
  biosModal.returnValue = "";
});

// ==========================================================================
// Theme Pack (5 OEM Skins), CRT Overlay, Audio Controls
// ==========================================================================
function applyTheme(themeId) {
  const entry = THEMES.find((x) => x.id === themeId) || THEMES[0];
  state.theme = entry.id;
  document.documentElement.setAttribute("data-theme", entry.id);
  localStorage.setItem("bioscope-theme", entry.id);
  document.getElementById("theme-toggle-btn").textContent = `F7: ${entry.label}`;
  if (state.activeTab === "monitor") {
    drawTempSparkline();
    drawFanCurveSvg();
  }
}

function cycleTheme() {
  const idx = THEMES.findIndex((x) => x.id === state.theme);
  const next = THEMES[(idx + 1) % THEMES.length];
  applyTheme(next.id);
  speaker.tick();
}

function applyCrt(enabled) {
  state.crt = enabled;
  document.documentElement.setAttribute("data-crt", enabled ? "on" : "off");
  localStorage.setItem("bioscope-crt", enabled ? "on" : "off");
  document.getElementById("crt-toggle-btn").textContent = enabled ? "F8: CRT ON" : "F8: CRT OFF";
}

function toggleCrt() {
  applyCrt(!state.crt);
  speaker.tick();
}

function updateAudioButton() {
  document.getElementById("audio-toggle-btn").textContent = speaker.enabled ? "F6: Audio ON" : "F6: Audio OFF";
}

function formatSettingValue(val) {
  if (typeof val === "boolean") return val ? "Enabled" : "Disabled";
  return String(val);
}

function getModifiedSettings() {
  if (!state.settings || !state.originalSettings) return [];
  const diffs = [];
  for (const key of Object.keys(state.settings)) {
    if (state.settings[key] !== state.originalSettings[key]) {
      diffs.push({
        key,
        label: SETTING_DEFS[key]?.label || key,
        from: formatSettingValue(state.originalSettings[key]),
        to: formatSettingValue(state.settings[key])
      });
    }
  }
  return diffs;
}

function updateChangesCounter() {
  const diffs = getModifiedSettings();
  const el = document.getElementById("changes-counter");
  el.textContent =
    diffs.length === 0
      ? "0 modified settings"
      : `${diffs.length} modified setting${diffs.length > 1 ? "s" : ""} (F10 to review)`;
}

function updateSourceBadge() {
  if (!state.snapshot) return;
  const badge = document.getElementById("source-badge");
  badge.classList.remove("status-live", "status-partial", "status-demo");
  if (state.snapshot.source_mode === "live") {
    badge.classList.add("status-live");
    badge.textContent = "LIVE HOST SCAN";
  } else if (state.snapshot.source_mode === "partial") {
    badge.classList.add("status-partial");
    badge.textContent = "LIVE SCAN (PARTIAL)";
  } else {
    badge.classList.add("status-demo");
    badge.textContent = "DEMO MODE";
  }
  const ms = state.snapshot.scan_duration_ms ?? "--";
  document.getElementById("scan-time-badge").textContent = `SCAN: ${ms} ms`;
  if (state.snapshot.audit) {
    document.getElementById("side-audit-mini").textContent =
      `Firmware Grade: ${state.snapshot.audit.grade} (${state.snapshot.audit.score}/100)`;
  }
}

async function fetchSystemSnapshot(refresh = false) {
  const endpoint = refresh ? "/api/refresh" : "/api/system";
  try {
    const res = await fetch(endpoint, { cache: "no-store" });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const data = await res.json();
    loadSnapshot(data);
    connectTelemetryWs();
  } catch {
    loadSnapshot(structuredClone(DEMO_SNAPSHOT));
    startSimulatedTelemetry();
  }
}

function loadSnapshot(data) {
  state.snapshot = data;
  state.originalSettings = structuredClone(data.settings);
  state.settings = structuredClone(data.settings);
  state.bootOrder = structuredClone(data.boot_order);
  state.selectedSmbiosHandle = data.smbios_tables?.[0]?.handle || null;

  document.getElementById("bios-vendor-badge").textContent =
    `${data.bios.vendor} • v${data.bios.version} (${data.bios.firmware_type})`;

  updateSourceBadge();
  updateChangesCounter();
  renderCurrentTab();
}

function connectTelemetryWs() {
  if (state.ws) {
    state.ws.close();
    state.ws = null;
  }
  if (state.fallbackTimer) {
    clearInterval(state.fallbackTimer);
    state.fallbackTimer = null;
  }

  const proto = location.protocol === "https:" ? "wss:" : "ws:";
  const ws = new WebSocket(`${proto}//${location.host}/ws/telemetry`);
  state.ws = ws;

  ws.onmessage = (event) => {
    try {
      const frame = JSON.parse(event.data);
      ingestTelemetry(frame);
    } catch {
      // ignore malformed frame
    }
  };

  ws.onerror = () => {
    ws.close();
    startSimulatedTelemetry();
  };
}

function evalFanCurveDuty(tempC) {
  const pts = state.fanCurve;
  if (tempC <= pts[0].temp) return pts[0].duty;
  if (tempC >= pts[pts.length - 1].temp) return pts[pts.length - 1].duty;
  for (let i = 0; i < pts.length - 1; i += 1) {
    const a = pts[i];
    const b = pts[i + 1];
    if (tempC >= a.temp && tempC <= b.temp) {
      const ratio = (tempC - a.temp) / Math.max(1, b.temp - a.temp);
      return Math.round(a.duty + ratio * (b.duty - a.duty));
    }
  }
  return 50;
}

function startSimulatedTelemetry() {
  if (state.fallbackTimer) return;
  let tick = 0;
  const emit = () => {
    tick += 1;
    const wave = Math.sin(tick * 0.45);
    const cpuLoad = +(14.0 + Math.abs(wave) * 18.0).toFixed(1);
    const cpuTemp = +(42.5 + wave * 4.2).toFixed(1);
    const duty = evalFanCurveDuty(cpuTemp);
    const totalMb = state.snapshot?.memory.total_mb || 32768;
    const usedMb = Math.round(totalMb * (0.38 + wave * 0.02));

    ingestTelemetry({
      timestamp: new Date().toLocaleTimeString("en-GB"),
      uptime_secs: 4820 + tick,
      cpu_usage_pct: cpuLoad,
      memory_used_mb: usedMb,
      memory_total_mb: totalMb,
      cpu_temp_c: cpuTemp,
      motherboard_temp_c: +(32.0 + wave * 0.6).toFixed(1),
      cpu_fan_rpm: Math.round(550 + (duty / 100) * 1850 + wave * 18),
      chassis_fan_rpm: Math.round(500 + (duty / 100) * 1100 + wave * 12),
      vcore_v: +(1.185 + wave * 0.014).toFixed(3),
      dram_v: +(1.350 + wave * 0.002).toFixed(3),
      v3_3: +(3.312 + wave * 0.004).toFixed(3),
      v5_0: +(5.024 + wave * 0.006).toFixed(3),
      v12_0: +(12.048 + wave * 0.012).toFixed(3),
      sensors_simulated: true,
      sensor_source: "Demo Telemetry (Simulated)"
    });
  };
  emit();
  state.fallbackTimer = setInterval(emit, 1000);
}

function ingestTelemetry(frame) {
  // If host sensors are simulated, reflect interactive Q-Fan curve duty in RPM readout
  if (frame.sensors_simulated) {
    const duty = evalFanCurveDuty(frame.cpu_temp_c);
    frame.cpu_fan_rpm = Math.round(550 + (duty / 100) * 1850);
  }

  state.telemetry = frame;
  state.tempHistory.push(frame.cpu_temp_c);
  if (state.tempHistory.length > 40) state.tempHistory.shift();

  document.getElementById("live-clock").textContent = frame.timestamp;
  document.getElementById("side-sensor-source").textContent =
    `Sensors: ${frame.sensor_source || (frame.sensors_simulated ? "Estimated" : "Live")}`;
  document.getElementById("side-cpu-temp").textContent = `${frame.cpu_temp_c.toFixed(1)} °C`;
  document.getElementById("side-cpu-load").textContent = `${frame.cpu_usage_pct.toFixed(1)} %`;
  document.getElementById("side-cpu-fan").textContent = `${frame.cpu_fan_rpm} RPM`;
  document.getElementById("side-vcore").textContent = `${frame.vcore_v.toFixed(3)} V`;

  const usedGb = (frame.memory_used_mb / 1024).toFixed(1);
  const totalGb = (frame.memory_total_mb / 1024).toFixed(1);
  const pct = frame.memory_total_mb > 0 ? Math.min(100, (frame.memory_used_mb / frame.memory_total_mb) * 100) : 0;
  document.getElementById("side-mem-text").textContent = `${usedGb} / ${totalGb} GB`;
  document.getElementById("side-mem-fill").style.width = `${pct.toFixed(1)}%`;

  if (state.activeTab === "monitor") {
    updateMonitorLiveDom();
  }
}

// ==========================================================================
// Tab Dispatch
// ==========================================================================
function renderCurrentTab() {
  document.querySelectorAll(".bios-tab").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.tab === state.activeTab);
  });

  if (state.activeTab === "audit") return renderAuditTab();
  if (state.activeTab === "board") return renderBoardMapTab();
  if (state.activeTab === "monitor") return renderMonitorTab();
  if (state.activeTab === "smbios") return renderSmbiosTab();
  if (state.activeTab === "diff") return renderDiffTab();

  const items = getTabItems(state.activeTab);
  const selectable = items.filter((it) => !it.section);
  if (state.selectedIndex >= selectable.length) {
    state.selectedIndex = Math.max(0, selectable.length - 1);
  }

  panelContent.innerHTML = buildStructuredListHtml(items);
  bindListInteractions(selectable);
  updateHelpPanel(selectable[state.selectedIndex]);
}

function getTabItems(tab) {
  const s = state.snapshot;
  if (!s) return [];

  if (tab === "main") {
    const dimmRows = s.memory.slots.map((slot) => ({
      label: `Memory Slot: ${slot.locator}`,
      sub: slot.populated ? `${slot.manufacturer} • ${slot.part_number}` : "Unpopulated DIMM Slot",
      value: slot.populated
        ? `${slot.size_mb} MB ${slot.memory_type}${slot.speed_mhz ? ` @ ${slot.speed_mhz} MT/s` : ""}`
        : "Not Installed",
      helpTitle: `Memory Device (${slot.locator})`,
      help: slot.populated
        ? `SMBIOS Type 17 reports ${slot.size_mb} MB of ${slot.memory_type} manufactured by ${slot.manufacturer}.`
        : "This physical motherboard DIMM slot currently has no memory module installed."
    }));

    return [
      { section: "BIOS & Firmware Information (Live Scanned)" },
      { label: "BIOS Vendor", value: s.bios.vendor, helpTitle: "BIOS Vendor", help: "Firmware vendor scanned from SMBIOS Type 0." },
      { label: "BIOS Version", value: s.bios.version, helpTitle: "BIOS Version", help: "Active motherboard firmware revision." },
      { label: "Release Date", value: s.bios.release_date, helpTitle: "BIOS Release Date", help: "Firmware build date from SPI Flash SMBIOS table." },
      { label: "Firmware Mode", value: s.bios.firmware_type, cls: "ok", helpTitle: "Firmware Interface", help: "UEFI replaces legacy 16-bit BIOS with 64-bit boot services, GPT disks, and Secure Boot." },
      { label: "SMBIOS Revision", value: `v${s.bios.smbios_version}`, helpTitle: "SMBIOS Revision", help: `Scanned ${s.smbios_tables.length} raw SMBIOS structures in ${s.scan_duration_ms} ms.` },

      { section: "Motherboard & Processor" },
      { label: "Motherboard", value: `${s.baseboard.manufacturer} ${s.baseboard.product}`, helpTitle: "Baseboard", help: `Board revision ${s.baseboard.version} • Chassis: ${s.baseboard.chassis_type}.` },
      { label: "Processor", value: s.cpu.brand, helpTitle: "CPU Identification", help: `${s.cpu.physical_cores} physical cores / ${s.cpu.logical_threads} logical threads on socket ${s.cpu.socket}.` },
      { label: "Core / Thread Count", value: `${s.cpu.physical_cores}C / ${s.cpu.logical_threads}T (${s.cpu.architecture})`, helpTitle: "CPU Topology", help: `Base clock: ${s.cpu.base_clock_mhz} MHz • Max: ${s.cpu.max_clock_mhz} MHz.` },
      { label: "Host OS / Machine", value: `${s.os_name} (${s.hostname})`, helpTitle: "Host System", help: `Platform: ${s.platform} • Scan Mode: ${s.source_mode.toUpperCase()}.` },

      { section: `System Memory (${(s.memory.total_mb / 1024).toFixed(1)} GB Total)` },
      ...dimmRows
    ];
  }

  if (tab === "advanced") {
    return [
      { section: "CPU & Memory Configuration (Sandbox)" },
      makeSettingRow("xmp_profile"),
      makeSettingRow("virtualization_enabled"),
      { section: "PCI Subsystem Settings" },
      makeSettingRow("above_4g_decoding"),
      makeSettingRow("resizable_bar"),
      { section: "Storage & Power Management" },
      makeSettingRow("sata_mode"),
      makeSettingRow("wake_on_lan"),
      makeSettingRow("power_on_ac_loss"),
      makeSettingRow("numlock_state")
    ];
  }

  if (tab === "boot") {
    const bootRows = state.bootOrder.map((entry, idx) => ({
      label: `Boot Option #${idx + 1}`,
      sub: `${entry.id} • ${entry.device_path}`,
      value: entry.label,
      bootIndex: idx,
      helpTitle: `UEFI Boot Entry #${idx + 1}`,
      help: `Press + / - or use arrow buttons to reorder boot priority in Sandbox Mode. EFI Path: ${entry.device_path}`
    }));

    return [
      { section: "Boot Configuration" },
      makeSettingRow("fast_boot"),
      makeSettingRow("boot_logo_display"),
      { section: "UEFI Boot Option Priorities" },
      ...bootRows,
      { section: "Detected Storage Volumes" },
      ...s.storage.map((disk) => ({
        label: `${disk.name} (${disk.mount_point})`,
        sub: `${disk.kind} • ${disk.file_system}`,
        value: `${disk.available_gb} GB free / ${disk.total_gb} GB`,
        helpTitle: disk.name,
        help: `Mounted at ${disk.mount_point} (${disk.file_system}).`
      }))
    ];
  }

  if (tab === "security") {
    return [
      { section: "Hardware Security Status (Live Host)" },
      { label: "Host Secure Boot", value: s.security.secure_boot, cls: s.security.secure_boot === "Enabled" ? "ok" : "warn", helpTitle: "Secure Boot", help: "Detected directly from Windows Confirm-SecureBootUEFI." },
      { label: "TPM Security Device", value: s.security.tpm_status, cls: s.security.tpm_status.includes("Ready") ? "ok" : "warn", helpTitle: "TPM 2.0", help: "Trusted Platform Module status queried from the host OS." },
      { label: "Hardware Virtualization", value: s.security.virtualization, cls: s.security.virtualization.includes("Enabled") ? "ok" : "warn", helpTitle: "Virtualization Firmware", help: "Indicates whether AMD SVM or Intel VT-x is enabled." },
      { label: "Chassis Intrusion", value: s.security.chassis_intrusion, helpTitle: "Chassis Intrusion Sensor", help: "Reports physical enclosure tamper switch state." },
      { section: "Security Controls (Sandbox)" },
      makeSettingRow("secure_boot_enabled"),
      makeSettingRow("tpm_enabled")
    ];
  }

  if (tab === "exit") {
    return [
      { section: "Sandbox Session Actions" },
      {
        label: "Save Changes & Simulate Reboot (F10)",
        value: "Execute",
        action: () => openSaveModal(),
        helpTitle: "Save & Reset (Sandbox)",
        help: "Reviews all modified Sandbox BIOS settings and replays the POST boot screen with buzzer audio."
      },
      {
        label: "Discard Changes",
        value: "Revert All",
        action: () => {
          state.settings = structuredClone(state.originalSettings);
          state.bootOrder = structuredClone(state.snapshot.boot_order);
          updateChangesCounter();
          speaker.tick();
          renderCurrentTab();
        },
        helpTitle: "Discard Changes",
        help: "Reverts all unsaved Sandbox changes back to the initial host scan."
      },
      {
        label: "Load Optimized Defaults (F9)",
        value: "Reset",
        action: () => openDefaultsModal(),
        helpTitle: "Load Optimized Defaults",
        help: "Restores recommended safe BIOS defaults."
      },
      {
        label: "Export BIOS & Hardware Snapshot (JSON)",
        value: "Download .json",
        action: () => exportSnapshotJson(),
        helpTitle: "Export Snapshot",
        help: "Downloads a complete JSON report usable in the Snapshot Diff tab."
      },
      { section: "Real Host Firmware Action (Windows Only)" },
      {
        label: "Restart Directly Into Real Windows UEFI Firmware",
        sub: "Executes `shutdown /r /fw /t 5` with double confirmation (Requires Admin on Windows)",
        value: "Reboot to UEFI",
        cls: "fail",
        action: () => openRebootUefiModal(),
        helpTitle: "Restart to Real UEFI",
        help: "Safely instructs Windows to reboot straight into your motherboard's physical UEFI Setup without mashing DEL/F2."
      }
    ];
  }

  return [];
}

function makeSettingRow(key) {
  const def = SETTING_DEFS[key];
  const val = state.settings[key];
  const modified = val !== state.originalSettings[key];
  return {
    settingKey: key,
    label: def.label,
    value: formatSettingValue(val),
    editable: true,
    modified,
    helpTitle: def.label,
    help: def.help
  };
}

function buildStructuredListHtml(items) {
  let html = "";
  let inList = false;
  let idx = 0;

  for (const item of items) {
    if (item.section) {
      if (inList) html += "</div>";
      html += `<div class="section-heading">${escapeHtml(item.section)}</div><div class="bios-list">`;
      inList = true;
      continue;
    }

    if (!inList) {
      html += `<div class="bios-list">`;
      inList = true;
    }

    const isSelected = idx === state.selectedIndex;
    const valClasses = [
      "row-value",
      item.editable ? "editable" : "",
      item.modified ? "modified" : "",
      item.cls || ""
    ]
      .filter(Boolean)
      .join(" ");

    const bootBtns =
      typeof item.bootIndex === "number"
        ? `<span class="boot-controls">
             <button type="button" class="boot-mini-btn" data-boot-move="-1" data-boot-idx="${item.bootIndex}" title="Move Up">↑</button>
             <button type="button" class="boot-mini-btn" data-boot-move="1" data-boot-idx="${item.bootIndex}" title="Move Down">↓</button>
           </span>`
        : "";

    html += `
      <div class="bios-row ${isSelected ? "selected" : ""}" data-row-index="${idx}">
        <div>
          <span class="row-label">${escapeHtml(item.label)}</span>
          ${item.sub ? `<span class="row-sub">${escapeHtml(item.sub)}</span>` : ""}
        </div>
        <div class="${valClasses}">
          ${escapeHtml(item.value)}${bootBtns}
        </div>
      </div>
    `;
    idx += 1;
  }

  if (inList) html += "</div>";

  if (state.activeTab === "exit") {
    const diffs = getModifiedSettings();
    html += `<div class="section-heading">Modified Settings Diff (${diffs.length})</div>`;
    if (diffs.length === 0) {
      html += `<p style="color: var(--text-muted); font-size: 13px;">No Sandbox settings have been modified yet.</p>`;
    } else {
      html += `<table class="bios-table"><thead><tr><th>Setting</th><th>Original</th><th>New (Sandbox)</th></tr></thead><tbody>`;
      for (const diff of diffs) {
        html += `<tr><td>${escapeHtml(diff.label)}</td><td>${escapeHtml(diff.from)}</td><td><strong>${escapeHtml(diff.to)}</strong></td></tr>`;
      }
      html += `</tbody></table>`;
    }
  }

  return html;
}

function bindListInteractions(selectable) {
  panelContent.querySelectorAll(".bios-row").forEach((row) => {
    const i = Number(row.dataset.rowIndex);
    row.addEventListener("click", (e) => {
      const moveBtn = e.target.closest("[data-boot-move]");
      if (moveBtn) {
        e.stopPropagation();
        moveBootEntry(Number(moveBtn.dataset.bootIdx), Number(moveBtn.dataset.bootMove));
        return;
      }
      const alreadySelected = state.selectedIndex === i;
      state.selectedIndex = i;
      speaker.tick();
      renderCurrentTab();
      const item = selectable[i];
      if (alreadySelected || item?.action) {
        activateItem(item);
      }
    });
    row.addEventListener("dblclick", () => {
      activateItem(selectable[i]);
    });
  });
}

function updateHelpPanel(item) {
  if (!item) {
    helpTitle.textContent = "BIOScope Inspector";
    helpDescription.textContent =
      "Use arrow keys or mouse to explore scanned hardware, firmware audit, motherboard map, Q-Fan curve, SMBIOS hex dumps, and snapshot diff.";
    return;
  }
  helpTitle.textContent = item.helpTitle || item.label;
  helpDescription.textContent = item.help || "";
}

function activateItem(item) {
  if (!item) return;
  if (item.action) {
    item.action();
    return;
  }
  if (item.settingKey) {
    openSettingPicker(item.settingKey);
  }
}

function cycleSetting(key, delta) {
  const def = SETTING_DEFS[key];
  if (!def) return;
  const idx = def.options.indexOf(state.settings[key]);
  const next = (idx + delta + def.options.length) % def.options.length;
  state.settings[key] = def.options[next];
  speaker.tick();
  updateChangesCounter();
  renderCurrentTab();
}

function moveBootEntry(index, delta) {
  const target = index + delta;
  if (target < 0 || target >= state.bootOrder.length) return;
  const tmp = state.bootOrder[index];
  state.bootOrder[index] = state.bootOrder[target];
  state.bootOrder[target] = tmp;
  state.selectedIndex = Math.max(0, state.selectedIndex + delta);
  speaker.tick();
  renderCurrentTab();
}

// ==========================================================================
// Feature 1: Firmware & Gaming Readiness Audit Tab
// ==========================================================================
function renderAuditTab() {
  const s = state.snapshot;
  const audit = s?.audit || DEMO_SNAPSHOT.audit;

  panelContent.innerHTML = `
    <div class="section-heading">Firmware, Windows 11 &amp; Gaming Readiness Audit</div>
    <div class="audit-hero">
      <div class="audit-grade-box">
        <div class="audit-grade-letter">${escapeHtml(audit.grade)}</div>
        <div class="audit-grade-score">${audit.score} / 100</div>
      </div>
      <div style="flex:1;min-width:220px;">
        <div style="font-size:16px;font-weight:700;margin-bottom:4px;">Automated Host Firmware Health Score</div>
        <p style="margin:0 0 8px;color:var(--text-muted);">${escapeHtml(audit.summary)}</p>
        <div style="font-family:var(--font-mono);font-size:11px;color:var(--text-muted);">
          Scanned Host: <strong>${escapeHtml(s.hostname)}</strong> • Mode: <strong>${escapeHtml(s.source_mode.toUpperCase())}</strong> • Completed in ${s.scan_duration_ms} ms
        </div>
      </div>
      <button type="button" class="bios-btn" id="audit-rescan-btn">Re-Scan Host Now</button>
    </div>

    <div class="audit-cards">
      ${audit.checks
        .map(
          (c) => `
        <div class="audit-card">
          <div class="audit-card-head">
            <strong>${escapeHtml(c.title)}</strong>
            <span class="audit-badge ${escapeHtml(c.status)}">${escapeHtml(c.status)}</span>
          </div>
          <div style="font-family:var(--font-mono);font-size:11px;color:var(--text-accent);">${escapeHtml(c.category)}</div>
          <div style="font-size:13px;">${escapeHtml(c.detail)}</div>
          <div style="font-size:12px;color:var(--text-muted);margin-top:auto;">→ ${escapeHtml(c.recommendation)}</div>
        </div>`
        )
        .join("")}
    </div>
  `;

  document.getElementById("audit-rescan-btn").addEventListener("click", () => {
    speaker.confirm();
    fetchSystemSnapshot(true);
  });

  updateHelpPanel({
    helpTitle: "Firmware & Gaming Audit",
    help: "Evaluates real host UEFI mode, Secure Boot (Windows 11 / Valorant Vanguard / FACEIT), TPM 2.0, CPU Virtualization (WSL2 / Docker), RAM XMP/EXPO topology, and BIOS release date age."
  });
}

// ==========================================================================
// Feature 2: Interactive "Board Explorer" SVG Motherboard Map
// ==========================================================================
function renderBoardMapTab() {
  const s = state.snapshot;
  const slots = s.memory.slots || [];
  const devs = s.hardware_devices || [];
  const gpus = devs.filter((d) => d.category === "GPU");
  const storages = devs.filter((d) => d.category === "Storage");
  const nics = devs.filter((d) => d.category === "Network");
  const audios = devs.filter((d) => d.category === "Audio");

  const zones = {
    cpu: {
      title: `CPU Socket (${s.cpu.socket})`,
      rows: [
        ["Processor", s.cpu.brand],
        ["Vendor", s.cpu.vendor],
        ["Topology", `${s.cpu.physical_cores} Cores / ${s.cpu.logical_threads} Threads`],
        ["Clock", `Base ${s.cpu.base_clock_mhz} MHz / Max ${s.cpu.max_clock_mhz} MHz`],
        ["Virtualization", s.security.virtualization]
      ]
    },
    dimm: {
      title: `Memory DIMM Banks (${(s.memory.total_mb / 1024).toFixed(1)} GB)`,
      rows: slots.map((sl) => [
        sl.locator,
        sl.populated ? `${sl.size_mb} MB ${sl.memory_type}${sl.speed_mhz ? ` @ ${sl.speed_mhz} MT/s` : ""} (${sl.manufacturer})` : "Empty"
      ])
    },
    gpu: {
      title: "PCIe x16 Graphics / Expansion",
      rows: gpus.length
        ? gpus.map((g) => [g.slot, `${g.name} — ${g.details}`])
        : [["PCIe x16_1", "No discrete GPU reported by host OS / container"]]
    },
    m2: {
      title: "M.2 NVMe & Storage Ports",
      rows: storages.length
        ? storages.map((st) => [st.slot, `${st.name} (${st.details})`])
        : s.storage.map((st) => [st.mount_point, `${st.name} — ${st.total_gb} GB ${st.kind}`])
    },
    io: {
      title: "Rear I/O — Network & Audio",
      rows: [
        ...(nics.length ? nics.map((n) => [n.slot, `${n.name} (${n.details})`]) : [["LAN", "No physical NIC detected"]]),
        ...(audios.length ? audios.map((a) => [a.slot, `${a.name} (${a.vendor})`]) : [])
      ]
    },
    bios: {
      title: "SPI BIOS Flash & Chipset",
      rows: [
        ["Baseboard", `${s.baseboard.manufacturer} ${s.baseboard.product}`],
        ["Firmware Vendor", s.bios.vendor],
        ["BIOS Version", `${s.bios.version} (${s.bios.release_date})`],
        ["Firmware Type", `${s.bios.firmware_type} / SMBIOS v${s.bios.smbios_version}`],
        ["TPM 2.0", s.security.tpm_status]
      ]
    }
  };

  const activeZone = zones[state.selectedBoardZone] || zones.cpu;

  const dimmColor = (idx) => {
    const sl = slots[idx];
    return sl && sl.populated ? "#22c55e" : "#475569";
  };

  panelContent.innerHTML = `
    <div class="section-heading">Board Explorer — Interactive Motherboard Hardware Map</div>
    <div class="board-layout">
      <div class="board-svg-wrap">
        <svg class="mobo-svg" viewBox="0 0 460 360" xmlns="http://www.w3.org/2000/svg">
          <!-- PCB Outline -->
          <rect x="10" y="10" width="440" height="340" rx="10" fill="#111827" stroke="#334155" stroke-width="2.5"/>
          <text x="24" y="336" fill="#64748b" font-family="monospace" font-size="11">${escapeHtml(s.baseboard.product.slice(0, 42))}</text>

          <!-- Rear I/O Shield (LAN / USB / Audio) -->
          <g class="mobo-zone ${state.selectedBoardZone === "io" ? "active-zone" : ""}" data-zone="io">
            <rect x="24" y="24" width="66" height="142" rx="4" fill="#1e293b" stroke="#38bdf8" stroke-width="1.5"/>
            <text x="57" y="92" fill="#e2e8f0" font-family="monospace" font-size="11" text-anchor="middle">REAR I/O</text>
            <text x="57" y="108" fill="#94a3b8" font-family="monospace" font-size="9" text-anchor="middle">LAN / AUDIO</text>
          </g>

          <!-- CPU Socket -->
          <g class="mobo-zone ${state.selectedBoardZone === "cpu" ? "active-zone" : ""}" data-zone="cpu">
            <rect x="130" y="42" width="128" height="118" rx="6" fill="#1e293b" stroke="#f59e0b" stroke-width="2"/>
            <rect x="148" y="60" width="92" height="82" rx="4" fill="#0f172a" stroke="#fbbf24" stroke-dasharray="4 3"/>
            <text x="194" y="98" fill="#fef08a" font-family="monospace" font-size="12" font-weight="bold" text-anchor="middle">CPU SOCKET</text>
            <text x="194" y="114" fill="#cbd5e1" font-family="monospace" font-size="10" text-anchor="middle">${escapeHtml(s.cpu.socket)} • ${s.cpu.physical_cores}C/${s.cpu.logical_threads}T</text>
          </g>

          <!-- 4 DIMM Slots -->
          <g class="mobo-zone ${state.selectedBoardZone === "dimm" ? "active-zone" : ""}" data-zone="dimm">
            <rect x="288" y="34" width="136" height="136" rx="5" fill="#0f172a" stroke="#334155" stroke-width="1.5"/>
            <rect x="302" y="44" width="16" height="108" rx="2" fill="${dimmColor(0)}"/>
            <rect x="330" y="44" width="16" height="108" rx="2" fill="${dimmColor(1)}"/>
            <rect x="358" y="44" width="16" height="108" rx="2" fill="${dimmColor(2)}"/>
            <rect x="386" y="44" width="16" height="108" rx="2" fill="${dimmColor(3)}"/>
            <text x="356" y="165" fill="#e2e8f0" font-family="monospace" font-size="10" text-anchor="middle">DIMM A1-B2 (${(s.memory.total_mb / 1024).toFixed(0)} GB)</text>
          </g>

          <!-- M.2 NVMe Slot -->
          <g class="mobo-zone ${state.selectedBoardZone === "m2" ? "active-zone" : ""}" data-zone="m2">
            <rect x="112" y="182" width="194" height="32" rx="4" fill="#1e293b" stroke="#22c55e" stroke-width="1.5"/>
            <text x="209" y="202" fill="#86efac" font-family="monospace" font-size="11" text-anchor="middle">M.2 NVMe / STORAGE (${storages.length || s.storage.length})</text>
          </g>

          <!-- Primary PCIe x16 GPU Slot -->
          <g class="mobo-zone ${state.selectedBoardZone === "gpu" ? "active-zone" : ""}" data-zone="gpu">
            <rect x="52" y="232" width="254" height="36" rx="4" fill="#1e293b" stroke="#ef4444" stroke-width="2"/>
            <text x="179" y="254" fill="#fecaca" font-family="monospace" font-size="11" font-weight="bold" text-anchor="middle">PCIe x16_1 GPU (${gpus.length ? escapeHtml(gpus[0].name.slice(0, 22)) : "PCIe Bus"})</text>
          </g>

          <!-- Chipset / SPI BIOS Flash -->
          <g class="mobo-zone ${state.selectedBoardZone === "bios" ? "active-zone" : ""}" data-zone="bios">
            <rect x="330" y="204" width="96" height="96" rx="6" fill="#1e293b" stroke="#a855f7" stroke-width="2"/>
            <text x="378" y="246" fill="#e9d5ff" font-family="monospace" font-size="11" font-weight="bold" text-anchor="middle">CHIPSET</text>
            <text x="378" y="262" fill="#cbd5e1" font-family="monospace" font-size="10" text-anchor="middle">SPI BIOS ROM</text>
            <text x="378" y="276" fill="#a855f7" font-family="monospace" font-size="9" text-anchor="middle">v${escapeHtml(s.bios.version.slice(0, 12))}</text>
          </g>
        </svg>
      </div>

      <div class="board-detail-card">
        <h3>${escapeHtml(activeZone.title)}</h3>
        <table class="bios-table">
          <tbody>
            ${activeZone.rows
              .map(([k, v]) => `<tr><td style="width:38%;color:var(--text-muted);">${escapeHtml(k)}</td><td>${escapeHtml(v)}</td></tr>`)
              .join("")}
          </tbody>
        </table>
      </div>
    </div>

    <div class="section-heading">All Scanned PCIe / Platform Hardware Devices (${devs.length})</div>
    <table class="bios-table">
      <thead>
        <tr><th>Category</th><th>Slot</th><th>Device</th><th>Vendor</th><th>Details</th><th>Status</th></tr>
      </thead>
      <tbody>
        ${
          devs.length
            ? devs
                .map(
                  (d) => `<tr>
                    <td><strong>${escapeHtml(d.category)}</strong></td>
                    <td>${escapeHtml(d.slot)}</td>
                    <td>${escapeHtml(d.name)}</td>
                    <td>${escapeHtml(d.vendor)}</td>
                    <td>${escapeHtml(d.details)}</td>
                    <td>${escapeHtml(d.status)}</td>
                  </tr>`
                )
                .join("")
            : `<tr><td colspan="6">No peripheral devices detected in current environment.</td></tr>`
        }
      </tbody>
    </table>
  `;

  panelContent.querySelectorAll(".mobo-zone").forEach((z) => {
    z.addEventListener("click", () => {
      state.selectedBoardZone = z.dataset.zone;
      speaker.tick();
      renderBoardMapTab();
    });
  });

  updateHelpPanel({
    helpTitle: "Board Explorer",
    help: "Click any component on the interactive motherboard map (CPU Socket, DIMM slots, M.2 NVMe, PCIe GPU, Rear I/O, or Chipset/SPI BIOS) to inspect real scanned hardware."
  });
}

// ==========================================================================
// Feature 4: Monitor Tab + Draggable Interactive Q-Fan Curve Editor
// ==========================================================================
function renderMonitorTab() {
  const tele = state.telemetry || {
    cpu_temp_c: 42.0,
    motherboard_temp_c: 32.0,
    cpu_fan_rpm: 1200,
    chassis_fan_rpm: 880,
    vcore_v: 1.18,
    dram_v: 1.35,
    v3_3: 3.31,
    v5_0: 5.02,
    v12_0: 12.05,
    sensors_simulated: true,
    sensor_source: "Connecting..."
  };

  panelContent.innerHTML = `
    <div class="section-heading">Real-Time Thermal &amp; Fan Monitor</div>
    <div class="sensor-banner">
      <div>
        <span id="mon-sensor-pill" class="sensor-pill ${tele.sensors_simulated ? "sim" : "real"}">
          ${tele.sensors_simulated ? "ESTIMATED / SIMULATED" : "LIVE HARDWARE SENSORS"}
        </span>
        <span id="mon-sensor-source" style="margin-left:8px;">${escapeHtml(tele.sensor_source || "")}</span>
      </div>
      <div style="color:var(--text-muted);font-size:11px;">Run LibreHardwareMonitor in the background on Windows for live WMI temperatures, fans &amp; voltages.</div>
    </div>

    <div class="monitor-grid">
      <div class="monitor-card">
        <div class="monitor-card-label">CPU Temperature</div>
        <div class="monitor-card-val" id="mon-cpu-temp">${tele.cpu_temp_c.toFixed(1)} °C</div>
      </div>
      <div class="monitor-card">
        <div class="monitor-card-label">Motherboard Temp</div>
        <div class="monitor-card-val" id="mon-mb-temp">${tele.motherboard_temp_c.toFixed(1)} °C</div>
      </div>
      <div class="monitor-card">
        <div class="monitor-card-label">CPU Fan Speed</div>
        <div class="monitor-card-val" id="mon-cpu-fan">${tele.cpu_fan_rpm} RPM</div>
      </div>
      <div class="monitor-card">
        <div class="monitor-card-label">Chassis Fan Speed</div>
        <div class="monitor-card-val" id="mon-cha-fan">${tele.chassis_fan_rpm} RPM</div>
      </div>
    </div>

    <div class="chart-box">
      <div class="chart-header">
        <span>Interactive Q-Fan PWM Curve Editor (Drag Points)</span>
        <div class="preset-row">
          ${Object.keys(FAN_PRESETS)
            .map(
              (p) =>
                `<button type="button" class="bios-btn ${state.settings.fan_profile === p ? "active" : ""}" data-fan-preset="${escapeHtml(p)}">${escapeHtml(p)}</button>`
            )
            .join("")}
        </div>
      </div>
      <svg id="fancurve-svg" class="fancurve-svg" viewBox="0 0 460 200"></svg>
      <div id="fancurve-readout" style="font-family:var(--font-mono);font-size:11px;color:var(--text-muted);margin-top:4px;"></div>
    </div>

    <div class="chart-box">
      <div class="chart-header">
        <span>CPU Temperature Trend (Last 40s)</span>
        <span id="mon-sensor-note">${escapeHtml(tele.sensor_source || "")}</span>
      </div>
      <svg id="temp-sparkline" class="sparkline-svg" viewBox="0 0 400 100" preserveAspectRatio="none"></svg>
    </div>

    <div class="section-heading">Voltage Monitor</div>
    <div class="bios-list">
      <div class="bios-row"><span class="row-label">CPU Core Voltage (VCore)</span><span class="row-value" id="mon-vcore">${tele.vcore_v.toFixed(3)} V</span></div>
      <div class="bios-row"><span class="row-label">DRAM Voltage</span><span class="row-value" id="mon-dram">${tele.dram_v.toFixed(3)} V</span></div>
      <div class="bios-row"><span class="row-label">+3.3V Rail</span><span class="row-value" id="mon-v33">${tele.v3_3.toFixed(3)} V</span></div>
      <div class="bios-row"><span class="row-label">+5.0V Rail</span><span class="row-value" id="mon-v50">${tele.v5_0.toFixed(3)} V</span></div>
      <div class="bios-row"><span class="row-label">+12.0V Rail</span><span class="row-value" id="mon-v12">${tele.v12_0.toFixed(3)} V</span></div>
    </div>
  `;

  panelContent.querySelectorAll("[data-fan-preset]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const preset = btn.dataset.fanPreset;
      state.settings.fan_profile = preset;
      state.fanCurve = structuredClone(FAN_PRESETS[preset]);
      speaker.tick();
      updateChangesCounter();
      renderMonitorTab();
    });
  });

  bindFanCurveDrag();
  drawFanCurveSvg();
  drawTempSparkline();

  updateHelpPanel({
    helpTitle: "Q-Fan Curve & Hardware Monitor",
    help: "Drag the 4 control nodes on the Q-Fan PWM graph to customize temperature-to-fan-duty curves, or pick a factory preset (Silent, Standard, Turbo, Full Speed)."
  });
}

function drawFanCurveSvg() {
  const svg = document.getElementById("fancurve-svg");
  const readout = document.getElementById("fancurve-readout");
  if (!svg) return;

  const padL = 42;
  const padR = 16;
  const padT = 14;
  const padB = 26;
  const W = 460 - padL - padR;
  const H = 200 - padT - padB;

  const xOf = (temp) => padL + ((temp - 20) / 80) * W; // 20°C..100°C
  const yOf = (duty) => padT + (1 - duty / 100) * H; // 0%..100%

  const pts = state.fanCurve;
  const poly = pts.map((p) => `${xOf(p.temp).toFixed(1)},${yOf(p.duty).toFixed(1)}`).join(" ");
  const area = `${xOf(pts[0].temp).toFixed(1)},${yOf(0).toFixed(1)} ${poly} ${xOf(pts[pts.length - 1].temp).toFixed(1)},${yOf(0).toFixed(1)}`;

  const liveTemp = state.telemetry?.cpu_temp_c ?? 42;
  const liveDuty = evalFanCurveDuty(liveTemp);

  let grid = "";
  for (let d = 0; d <= 100; d += 25) {
    const y = yOf(d);
    grid += `<line x1="${padL}" y1="${y}" x2="${padL + W}" y2="${y}" stroke="currentColor" stroke-opacity="0.16" stroke-dasharray="3 3"/>`;
    grid += `<text x="${padL - 6}" y="${y + 4}" fill="currentColor" opacity="0.65" font-family="monospace" font-size="10" text-anchor="end">${d}%</text>`;
  }
  for (let deg = 20; deg <= 100; deg += 20) {
    const x = xOf(deg);
    grid += `<line x1="${x}" y1="${padT}" x2="${x}" y2="${padT + H}" stroke="currentColor" stroke-opacity="0.16" stroke-dasharray="3 3"/>`;
    grid += `<text x="${x}" y="${padT + H + 15}" fill="currentColor" opacity="0.65" font-family="monospace" font-size="10" text-anchor="middle">${deg}°C</text>`;
  }

  const handles = pts
    .map(
      (p, i) => `
      <circle class="fancurve-handle" data-pt="${i}" cx="${xOf(p.temp).toFixed(1)}" cy="${yOf(p.duty).toFixed(1)}" r="7" fill="var(--bg-panel)" stroke="var(--accent-stroke)" stroke-width="2.5"/>
      <text x="${xOf(p.temp).toFixed(1)}" y="${(yOf(p.duty) - 10).toFixed(1)}" fill="currentColor" font-family="monospace" font-size="10" text-anchor="middle">${p.temp}°/${p.duty}%</text>
    `
    )
    .join("");

  svg.innerHTML = `
    ${grid}
    <polygon points="${area}" fill="var(--accent-stroke)" fill-opacity="0.14"/>
    <polyline points="${poly}" fill="none" stroke="var(--accent-stroke)" stroke-width="2.5"/>
    <circle cx="${xOf(Math.min(100, Math.max(20, liveTemp))).toFixed(1)}" cy="${yOf(liveDuty).toFixed(1)}" r="5" fill="#22c55e" stroke="#ffffff" stroke-width="1.5"/>
    ${handles}
  `;

  if (readout) {
    readout.textContent = `Live Operating Point: ${liveTemp.toFixed(1)} °C → Target PWM Duty ${liveDuty}% • Curve: ${pts
      .map((p) => `${p.temp}°C:${p.duty}%`)
      .join(" | ")}`;
  }
}

function bindFanCurveDrag() {
  const svg = document.getElementById("fancurve-svg");
  if (!svg) return;
  let draggingIdx = null;

  const updatePointFromEvent = (e) => {
    if (draggingIdx === null) return;
    const rect = svg.getBoundingClientRect();
    const scaleX = 460 / rect.width;
    const scaleY = 200 / rect.height;
    const x = (e.clientX - rect.left) * scaleX;
    const y = (e.clientY - rect.top) * scaleY;

    const padL = 42;
    const padR = 16;
    const padT = 14;
    const padB = 26;
    const W = 460 - padL - padR;
    const H = 200 - padT - padB;

    let temp = Math.round(20 + ((x - padL) / W) * 80);
    let duty = Math.round((1 - (y - padT) / H) * 100);

    const minTemp = draggingIdx === 0 ? 20 : state.fanCurve[draggingIdx - 1].temp + 4;
    const maxTemp = draggingIdx === state.fanCurve.length - 1 ? 98 : state.fanCurve[draggingIdx + 1].temp - 4;

    temp = Math.max(minTemp, Math.min(maxTemp, temp));
    duty = Math.max(10, Math.min(100, duty));

    state.fanCurve[draggingIdx] = { temp, duty };
    state.settings.fan_profile = "Custom Curve";
    drawFanCurveSvg();
  };

  svg.addEventListener("pointerdown", (e) => {
    const handle = e.target.closest(".fancurve-handle");
    if (!handle) return;
    draggingIdx = Number(handle.dataset.pt);
    svg.setPointerCapture(e.pointerId);
    updatePointFromEvent(e);
  });

  svg.addEventListener("pointermove", updatePointFromEvent);

  svg.addEventListener("pointerup", () => {
    if (draggingIdx !== null) {
      draggingIdx = null;
      updateChangesCounter();
      speaker.tick();
    }
  });
}

function updateMonitorLiveDom() {
  const tele = state.telemetry;
  if (!tele) return;
  const set = (id, val) => {
    const el = document.getElementById(id);
    if (el) el.textContent = val;
  };
  set("mon-cpu-temp", `${tele.cpu_temp_c.toFixed(1)} °C`);
  set("mon-mb-temp", `${tele.motherboard_temp_c.toFixed(1)} °C`);
  set("mon-cpu-fan", `${tele.cpu_fan_rpm} RPM`);
  set("mon-cha-fan", `${tele.chassis_fan_rpm} RPM`);
  set("mon-vcore", `${tele.vcore_v.toFixed(3)} V`);
  set("mon-dram", `${tele.dram_v.toFixed(3)} V`);
  set("mon-v33", `${tele.v3_3.toFixed(3)} V`);
  set("mon-v50", `${tele.v5_0.toFixed(3)} V`);
  set("mon-v12", `${tele.v12_0.toFixed(3)} V`);
  set("mon-sensor-source", tele.sensor_source || "");
  set("mon-sensor-note", tele.sensor_source || "");

  const pill = document.getElementById("mon-sensor-pill");
  if (pill) {
    pill.className = `sensor-pill ${tele.sensors_simulated ? "sim" : "real"}`;
    pill.textContent = tele.sensors_simulated ? "ESTIMATED / SIMULATED" : "LIVE HARDWARE SENSORS";
  }
  drawTempSparkline();
  drawFanCurveSvg();
}

function drawTempSparkline() {
  const svg = document.getElementById("temp-sparkline");
  if (!svg || state.tempHistory.length < 2) return;
  const pts = state.tempHistory;
  const min = Math.min(25, ...pts);
  const max = Math.max(85, ...pts);
  const coords = pts
    .map((v, i) => {
      const x = (i / (pts.length - 1)) * 400;
      const y = 92 - ((v - min) / (max - min)) * 84;
      return `${x.toFixed(1)},${y.toFixed(1)}`;
    })
    .join(" ");

  svg.innerHTML = `
    <line x1="0" y1="25" x2="400" y2="25" stroke="currentColor" stroke-opacity="0.15" stroke-dasharray="4 4"/>
    <line x1="0" y1="55" x2="400" y2="55" stroke="currentColor" stroke-opacity="0.15" stroke-dasharray="4 4"/>
    <line x1="0" y1="85" x2="400" y2="85" stroke="currentColor" stroke-opacity="0.15" stroke-dasharray="4 4"/>
    <polyline fill="none" stroke="var(--accent-stroke)" stroke-width="2.5" points="${coords}" />
  `;
}

// ==========================================================================
// SMBIOS Raw Table + Hex & ASCII Dump Inspector
// ==========================================================================
function formatHexAsciiDump(rawHex) {
  if (!rawHex) return "(no raw bytes available)";
  const tokens = rawHex.trim().split(/\s+/).filter(Boolean);
  const lines = [];
  for (let offset = 0; offset < tokens.length; offset += 16) {
    const chunk = tokens.slice(offset, offset + 16);
    const addr = offset.toString(16).toUpperCase().padStart(4, "0");
    const left = chunk.slice(0, 8).join(" ").padEnd(23, " ");
    const right = chunk.slice(8, 16).join(" ").padEnd(23, " ");
    const ascii = chunk
      .map((h) => {
        const code = parseInt(h, 16);
        return code >= 32 && code <= 126 ? String.fromCharCode(code) : ".";
      })
      .join("");
    lines.push(
      `<span class="hex-offset">${addr}</span>  ${left}  ${right}  |<span class="hex-ascii">${escapeHtml(ascii)}</span>|`
    );
  }
  return lines.join("\n");
}

function renderSmbiosTab() {
  const allRows = state.snapshot?.smbios_tables || [];
  const rows = allRows.filter((r) => {
    if (!state.smbiosFilter) return true;
    const q = state.smbiosFilter.toLowerCase();
    return (
      r.name.toLowerCase().includes(q) ||
      r.summary.toLowerCase().includes(q) ||
      String(r.table_type).includes(q) ||
      r.handle.toLowerCase().includes(q)
    );
  });

  const selectedRow = rows.find((r) => r.handle === state.selectedSmbiosHandle) || rows[0] || null;
  if (selectedRow) state.selectedSmbiosHandle = selectedRow.handle;

  panelContent.innerHTML = `
    <div class="section-heading">SMBIOS / DMI Table &amp; Raw Hex Inspector</div>
    <div class="search-bar">
      <input id="smbios-search" class="bios-input" type="search" placeholder="Filter by type, handle, or keyword (e.g. Memory, BIOS, 17)..." value="${escapeHtml(state.smbiosFilter)}">
      <button type="button" class="bios-btn" id="smbios-export-btn">Export JSON</button>
    </div>
    <table class="bios-table">
      <thead>
        <tr><th>Handle</th><th>Type</th><th>Structure</th><th>Size</th><th>Decoded Summary</th></tr>
      </thead>
      <tbody>
        ${
          rows.length
            ? rows
                .map(
                  (r) => `
            <tr class="smbios-row ${selectedRow && r.handle === selectedRow.handle ? "active-hex" : ""}" data-handle="${escapeHtml(r.handle)}">
              <td>${escapeHtml(r.handle)}</td>
              <td>Type ${r.table_type}</td>
              <td>${escapeHtml(r.name)}</td>
              <td>${r.byte_length ?? "?"} B</td>
              <td>${escapeHtml(r.summary)}</td>
            </tr>`
                )
                .join("")
            : `<tr><td colspan="5">No matching SMBIOS structures found.</td></tr>`
        }
      </tbody>
    </table>

    ${
      selectedRow
        ? `
      <div class="hex-inspector">
        <div class="hex-header">
          <div>
            <strong>Raw SMBIOS Binary / Hex &amp; ASCII Dump</strong> —
            <span>${escapeHtml(selectedRow.handle)} • Type ${selectedRow.table_type} (${escapeHtml(selectedRow.name)}) • ${selectedRow.byte_length ?? "?"} bytes</span>
          </div>
          <button type="button" class="bios-btn" id="copy-hex-btn">Copy Hex</button>
        </div>
        <pre class="hex-dump">${formatHexAsciiDump(selectedRow.raw_hex)}</pre>
      </div>`
        : ""
    }
  `;

  const input = document.getElementById("smbios-search");
  input.addEventListener("input", (e) => {
    state.smbiosFilter = e.target.value;
    renderSmbiosTab();
    const fresh = document.getElementById("smbios-search");
    fresh.focus();
    fresh.setSelectionRange(fresh.value.length, fresh.value.length);
  });

  document.getElementById("smbios-export-btn").addEventListener("click", exportSnapshotJson);

  panelContent.querySelectorAll(".smbios-row").forEach((tr) => {
    tr.addEventListener("click", () => {
      state.selectedSmbiosHandle = tr.dataset.handle;
      speaker.tick();
      renderSmbiosTab();
    });
  });

  const copyBtn = document.getElementById("copy-hex-btn");
  if (copyBtn && selectedRow) {
    copyBtn.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(selectedRow.raw_hex || "");
        copyBtn.textContent = "Copied!";
        speaker.confirm();
        setTimeout(() => {
          copyBtn.textContent = "Copy Hex";
        }, 1200);
      } catch {
        // clipboard unavailable
      }
    });
  }

  updateHelpPanel({
    helpTitle: "SMBIOS / Hex Inspector",
    help: "Click any decoded SMBIOS table row to inspect its raw binary header, formatted fields, and null-terminated string pool in Hex + ASCII format."
  });
}

// ==========================================================================
// Feature 6: BIOS Snapshot Diff (Before / After Firmware Update Comparison)
// ==========================================================================
function extractSnapshotFields(snap) {
  const s = snap?.snapshot || snap;
  if (!s || !s.bios) return null;
  return {
    "BIOS Vendor": s.bios.vendor,
    "BIOS Version": s.bios.version,
    "BIOS Release Date": s.bios.release_date,
    "Firmware Mode": s.bios.firmware_type,
    "SMBIOS Revision": `v${s.bios.smbios_version}`,
    Motherboard: `${s.baseboard?.manufacturer || ""} ${s.baseboard?.product || ""}`.trim(),
    Processor: s.cpu?.brand || "N/A",
    "Total Memory": `${((s.memory?.total_mb || 0) / 1024).toFixed(1)} GB`,
    "Memory Speed": s.memory?.speed_mhz ? `${s.memory.speed_mhz} MT/s` : "N/A",
    "Secure Boot": s.security?.secure_boot || "Unknown",
    "TPM 2.0": s.security?.tpm_status || "Unknown",
    Virtualization: s.security?.virtualization || "Unknown",
    "UEFI Boot Entries": String(s.boot_order?.length ?? 0),
    "SMBIOS Tables Count": String(s.smbios_tables?.length ?? 0),
    "Audit Grade": s.audit ? `${s.audit.grade} (${s.audit.score}/100)` : "N/A"
  };
}

function buildSampleOldBaseline() {
  const old = structuredClone(state.snapshot || DEMO_SNAPSHOT);
  old.bios.version = "1802 x64 (Pre-Update)";
  old.bios.release_date = "02/11/2024";
  old.memory.speed_mhz = 4800;
  old.security.secure_boot = "Disabled";
  old.audit = { score: 68, grade: "B", summary: "Older BIOS baseline", checks: [] };
  return old;
}

function renderDiffTab() {
  const afterSnap = state.diffTarget || state.snapshot;
  const beforeSnap = state.diffBaseline;

  const afterFields = extractSnapshotFields(afterSnap);
  const beforeFields = beforeSnap ? extractSnapshotFields(beforeSnap) : null;

  let tableHtml = `<p style="color:var(--text-muted);font-size:13px;">Load a previously exported BIOScope <code>.json</code> snapshot (or click <strong>Load Sample Older BIOS</strong>) to compare Before vs After firmware changes.</p>`;

  if (beforeFields && afterFields) {
    const keys = Object.keys(afterFields);
    let changedCount = 0;
    const rowsHtml = keys
      .map((k) => {
        const a = beforeFields[k] ?? "—";
        const b = afterFields[k] ?? "—";
        const changed = a !== b;
        if (changed) changedCount += 1;
        return `<tr class="${changed ? "diff-changed" : ""}">
          <td><strong>${escapeHtml(k)}</strong></td>
          <td>${escapeHtml(a)}</td>
          <td>${changed ? `<strong>${escapeHtml(b)}</strong>` : escapeHtml(b)}</td>
          <td>${changed ? `<span class="audit-badge warn">CHANGED</span>` : `<span class="audit-badge pass">SAME</span>`}</td>
        </tr>`;
      })
      .join("");

    tableHtml = `
      <div style="margin-bottom:8px;font-family:var(--font-mono);font-size:12px;">
        Comparison Result: <strong>${changedCount}</strong> field(s) changed between Baseline (Before) and Target (After).
      </div>
      <table class="bios-table">
        <thead>
          <tr><th>Firmware / Hardware Field</th><th>Before (Baseline)</th><th>After (${state.diffTarget ? "Uploaded JSON" : "Current Live Scan"})</th><th>Status</th></tr>
        </thead>
        <tbody>${rowsHtml}</tbody>
      </table>
    `;
  }

  panelContent.innerHTML = `
    <div class="section-heading">BIOS Snapshot Diff — Before / After Update Comparison</div>
    <div class="search-bar">
      <label class="bios-btn" style="display:inline-flex;align-items:center;gap:6px;">
        Load Before (.json)
        <input id="diff-before-file" type="file" accept=".json,application/json" style="display:none;">
      </label>
      <label class="bios-btn" style="display:inline-flex;align-items:center;gap:6px;">
        Load After (.json, optional)
        <input id="diff-after-file" type="file" accept=".json,application/json" style="display:none;">
      </label>
      <button type="button" class="bios-btn" id="diff-sample-btn">Load Sample Older BIOS</button>
      <button type="button" class="bios-btn" id="diff-export-btn">Export Current Snapshot</button>
      ${beforeSnap ? `<button type="button" class="bios-btn" id="diff-clear-btn">Clear</button>` : ""}
    </div>
    ${tableHtml}
  `;

  document.getElementById("diff-before-file").addEventListener("change", (e) => {
    readSnapshotFile(e.target.files?.[0], (parsed) => {
      state.diffBaseline = parsed;
      speaker.confirm();
      renderDiffTab();
    });
  });

  document.getElementById("diff-after-file").addEventListener("change", (e) => {
    readSnapshotFile(e.target.files?.[0], (parsed) => {
      state.diffTarget = parsed;
      speaker.confirm();
      renderDiffTab();
    });
  });

  document.getElementById("diff-sample-btn").addEventListener("click", () => {
    state.diffBaseline = buildSampleOldBaseline();
    state.diffTarget = null;
    speaker.confirm();
    renderDiffTab();
  });

  document.getElementById("diff-export-btn").addEventListener("click", exportSnapshotJson);

  const clearBtn = document.getElementById("diff-clear-btn");
  if (clearBtn) {
    clearBtn.addEventListener("click", () => {
      state.diffBaseline = null;
      state.diffTarget = null;
      renderDiffTab();
    });
  }

  updateHelpPanel({
    helpTitle: "BIOS Snapshot Diff",
    help: "Export a snapshot before updating your motherboard BIOS, then load it here after updating to verify exactly what changed across firmware version, RAM speed, Secure Boot, TPM, and SMBIOS tables."
  });
}

function readSnapshotFile(file, onParsed) {
  if (!file) return;
  const reader = new FileReader();
  reader.onload = () => {
    try {
      const parsed = JSON.parse(String(reader.result));
      onParsed(parsed);
    } catch {
      openInfoModal("Invalid Snapshot JSON", "The selected file could not be parsed as a valid BIOScope JSON snapshot.");
    }
  };
  reader.readAsText(file);
}

// ==========================================================================
// Native Modals (Option Picker, Help, Defaults, Save & Exit, Reboot UEFI)
// ==========================================================================
function openInfoModal(title, message) {
  modalTitle.textContent = title;
  modalBody.innerHTML = `<p>${escapeHtml(message)}</p>`;
  modalActions.innerHTML = `<button type="submit" value="ok" class="modal-btn primary" autofocus>OK</button>`;
  biosModal.showModal();
}

function openSettingPicker(key) {
  const def = SETTING_DEFS[key];
  if (!def) return;

  modalTitle.textContent = def.label;
  modalBody.innerHTML = `
    <p style="margin-top:0;color:var(--text-muted);">${escapeHtml(def.help)}</p>
    <div class="modal-option-list">
      ${def.options
        .map((opt, idx) => {
          const active = state.settings[key] === opt;
          return `<button type="button" class="modal-option-btn ${active ? "active" : ""}" data-opt-idx="${idx}">
            ${active ? "▶ " : ""}${escapeHtml(formatSettingValue(opt))}
          </button>`;
        })
        .join("")}
    </div>
  `;
  modalActions.innerHTML = `<button type="submit" value="cancel" class="modal-btn">Cancel (Esc)</button>`;

  modalBody.querySelectorAll(".modal-option-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.settings[key] = def.options[Number(btn.dataset.optIdx)];
      if (key === "fan_profile" && FAN_PRESETS[state.settings[key]]) {
        state.fanCurve = structuredClone(FAN_PRESETS[state.settings[key]]);
      }
      speaker.confirm();
      updateChangesCounter();
      renderCurrentTab();
      biosModal.close("selected");
    });
  });

  biosModal.showModal();
  const activeBtn = modalBody.querySelector(".modal-option-btn.active") || modalBody.querySelector(".modal-option-btn");
  activeBtn?.focus();
}

function openHelpModal() {
  modalTitle.textContent = "BIOScope General Help & Shortcuts";
  modalBody.innerHTML = `
    <p><strong>BIOScope</strong> scans your real Windows/Linux SMBIOS tables, UEFI boot entries, hardware topology, and live sensors inside an interactive BIOS/UEFI interface.</p>
    <table class="bios-table">
      <tbody>
        <tr><td><strong>← / →</strong></td><td>Switch between BIOS tabs</td></tr>
        <tr><td><strong>↑ / ↓</strong></td><td>Select item in current tab</td></tr>
        <tr><td><strong>Enter</strong></td><td>Open setting options or execute action</td></tr>
        <tr><td><strong>+ / -</strong></td><td>Cycle setting value or reorder UEFI boot priority</td></tr>
        <tr><td><strong>F1</strong></td><td>Show this Help dialog</td></tr>
        <tr><td><strong>F6</strong></td><td>Toggle PC Speaker POST/Menu audio</td></tr>
        <tr><td><strong>F7</strong></td><td>Cycle 5 OEM Skins (Classic, UEFI, ROG, MSI, ThinkPad)</td></tr>
        <tr><td><strong>F8</strong></td><td>Toggle Retro CRT Scanlines</td></tr>
        <tr><td><strong>F9</strong></td><td>Load Optimized Defaults (Sandbox)</td></tr>
        <tr><td><strong>F10</strong></td><td>Save Changes &amp; Simulate Reboot</td></tr>
        <tr><td><strong>Esc</strong></td><td>Close active dialog</td></tr>
      </tbody>
    </table>
    <p style="margin-bottom:0;color:var(--text-muted);font-size:12px;">
      Safety Note: Modifying settings in BIOScope runs in <strong>Sandbox Mode</strong> and never writes directly to physical motherboard NVRAM.
    </p>
  `;
  modalActions.innerHTML = `<button type="submit" value="close" class="modal-btn primary" autofocus>OK</button>`;
  biosModal.showModal();
}

function openDefaultsModal() {
  modalTitle.textContent = "Load Optimized Defaults";
  modalBody.innerHTML = `<p>Reset all Sandbox BIOS settings and Q-Fan curve to factory defaults?</p>`;
  modalActions.innerHTML = `
    <button type="submit" value="cancel" class="modal-btn" autofocus>Cancel</button>
    <button type="button" id="confirm-defaults-btn" class="modal-btn primary">Load Defaults</button>
  `;
  document.getElementById("confirm-defaults-btn").addEventListener("click", () => {
    state.settings = {
      xmp_profile: "Auto",
      virtualization_enabled: true,
      secure_boot_enabled: true,
      fast_boot: true,
      tpm_enabled: true,
      above_4g_decoding: true,
      resizable_bar: true,
      fan_profile: "Standard",
      sata_mode: "AHCI",
      wake_on_lan: false,
      power_on_ac_loss: "Power Off",
      boot_logo_display: "Auto",
      numlock_state: "On"
    };
    state.fanCurve = structuredClone(FAN_PRESETS.Standard);
    speaker.confirm();
    updateChangesCounter();
    renderCurrentTab();
    biosModal.close("defaults");
  });
  biosModal.showModal();
}

function openSaveModal() {
  const diffs = getModifiedSettings();
  modalTitle.textContent = "Save Configuration & Simulate Reset";
  modalBody.innerHTML =
    diffs.length === 0
      ? `<p>You have not made any changes to the BIOS settings. Replay simulated POST boot sequence?</p>`
      : `<p>The following <strong>${diffs.length}</strong> Sandbox setting(s) will be applied to this session:</p>
         <table class="bios-table">
           <thead><tr><th>Setting</th><th>New Value</th></tr></thead>
           <tbody>
             ${diffs.map((diff) => `<tr><td>${escapeHtml(diff.label)}</td><td><strong>${escapeHtml(diff.to)}</strong></td></tr>`).join("")}
           </tbody>
         </table>`;

  modalActions.innerHTML = `
    <button type="submit" value="cancel" class="modal-btn" autofocus>No</button>
    <button type="button" id="confirm-save-btn" class="modal-btn primary">Yes (Save &amp; Reboot)</button>
  `;

  document.getElementById("confirm-save-btn").addEventListener("click", () => {
    state.originalSettings = structuredClone(state.settings);
    speaker.confirm();
    updateChangesCounter();
    biosModal.close("save");
    runPostSequence();
  });

  biosModal.showModal();
}

function openRebootUefiModal() {
  modalTitle.textContent = "Restart to Real Windows UEFI Firmware";
  modalBody.innerHTML = `
    <p><strong>Warning:</strong> On a live Windows host running with Administrator privileges, this will schedule a real system restart straight into your motherboard's physical UEFI Setup in <strong>5 seconds</strong> (<code>shutdown /r /fw /t 5</code>).</p>
    <p style="color:var(--text-muted);font-size:12px;">In Demo Mode or non-Windows hosts, no reboot will be executed.</p>
  `;
  modalActions.innerHTML = `
    <button type="submit" value="cancel" class="modal-btn" autofocus>Cancel</button>
    <button type="button" id="confirm-uefi-reboot-btn" class="modal-btn danger">Confirm Restart to UEFI</button>
  `;

  document.getElementById("confirm-uefi-reboot-btn").addEventListener("click", async () => {
    biosModal.close("reboot");
    try {
      const res = await fetch("/api/reboot-uefi", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ confirm: true })
      });
      const data = await res.json();
      openInfoModal(data.ok ? "UEFI Restart Scheduled" : "UEFI Restart Notice", data.message || "Done.");
    } catch {
      openInfoModal(
        "Standalone Demo Mode",
        "No local Rust BIOScope agent detected. Run bioscope.exe locally on Windows as Administrator to reboot directly into physical UEFI firmware."
      );
    }
  });

  biosModal.showModal();
}

function exportSnapshotJson() {
  const payload = {
    exported_at: new Date().toISOString(),
    snapshot: state.snapshot,
    sandbox_settings: state.settings,
    sandbox_boot_order: state.bootOrder,
    fan_curve: state.fanCurve,
    modified_diff: getModifiedSettings()
  };
  const blob = new Blob([JSON.stringify(payload, null, 2)], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `bioscope-snapshot-${(state.snapshot?.hostname || "host").toLowerCase()}.json`;
  a.click();
  URL.revokeObjectURL(url);
  speaker.confirm();
}

// ==========================================================================
// POST Splash Animation + Authentic POST Beep
// ==========================================================================
function runPostSequence() {
  state.postDismissed = false;
  biosShell.classList.add("hidden");
  postScreen.classList.remove("hidden");
  postLog.innerHTML = "";

  const snap = state.snapshot || DEMO_SNAPSHOT;
  const lines = [
    `Firmware Vendor : ${snap.bios.vendor}`,
    `BIOS Revision   : ${snap.bios.version} (${snap.bios.firmware_type})`,
    `Mainboard       : ${snap.baseboard.manufacturer} ${snap.baseboard.product}`,
    `Processor       : ${snap.cpu.brand}`,
    `Memory Test     : ${snap.memory.total_mb} MB OK`,
    `Hardware Scan   : ${snap.hardware_devices?.length ?? 0} devices + ${snap.smbios_tables.length} SMBIOS structures (${snap.scan_duration_ms ?? 1} ms) [OK]`,
    `Firmware Audit  : Grade ${snap.audit?.grade ?? "A"} (${snap.audit?.score ?? 100}/100) [OK]`,
    `Entering BIOScope Setup Utility...`
  ];

  let i = 0;
  const timer = setInterval(() => {
    if (state.postDismissed) {
      clearInterval(timer);
      return;
    }
    if (i < lines.length) {
      const div = document.createElement("div");
      if (lines[i].includes("OK")) div.className = "post-line-ok";
      div.textContent = lines[i];
      postLog.appendChild(div);
      if (i === 4) speaker.postBeep();
      i += 1;
    } else {
      clearInterval(timer);
      setTimeout(dismissPost, 340);
    }
  }, 175);
}

function dismissPost() {
  if (state.postDismissed) return;
  state.postDismissed = true;
  speaker.postBeep();
  postScreen.classList.add("hidden");
  biosShell.classList.remove("hidden");
  renderCurrentTab();
}

// ==========================================================================
// Keyboard & Global Events
// ==========================================================================
document.addEventListener("keydown", (e) => {
  if (!state.postDismissed) {
    if (["Delete", "F2", "Enter", "Escape", " "].includes(e.key)) {
      e.preventDefault();
      dismissPost();
    }
    return;
  }

  if (biosModal.open) return;
  if (document.activeElement?.tagName === "INPUT") return;

  if (e.key === "F1") {
    e.preventDefault();
    openHelpModal();
    return;
  }
  if (e.key === "F6") {
    e.preventDefault();
    speaker.toggle();
    updateAudioButton();
    return;
  }
  if (e.key === "F7") {
    e.preventDefault();
    cycleTheme();
    return;
  }
  if (e.key === "F8") {
    e.preventDefault();
    toggleCrt();
    return;
  }
  if (e.key === "F9") {
    e.preventDefault();
    openDefaultsModal();
    return;
  }
  if (e.key === "F10") {
    e.preventDefault();
    openSaveModal();
    return;
  }

  if (e.key === "ArrowRight") {
    e.preventDefault();
    const next = (TABS.indexOf(state.activeTab) + 1) % TABS.length;
    state.activeTab = TABS[next];
    state.selectedIndex = 0;
    speaker.tick();
    renderCurrentTab();
    return;
  }

  if (e.key === "ArrowLeft") {
    e.preventDefault();
    const prev = (TABS.indexOf(state.activeTab) - 1 + TABS.length) % TABS.length;
    state.activeTab = TABS[prev];
    state.selectedIndex = 0;
    speaker.tick();
    renderCurrentTab();
    return;
  }

  const selectable = getTabItems(state.activeTab).filter((it) => !it.section);
  if (selectable.length === 0) return;

  if (e.key === "ArrowDown") {
    e.preventDefault();
    state.selectedIndex = (state.selectedIndex + 1) % selectable.length;
    speaker.tick();
    renderCurrentTab();
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    state.selectedIndex = (state.selectedIndex - 1 + selectable.length) % selectable.length;
    speaker.tick();
    renderCurrentTab();
  } else if (e.key === "Enter") {
    e.preventDefault();
    activateItem(selectable[state.selectedIndex]);
  } else if (e.key === "+" || e.key === "=") {
    e.preventDefault();
    const item = selectable[state.selectedIndex];
    if (item?.settingKey) cycleSetting(item.settingKey, 1);
    else if (typeof item?.bootIndex === "number") moveBootEntry(item.bootIndex, -1);
  } else if (e.key === "-") {
    e.preventDefault();
    const item = selectable[state.selectedIndex];
    if (item?.settingKey) cycleSetting(item.settingKey, -1);
    else if (typeof item?.bootIndex === "number") moveBootEntry(item.bootIndex, 1);
  }
});

// Wire buttons & tabs
postScreen.addEventListener("click", dismissPost);
document.getElementById("audio-toggle-btn").addEventListener("click", () => {
  speaker.toggle();
  updateAudioButton();
});
document.getElementById("crt-toggle-btn").addEventListener("click", toggleCrt);
document.getElementById("theme-toggle-btn").addEventListener("click", cycleTheme);
document.getElementById("btn-help").addEventListener("click", openHelpModal);
document.getElementById("btn-audio").addEventListener("click", () => {
  speaker.toggle();
  updateAudioButton();
});
document.getElementById("btn-theme").addEventListener("click", cycleTheme);
document.getElementById("btn-crt").addEventListener("click", toggleCrt);
document.getElementById("btn-defaults").addEventListener("click", openDefaultsModal);
document.getElementById("btn-save").addEventListener("click", openSaveModal);
document.getElementById("btn-refresh").addEventListener("click", () => {
  speaker.confirm();
  fetchSystemSnapshot(true);
});

document.querySelectorAll(".bios-tab").forEach((btn) => {
  btn.addEventListener("click", () => {
    state.activeTab = btn.dataset.tab;
    state.selectedIndex = 0;
    speaker.tick();
    renderCurrentTab();
  });
});

function escapeHtml(str) {
  return String(str)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

// Boot!
applyTheme(state.theme);
applyCrt(state.crt);
updateAudioButton();
fetchSystemSnapshot(false).finally(() => {
  runPostSequence();
});
