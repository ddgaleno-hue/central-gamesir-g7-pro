import { getCurrentWindow } from "@tauri-apps/api/window";
import { EyeOff, Gamepad2, Minus, RefreshCw, Square, X } from "lucide-react";
import { UsbCandidate } from "../lib/api";

export function TitleBar({
  devices,
  gamepadActive,
  activeGame,
  minimizeToTray,
  onHideToTray,
  onRefresh,
}: {
  devices: UsbCandidate[];
  gamepadActive: boolean;
  activeGame?: string | null;
  minimizeToTray?: boolean;
  onHideToTray: () => void;
  onRefresh: () => void;
}) {
  const win = getCurrentWindow();

  const usbLabel =
    devices.length === 0
      ? "USB: Nenhum G7 Pro"
      : devices.length === 1
        ? `USB: ${devices[0].editionKeyHint ?? "G7 Pro"} · PID ${devices[0].pid}${
            devices[0].firmwareVersion ? ` · v${devices[0].firmwareVersion}` : ""
          }`
        : `⚠ ${devices.length} USBs Simultâneos`;

  const usbOk = devices.length === 1 && devices[0].canFlashGip;

  return (
    <div
      data-tauri-drag-region
      className="relative z-50 flex h-8 shrink-0 select-none items-center justify-end border-b border-white/5 bg-black/25 px-3 backdrop-blur-2xl"
    >
      <span
        data-tauri-drag-region
        className="mr-auto flex items-center gap-2 text-[10px] font-semibold tracking-widest text-white/55"
      >
        <span className="status-dot" />
        CENTRAL GAMESIR G7 PRO · SUITE V7.0
      </span>

      <div className="mr-3 flex items-center gap-2">
        {activeGame && (
          <span className="titlebar-pill live" title="Perfil automático aplicado pelo Game Watcher">
            Jogo Ativo: {activeGame}
          </span>
        )}
        <span className={`titlebar-pill ${usbOk ? "live" : ""}`} title={devices[0]?.detectedEdition}>
          {usbLabel}
        </span>
        <span
          className={`titlebar-pill ${gamepadActive ? "live" : ""}`}
          title="Com o Modo Controle ativo, use LB / RB para alternar entre as abas!"
        >
          <Gamepad2 size={10} style={{ display: "inline", marginRight: 4 }} />
          {gamepadActive ? "XInput 60Hz (LB/RB)" : "XInput: Aguardando"}
        </span>
      </div>

      <div className="flex items-center gap-0.5">
        <WinButton onClick={onRefresh} label="Atualizar estado USB">
          <RefreshCw size={12} />
        </WinButton>
        <WinButton onClick={onHideToTray} label="Ocultar para a Bandeja do Sistema (System Tray)">
          <EyeOff size={12} />
        </WinButton>
        <WinButton onClick={() => win.minimize()} label="Minimizar">
          <Minus size={14} />
        </WinButton>
        <WinButton onClick={() => win.toggleMaximize()} label="Maximizar">
          <Square size={11} />
        </WinButton>
        <WinButton
          onClick={() => {
            if (minimizeToTray) onHideToTray();
            else void win.close();
          }}
          label={minimizeToTray ? "Ocultar na Bandeja (clique direito no ícone p/ sair)" : "Fechar"}
          danger={!minimizeToTray}
        >
          <X size={14} />
        </WinButton>
      </div>
    </div>
  );
}

function WinButton({
  children,
  onClick,
  label,
  danger,
}: {
  children: React.ReactNode;
  onClick: () => void;
  label: string;
  danger?: boolean;
}) {
  return (
    <button
      aria-label={label}
      title={label}
      onClick={onClick}
      className={`grid h-7 w-9 place-items-center rounded-sm text-white/45 transition-colors duration-150 hover:text-white ${
        danger ? "hover:bg-red-600/90" : "hover:bg-white/10"
      }`}
    >
      {children}
    </button>
  );
}
