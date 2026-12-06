import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type EditionKey = "Wuchang" | "ZZZ" | "Stock" | "G7Pro8K";

export interface DockBatteryStages {
  s1Low: string;
  s2Mid: string;
  s3High: string;
  s4Full: string;
}

export interface GameAutoRule {
  exeName: string;
  label: string;
  profileSlot: string;
  dockStages: DockBatteryStages;
}

export interface BackupEntry {
  id: string;
  createdUnix: number;
  label: string;
  detectedEdition: string;
  detectedPid: string;
  sourceUfwName: string | null;
  savedUfwPath: string | null;
  dockStages: DockBatteryStages;
}

export interface PollingBenchmarkResult {
  samples: number;
  durationMs: number;
  avgHz: number;
  avgIntervalMs: number;
  minIntervalMs: number;
  maxIntervalMs: number;
  jitterUs: number;
  ratingTier: string;
}

export interface AppConfig {
  firmwareDir: string;
  jlDllPath: string | null;
  g7pairDir: string | null;
  nexusAppDir: string | null;
  selectedEdition: string;
  selectedTheme: string;
  dockRgb: string;
  dockStages: DockBatteryStages;
  minimizeToTray: boolean;
  gamepadNavEnabled: boolean;
  gameWatcherEnabled: boolean;
  gameRules: GameAutoRule[];
}

export interface SmartAppControl {
  code: number;
  blocking: boolean;
  label: string;
}

export interface G7PairStatus {
  status: string;
  version: string | null;
  directory: string | null;
}

export interface UnlockedNexusStatus {
  present: boolean;
  directory: string | null;
  identityName: string | null;
  version: string | null;
  unlockedReady: boolean;
}

export interface UfwImageInfo {
  fileName: string;
  fullPath: string;
  sizeBytes: number;
  role: "Receiver" | "Controller" | string;
  editionHint: EditionKey | string;
  versionHint: string | null;
  validJlufw: boolean;
  vid: string | null;
  pid: string | null;
  crc: string | null;
}

export interface NativeEngineStatus {
  jlDllPresent: boolean;
  jlDllPath: string | null;
  ufwCount: number;
  ufwCatalog: UfwImageInfo[];
}

export interface FlashProgressEvent {
  stage: string;
  percent: number;
  message: string;
  done: boolean;
  error: string | null;
}

export interface DownloadProgressEvent {
  edition: string;
  percent: number;
  message: string;
  done: boolean;
  error: string | null;
}

export interface GameWatcherEvent {
  gameLabel: string;
  profileSlot: string;
  dockStages: DockBatteryStages;
}

export interface UsbCandidate {
  instanceId: string;
  vid: string;
  pid: string;
  serial: string;
  service: string;
  category: string;
  canFlashGip: boolean;
  roleHint: string;
  detectedEdition: string;
  editionKeyHint: EditionKey | string | null;
  firmwareVersion: string | null;
}

export interface EditionInventory {
  model: string;
  receiverReady: boolean;
  receiverPath: string | null;
  controllerReady: boolean;
  controllerPath: string | null;
  archivePresent: boolean;
}

export interface EditionProfile {
  key: EditionKey;
  name: string;
  shortTag: string;
  versionBadge: string;
  updater: string;
  updaterUrl: string;
  manualUrl: string;
  packageLabel: string;
  packageUrl: string;
  packageFile: string;
  packageNote: string;
  crossFlashInfo: string;
  receiverVersion: string | null;
  controllerVersion: string | null;
  pidProtected: boolean;
}

export interface AppView {
  appVersion: string;
  config: AppConfig;
  developerMode: boolean;
  smartAppControl: SmartAppControl;
  profilerVars: string[];
  usbipdInstalled: boolean;
  g7pair: G7PairStatus;
  unlockedNexus: UnlockedNexusStatus;
  nativeEngine: NativeEngineStatus;
  devices: UsbCandidate[];
  conflicts: string[];
  inventory: EditionInventory[];
  profiles: EditionProfile[];
  backups: BackupEntry[];
  activeGame: string | null;
  recoilActive: boolean;
}

export interface GamepadSnapshot {
  connected: boolean;
  slot: number;
  packet: number;
  buttonsMask: number;
  pressedButtons: string[];
  leftTrigger: number;
  rightTrigger: number;
  thumbLx: number;
  thumbLy: number;
  thumbRx: number;
  thumbRy: number;
}

export interface MsixExtractResult {
  totalUfw: number;
  g7DongleVersions: string[];
  g7ControllerVersions: string[];
  outputDir: string | null;
}

export const COLOR_THEMES: { label: string; value: string }[] = [
  { label: "Padrão da Edição (Branco / Original)", value: "standard" },
  { label: "Branco (White)", value: "white" },
  { label: "Preto Degradê (Black)", value: "black" },
  { label: "Dragon's Dogma", value: "dragons-dogma" },
  { label: "Amazon Gold", value: "amazon" },
  { label: "Prata Degradê (Gradient Silver)", value: "gradient-silver" },
  { label: "Rosa Degradê (Gradient Pink)", value: "gradient-pink" },
  { label: "Prata (Silver)", value: "silver" },
  { label: "Roxo (Purple)", value: "purple" },
  { label: "Laranja (Orange)", value: "orange" },
  { label: "Cinza Degradê (Gradient Gray)", value: "gradient-gray" },
  { label: "Aimlabs Cyan", value: "aimlabs" },
  { label: "Azul (Blue)", value: "blue" },
  { label: "GTA Sunset Boulevard", value: "sunset-boulevard" },
  { label: "GTA Ocean Breeze", value: "ocean-breeze" },
  { label: "Preto & Rosa (Black Pink)", value: "black-pink" },
  { label: "Preto & Vermelho (Black Red)", value: "black-red" },
  { label: "Mecha BREAK", value: "mecha-break" },
  { label: "RuLong (Dragão)", value: "rulong" },
];

/** ETAPA 1 (v6.3): Paletas automáticas da Doca sincronizadas com cada uma das 18 faceplates reais */
export const THEME_AUTO_PALETTES: Record<string, DockBatteryStages> = {
  standard: { s1Low: "#FF3B30", s2Mid: "#00D4FF", s3High: "#FFB347", s4Full: "#4ADE80" },
  white: { s1Low: "#FF453A", s2Mid: "#00E5FF", s3High: "#E2E8F0", s4Full: "#FFFFFF" },
  black: { s1Low: "#FF2D55", s2Mid: "#0088FF", s3High: "#DC2626", s4Full: "#EF4444" },
  "dragons-dogma": { s1Low: "#FF3B00", s2Mid: "#00A86B", s3High: "#F97316", s4Full: "#FBBF24" },
  amazon: { s1Low: "#FF453A", s2Mid: "#00C896", s3High: "#D97706", s4Full: "#FCD34D" },
  "gradient-silver": { s1Low: "#FF3B30", s2Mid: "#00C8FF", s3High: "#CBD5E1", s4Full: "#F8FAFC" },
  "gradient-pink": { s1Low: "#FF2D55", s2Mid: "#00D4FF", s3High: "#F472B6", s4Full: "#FBCFE8" },
  silver: { s1Low: "#FF3B30", s2Mid: "#00B4D8", s3High: "#94A3B8", s4Full: "#E2E8F0" },
  purple: { s1Low: "#FF2D55", s2Mid: "#0096FF", s3High: "#A855F7", s4Full: "#D946EF" },
  orange: { s1Low: "#FF2E00", s2Mid: "#00E5A3", s3High: "#EA580C", s4Full: "#FB923C" },
  "gradient-gray": { s1Low: "#FF3B30", s2Mid: "#00B4D8", s3High: "#64748B", s4Full: "#CBD5E1" },
  aimlabs: { s1Low: "#FF3B30", s2Mid: "#00F5D4", s3High: "#06B6D4", s4Full: "#22D3EE" },
  blue: { s1Low: "#FF3B30", s2Mid: "#0077FF", s3High: "#3B82F6", s4Full: "#60A5FA" },
  "sunset-boulevard": { s1Low: "#FF2A6D", s2Mid: "#00D9E8", s3High: "#FF7A5C", s4Full: "#FFB347" },
  "ocean-breeze": { s1Low: "#FF4D8D", s2Mid: "#00E5D4", s3High: "#F472B6", s4Full: "#5EEAD4" },
  "black-pink": { s1Low: "#FF1744", s2Mid: "#00B8D4", s3High: "#EC4899", s4Full: "#F43F5E" },
  "black-red": { s1Low: "#FF1744", s2Mid: "#0091EA", s3High: "#B91C1C", s4Full: "#EF4444" },
  "mecha-break": { s1Low: "#FF3B30", s2Mid: "#00B4FF", s3High: "#3B82F6", s4Full: "#F8FAFC" },
  rulong: { s1Low: "#DC2626", s2Mid: "#00C896", s3High: "#991B1B", s4Full: "#F87171" },
};

export const DOCK_STAGE_PRESETS: {
  name: string;
  stages: DockBatteryStages;
}[] = [
  {
    name: "Semáforo Inteligente",
    stages: {
      s1Low: "#FF3B30",
      s2Mid: "#00D4FF",
      s3High: "#FFB347",
      s4Full: "#4ADE80",
    },
  },
  {
    name: "Wuchang Jade & Ouro",
    stages: {
      s1Low: "#FF5E3A",
      s2Mid: "#00C8A0",
      s3High: "#EBB858",
      s4Full: "#F5D07D",
    },
  },
  {
    name: "ZZZ Cyber Neon",
    stages: {
      s1Low: "#FF2E54",
      s2Mid: "#00F5D4",
      s3High: "#FF7A18",
      s4Full: "#CCFF00",
    },
  },
  {
    name: "Gelo Ciano Unificado",
    stages: {
      s1Low: "#00E5FF",
      s2Mid: "#00E5FF",
      s3High: "#00E5FF",
      s4Full: "#00E5FF",
    },
  },
  {
    name: "Padrão de Fábrica",
    stages: {
      s1Low: "ORIGINAL",
      s2Mid: "ORIGINAL",
      s3High: "ORIGINAL",
      s4Full: "ORIGINAL",
    },
  },
];

export function clampStage2GreenBlue(hex: string): string {
  const clean = hex.trim().toUpperCase().replace(/^#/, "");
  if (clean.length === 6 && /^[0-9A-F]{6}$/.test(clean)) {
    return `#00${clean.slice(2, 6)}`;
  }
  return "#00D4FF";
}

/** Codifica perfil compartilhável da comunidade: G7DOCK:S1-S2-S3-S4:theme */
export function encodeCommunityShareCode(stages: DockBatteryStages, theme = "standard"): string {
  const norm = (v: string) => (v === "ORIGINAL" ? "ORIG" : v.replace(/^#/, "").toUpperCase());
  return `G7DOCK:${norm(stages.s1Low)}-${norm(stages.s2Mid)}-${norm(stages.s3High)}-${norm(stages.s4Full)}:${theme}`;
}

/** Decodifica código G7DOCK:... compartilhado pela comunidade */
export function decodeCommunityShareCode(
  code: string,
): { stages: DockBatteryStages; theme?: string } | null {
  const trimmed = code.trim();
  const m = /^G7DOCK:([0-9A-Fa-f]{6}|ORIG)-([0-9A-Fa-f]{6}|ORIG)-([0-9A-Fa-f]{6}|ORIG)-([0-9A-Fa-f]{6}|ORIG)(?::([a-z0-9-]+))?$/i.exec(
    trimmed,
  );
  if (!m) return null;
  const parsePart = (p: string, lockRed = false) => {
    if (p.toUpperCase() === "ORIG") return "ORIGINAL";
    return lockRed ? clampStage2GreenBlue(p) : `#${p.toUpperCase()}`;
  };
  return {
    stages: {
      s1Low: parsePart(m[1]),
      s2Mid: parsePart(m[2], true),
      s3High: parsePart(m[3]),
      s4Full: parsePart(m[4]),
    },
    theme: m[5]?.toLowerCase(),
  };
}

export const onFlashProgress = (cb: (ev: FlashProgressEvent) => void) =>
  listen<FlashProgressEvent>("flash-progress", (e) => cb(e.payload));

export const onDownloadProgress = (cb: (ev: DownloadProgressEvent) => void) =>
  listen<DownloadProgressEvent>("download-progress", (e) => cb(e.payload));

export const onGameProfileActivated = (cb: (ev: GameWatcherEvent) => void) =>
  listen<GameWatcherEvent>("game-profile-activated", (e) => cb(e.payload));

export const api = {
  getState: () => invoke<AppView>("get_state"),
  pollGamepad: () => invoke<[GamepadSnapshot, boolean]>("poll_gamepad"),
  benchmarkPollingRate: (durationMs = 1800) =>
    invoke<PollingBenchmarkResult>("benchmark_polling_rate", { durationMs }),
  toggleRecoilTest: () => invoke<boolean>("toggle_recoil_test"),
  closeConflictsSafe: () => invoke<[AppView, string]>("close_conflicts_safe"),
  createManualBackup: (label: string) =>
    invoke<[AppView, string]>("create_manual_backup", { label }),
  restoreBackupSnapshot: (backupId: string) =>
    invoke<[AppView, string]>("restore_backup_snapshot", { backupId }),
  saveAutomationPrefs: (
    minimizeToTray: boolean,
    gamepadNavEnabled: boolean,
    gameWatcherEnabled: boolean,
  ) =>
    invoke<AppView>("save_automation_prefs", {
      minimizeToTray,
      gamepadNavEnabled,
      gameWatcherEnabled,
    }),
  addGameRule: (exeName: string, label: string, profileSlot: string) =>
    invoke<[AppView, string]>("add_game_rule", { exeName, label, profileSlot }),
  removeGameRule: (exeName: string) => invoke<AppView>("remove_game_rule", { exeName }),
  hideToTray: () => invoke<void>("hide_to_tray"),
  savePrefs: (selectedEdition: string, selectedTheme: string, dockRgb: string) =>
    invoke<AppView>("save_prefs", { selectedEdition, selectedTheme, dockRgb }),
  saveDockStages: (stages: DockBatteryStages) =>
    invoke<[AppView, string]>("save_dock_stages", { stages }),
  applyDockLiveGip: (stages: DockBatteryStages) =>
    invoke<[AppView, string]>("apply_dock_live_gip", { stages }),
  patchUfwDockColors: (ufwPath: string, stages: DockBatteryStages) =>
    invoke<[AppView, string, string]>("patch_ufw_dock_colors", { ufwPath, stages }),
  downloadOfficialPackage: (edition: EditionKey) =>
    invoke<string>("download_official_package", { edition }),
  prepareDongleNative: () => invoke<string>("prepare_dongle_native"),
  setFirmwareDir: (path: string) => invoke<AppView>("set_firmware_dir", { path }),
  setJlDllPath: (path: string) => invoke<AppView>("set_jl_dll_path", { path }),
  setG7pairDir: (path: string) => invoke<AppView>("set_g7pair_dir", { path }),
  setNexusAppDir: (path: string) =>
    invoke<[AppView, string]>("set_nexus_app_dir", { path }),
  launchUnlockedNexus: () => invoke<string>("launch_unlocked_nexus"),
  extractUfwsFromSource: (sourcePath: string) =>
    invoke<[AppView, string]>("extract_ufws_from_source", { sourcePath }),
  startNativeUfwFlash: (ufwPath: string) =>
    invoke<string>("start_native_ufw_flash", { ufwPath }),
  extract8kZip: () => invoke<string>("extract_8k_zip"),
  launchLocalFlasher: (model: EditionKey, target: "Receiver" | "Controller") =>
    invoke<string>("launch_local_flasher", { model, target }),
  launchG7Pair: () => invoke<string>("launch_g7pair"),
  usbipdUnbind: () => invoke<string>("usbipd_unbind"),
  installUsbipd: () => invoke<string>("install_usbipd"),
  verifyFileHash: (path: string, expected: string) =>
    invoke<[string, string]>("verify_file_hash", { path, expected }),
  inspectOrExtractMsix: (msixPath: string, extract: boolean) =>
    invoke<MsixExtractResult>("inspect_or_extract_msix", { msixPath, extract }),
  openFolder: (which: "firmware" | "g7pair" | "nexus" | "backups" | "appdata") =>
    invoke<void>("open_folder", { which }),
  openSystemLink: (target: string) => invoke<void>("open_system_link", { target }),
  exportReport: (destDir: string) => invoke<string>("export_report", { destDir }),
};
