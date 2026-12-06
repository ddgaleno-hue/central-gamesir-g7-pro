import { open } from "@tauri-apps/plugin-dialog";
import {
  ArrowRight,
  BatteryCharging,
  Cable,
  CheckCircle2,
  Cpu,
  ExternalLink,
  FolderSearch,
  Radio,
  RefreshCw,
  ShieldAlert,
  Sparkles,
  Unlock,
  Unplug,
  Usb,
  Zap,
} from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import { useEffect, useMemo, useState } from "react";
import {
  AppView,
  EditionKey,
  FlashProgressEvent,
  GamepadSnapshot,
  onFlashProgress,
} from "../lib/api";
import { getControllerArt, getDongleArt, usbcCableImg } from "../lib/controllerArt";
import { Dialog } from "./Dialog";

export type WizardChannel = "native" | "nexusmod" | "local" | "store";

export function WizardModal({
  view,
  edition,
  initialChannel,
  gamepad,
  onClose,
  onRefresh,
  onCloseConflicts,
  onStartNativeUfw,
  onPatchUfwInPlace,
  onLaunchNexusMod,
  onLaunchLocal,
  onOpenStore,
  onGoTester,
  onGoDockStudio,
}: {
  view: AppView;
  edition: EditionKey;
  initialChannel: WizardChannel;
  gamepad: GamepadSnapshot;
  onClose: () => void;
  onRefresh: () => void;
  onCloseConflicts: () => void;
  onStartNativeUfw: (ufwPath: string) => void;
  onPatchUfwInPlace: (ufwPath: string) => Promise<string | null>;
  onLaunchNexusMod: () => void;
  onLaunchLocal: (model: EditionKey, target: "Receiver" | "Controller") => void;
  onOpenStore: (url: string) => void;
  onGoTester: () => void;
  onGoDockStudio: () => void;
}) {
  const profile = view.profiles.find((p) => p.key === edition) ?? view.profiles[0];
  const [step, setStep] = useState<1 | 2 | 3>(edition === "G7Pro8K" ? 2 : 1);
  const [channel, setChannel] = useState<WizardChannel>(
    edition === "G7Pro8K" && (initialChannel === "native" || initialChannel === "nexusmod")
      ? "local"
      : initialChannel,
  );
  const [selectedUfw, setSelectedUfw] = useState<string>("");
  const [flashProg, setFlashProg] = useState<FlashProgressEvent | null>(null);

  useEffect(() => {
    const unlisten = onFlashProgress((ev) => setFlashProg(ev));
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, []);

  const targetRole = step === 1 ? "Receiver" : "Controller";

  const matchingUfws = useMemo(() => {
    const all = view.nativeEngine.ufwCatalog;
    const byRole = all.filter((u) => u.role === targetRole);
    const exact = byRole.filter((u) => u.editionHint === edition);
    return exact.length > 0 ? exact : byRole.length > 0 ? byRole : all;
  }, [view.nativeEngine.ufwCatalog, targetRole, edition]);

  useEffect(() => {
    if (matchingUfws.length > 0 && !selectedUfw) {
      setSelectedUfw(matchingUfws[0].fullPath);
    }
  }, [matchingUfws, selectedUfw]);

  const dongleSrc = getDongleArt(edition);
  const controllerSrc = getControllerArt(edition, view.config.selectedTheme);

  const devs = view.devices;
  const usbIdeal = devs.length === 1 && devs[0].canFlashGip;
  const stg = view.config.dockStages;

  const usbGuardText =
    devs.length === 0
      ? "⚠ Nenhum dispositivo GameSir (VID_3537) detectado agora. Plugue apenas o componente desta etapa direto na placa-mãe."
      : devs.length > 1
        ? `🛑 BLOQUEIO DE SEGURANÇA: ${devs.length} dispositivos GameSir conectados ao mesmo tempo! Desconecte um deles antes de gravar.`
        : `✓ Conectado: ${devs[0].detectedEdition} (VID_${devs[0].vid}&PID_${devs[0].pid}${
            devs[0].firmwareVersion ? ` · FW v${devs[0].firmwareVersion}` : ""
          }) · Cofre Pré-Flash Ativo (${view.backups.length} backup(s))`;

  const instructions =
    step === 1
      ? channel === "native"
        ? "PASSO 1 (RECEPTOR 2.4G · MOTOR NATIVO .UFW): Desconecte qualquer cabo do controle, plugue APENAS o receptor 2.4G em uma porta USB 2.0 traseira e ligue o controle em 2.4G ao lado até ambas as luzes ficarem fixas. Escolha o arquivo .UFW do Receptor abaixo e inicie a gravação nativa."
        : channel === "nexusmod"
          ? "PASSO 1 (RECEPTOR 2.4G · NEXUS MODIFICADO): Plugue APENAS o receptor 2.4G no PC (controle acordado em 2.4G sem cabo). Clique abaixo para abrir o GameSir Nexus Modificado (Desbloqueado) e clique em Update apenas UMA vez!"
          : edition === "Stock"
            ? "RESTAURAÇÃO DIRETA P/ STOCK (Receptor v1.35 PID Enabled): Conecte APENAS o receptor 2.4G direto na placa-mãe (controle sem cabo) e execute o gravador local abaixo."
            : "PASSO 1 (RECEPTOR 2.4G · GRAVADOR LOCAL): Feche GameSir Nexus e Steam. Deixe APENAS o receptor 2.4G conectado e execute o gravador local verificado por SHA-256."
      : step === 2
        ? edition === "G7Pro8K"
          ? "CONTROLE G7 PRO 8K PC: Retire o receptor 8K do PC e conecte APENAS o G7 Pro 8K PC por cabo USB-C de dados em modo XInput. O gravador GS_G7_Pro_CE_DV_V508 aplicará a versão V5.08 de Torneios."
          : channel === "native"
            ? "PASSO 2 (CONTROLE USB-C · MOTOR NATIVO .UFW): RETIRE primeiro o receptor 2.4G do PC! Conecte APENAS o controle com cabo USB-C de dados (bateria >30%), gere ou escolha o .UFW com as cores da doca abaixo e inicie a gravação."
            : channel === "nexusmod"
              ? "PASSO 2 (CONTROLE USB-C · NEXUS MODIFICADO): RETIRE o receptor 2.4G do PC! Conecte APENAS o controle por cabo USB-C de dados, abra o GameSir Nexus Modificado abaixo para liberar o botão Update e aguarde chegar a 100%."
              : "PASSO 2 (CONTROLE USB-C · GRAVADOR LOCAL): RETIRE primeiro o receptor 2.4G do PC! Conecte APENAS o controle por cabo USB-C de dados (segure Xbox + Menu ao plugar se entrar em recuperação) e aguarde 100%."
        : `PASSO 3 (VERIFICAÇÃO SEM FIO 2.4 GHZ): Desconecte o cabo USB-C, reconecte o receptor 2.4G na base/placa-mãe, coloque a chave traseira em 2.4G e ligue o controle. ${
            gamepad.connected
              ? `✓ Controle XInput detectado no Slot #${gamepad.slot + 1} (${
                  gamepad.pressedButtons.length > 0
                    ? `Botões ativos: ${gamepad.pressedButtons.join(" + ")}`
                    : "Pronto — aperte A para testar!"
                })`
              : "Aguardando sincronização XInput sem fio..."
          }`;

  const handleBrowseCustomUfw = async () => {
    const f = await open({
      multiple: false,
      filters: [{ name: "Firmware JieLi UFW", extensions: ["ufw"] }],
      title: "Selecione o arquivo .UFW para gravar",
    });
    if (typeof f === "string") {
      setSelectedUfw(f);
    }
  };

  const triggerStepFlasher = () => {
    setFlashProg(null);
    if (channel === "native") {
      if (!selectedUfw) {
        void handleBrowseCustomUfw();
        return;
      }
      onStartNativeUfw(selectedUfw);
    } else if (channel === "nexusmod") {
      onLaunchNexusMod();
    } else if (channel === "local") {
      onLaunchLocal(edition, targetRole);
    } else {
      onOpenStore(profile.updaterUrl);
    }
  };

  return (
    <Dialog title={`Assistente Suite v7.0 · ${profile.name}`} onClose={onClose}>
      <div className="dialog-body" style={{ gap: 13 }}>
        {/* Pre-Flash Safe Conflict Guard Banner */}
        {view.conflicts.length > 0 && (
          <div className="inline-notice error" style={{ width: "100%", marginBottom: 0 }}>
            <span>
              ⚠ Conflitos abertos travando portas HID/GIP: <b>{view.conflicts.join(", ")}</b>
            </span>
            <button type="button" className="mini-btn primary" onClick={onCloseConflicts}>
              <ShieldAlert size={13} /> Fechar Conflitos (1 Clique)
            </button>
          </div>
        )}

        {/* Clickable Stepper */}
        <div className="wizard-steps">
          <button
            type="button"
            disabled={edition === "G7Pro8K"}
            onClick={() => {
              setSelectedUfw("");
              setStep(1);
            }}
            className={`wiz-step ${step === 1 ? "current" : step > 1 ? "done" : ""}`}
          >
            1. Receptor 2.4G
          </button>
          <button
            type="button"
            onClick={() => {
              setSelectedUfw("");
              setStep(2);
            }}
            className={`wiz-step ${step === 2 ? "current" : step > 2 ? "done" : ""}`}
          >
            2. Controle USB-C
          </button>
          <button
            type="button"
            onClick={() => setStep(3)}
            className={`wiz-step ${step === 3 ? "current" : ""}`}
          >
            3. Verificação 2.4G
          </button>
        </div>

        {/* 4-Channel Switcher */}
        <div className="segment-control" style={{ flexWrap: "wrap" }}>
          <button
            aria-pressed={channel === "native"}
            disabled={edition === "G7Pro8K"}
            onClick={() => setChannel("native")}
          >
            <Cpu size={13} /> Motor .UFW
          </button>
          <button
            aria-pressed={channel === "nexusmod"}
            disabled={edition === "G7Pro8K"}
            onClick={() => setChannel("nexusmod")}
          >
            <Unlock size={13} /> Nexus Modificado
          </button>
          <button aria-pressed={channel === "local"} onClick={() => setChannel("local")}>
            Gravador Local
          </button>
          <button aria-pressed={channel === "store"} onClick={() => setChannel("store")}>
            {profile.updater} Oficial
          </button>
        </div>

        {/* ILLUSTRATED HARDWARE STAGE */}
        <div className={`wizard-visual-stage theme-${edition}`}>
          <AnimatePresence mode="wait">
            {step === 1 && (
              <motion.div
                key="stage-step1"
                className="wiz-stage-inner"
                initial={{ opacity: 0, y: 8 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -8 }}
                transition={{ duration: 0.22 }}
              >
                <div className="wiz-hw-focus">
                  <div className="wiz-port-indicator">
                    <Usb size={15} />
                    <span>PORTA USB 2.0 TRASEIRA</span>
                  </div>
                  <img
                    src={dongleSrc}
                    alt={`Receptor 2.4G ${profile.shortTag}`}
                    className="wiz-dongle-hero"
                    draggable={false}
                  />
                </div>

                <div className="wiz-rf-bridge">
                  <Radio size={18} className="wiz-rf-pulse" />
                  <span>2.4G LIGADO</span>
                  <small>SEM CABO</small>
                </div>

                <div className="wiz-companion-ctrl">
                  <img
                    src={controllerSrc}
                    alt={profile.name}
                    className="wiz-ctrl-companion-img"
                    draggable={false}
                  />
                  <span className="wiz-sub-caption">Acordado ao lado</span>
                </div>

                <div className="wiz-stage-badges">
                  <span className="wiz-chip ok">
                    <Usb size={12} /> Somente Receptor 2.4G plugado no PC
                  </span>
                  <span className="wiz-chip warn">
                    <Unplug size={12} /> Cabo USB-C fora do controle
                  </span>
                </div>
              </motion.div>
            )}

            {step === 2 && (
              <motion.div
                key="stage-step2"
                className="wiz-stage-inner is-wired"
                initial={{ opacity: 0, y: 8 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -8 }}
                transition={{ duration: 0.22 }}
              >
                <div className="wiz-wired-assembly">
                  <img
                    src={usbcCableImg}
                    alt="Cabo USB-C de Dados"
                    className="wiz-cable-plug"
                    draggable={false}
                  />
                  <img
                    src={controllerSrc}
                    alt={profile.name}
                    className="wiz-ctrl-wired-hero"
                    draggable={false}
                  />
                </div>

                <div className="wiz-stage-badges">
                  <span className="wiz-chip ok">
                    <Cable size={12} /> Cabo USB-C de Dados conectado ao PC
                  </span>
                  <span className="wiz-chip warn">
                    <Unplug size={12} /> Receptor 2.4G desconectado do PC
                  </span>
                </div>
              </motion.div>
            )}

            {step === 3 && (
              <motion.div
                key="stage-step3"
                className={`wiz-stage-inner ${gamepad.connected ? "is-linked" : ""}`}
                initial={{ opacity: 0, y: 8 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -8 }}
                transition={{ duration: 0.22 }}
              >
                <img
                  src={dongleSrc}
                  alt="Receptor 2.4G"
                  className="wiz-dongle-verify"
                  draggable={false}
                />

                <div className={`wiz-rf-bridge ${gamepad.connected ? "linked" : ""}`}>
                  {gamepad.connected ? (
                    <CheckCircle2 size={22} />
                  ) : (
                    <Radio size={20} className="wiz-rf-pulse" />
                  )}
                  <span>{gamepad.connected ? "SINCRONIZADO" : "AGUARDANDO"}</span>
                  <small>
                    {gamepad.pressedButtons.length > 0
                      ? gamepad.pressedButtons.join(" + ")
                      : "2.4 GHz XInput"}
                  </small>
                </div>

                <img
                  src={controllerSrc}
                  alt={profile.name}
                  className={`wiz-ctrl-verify ${
                    gamepad.pressedButtons.length > 0 ? "btn-hit" : ""
                  }`}
                  draggable={false}
                />

                <div className="wiz-stage-badges">
                  <span className={`wiz-chip ${gamepad.connected ? "ok" : "warn"}`}>
                    <Radio size={12} />{" "}
                    {gamepad.connected
                      ? `Link 2.4G ativo no Slot XInput #${gamepad.slot + 1}`
                      : "Ligue o controle na chave 2.4G sem cabo"}
                  </span>
                </div>
              </motion.div>
            )}
          </AnimatePresence>
        </div>

        {/* Native .UFW Selector + 1-Click Permanent Dock RGB Patcher */}
        {step < 3 && channel === "native" && (
          <div className="wiz-ufw-box">
            <div className="flex w-full flex-wrap items-center justify-between gap-2">
              <span className="kicker">
                PACOTE JLUFW ({step === 1 ? "RECEPTOR DG" : "CONTROLE DV"}) ·{" "}
                {view.nativeEngine.jlDllPresent
                  ? "✓ JL_UPGRADE_GIP PRONTA"
                  : "⚠ VINCULE JL_UPGRADE_GIP.DLL"}
              </span>
              <div className="flex items-center gap-2">
                {step === 2 && selectedUfw && !selectedUfw.includes("_DockRGB") && (
                  <button
                    type="button"
                    className="mini-btn primary"
                    onClick={() =>
                      void onPatchUfwInPlace(selectedUfw).then((newPath) => {
                        if (newPath) setSelectedUfw(newPath);
                      })
                    }
                  >
                    <Sparkles size={12} /> Injetar Cores da Doca neste .UFW
                  </button>
                )}
                <button
                  type="button"
                  className="mini-btn"
                  onClick={() => void handleBrowseCustomUfw()}
                >
                  <FolderSearch size={12} /> Escolher .UFW...
                </button>
              </div>
            </div>

            {matchingUfws.length > 0 ? (
              <select
                className="select-dark"
                style={{ width: "100%", marginTop: 6 }}
                value={selectedUfw}
                onChange={(e) => setSelectedUfw(e.target.value)}
              >
                {matchingUfws.map((u) => (
                  <option key={u.fullPath} value={u.fullPath}>
                    {u.fileName} ({Math.round(u.sizeBytes / 1024)} KB
                    {u.versionHint ? ` · v${u.versionHint}` : ""}
                    {u.crc ? ` · CRC ${u.crc}` : ""})
                  </option>
                ))}
              </select>
            ) : (
              <small className="muted" style={{ display: "block", marginTop: 4 }}>
                {selectedUfw
                  ? `Selecionado: ${selectedUfw}`
                  : "Nenhum .ufw encontrado em Firmware\\. Extraia na Biblioteca ou clique em 'Escolher .UFW...'"}
              </small>
            )}
          </div>
        )}

        {/* Step 2 Dock Battery Colors Quick Bar */}
        {step === 2 && edition !== "G7Pro8K" && (
          <div className="wiz-dock-summary">
            <div className="flex items-center gap-2">
              <BatteryCharging size={14} className="accent" />
              <span style={{ fontSize: 11, fontWeight: 600 }}>
                Perfil LED da Doca (0–100%):
              </span>
              <div className="wiz-dock-dots">
                {[
                  { lbl: "≤25%", c: stg.s1Low, fb: "#FF3B30" },
                  { lbl: "50%", c: stg.s2Mid, fb: "#00C8FF" },
                  { lbl: "75%", c: stg.s3High, fb: "#FFB347" },
                  { lbl: "100%", c: stg.s4Full, fb: "#4ADE80" },
                ].map((d) => (
                  <span key={d.lbl} className="wiz-dock-pill" title={`${d.lbl}: ${d.c}`}>
                    <i style={{ background: d.c === "ORIGINAL" ? d.fb : d.c }} />
                    {d.lbl}
                  </span>
                ))}
              </div>
            </div>
            <button
              type="button"
              className="settings-link-inline"
              onClick={() => {
                onClose();
                onGoDockStudio();
              }}
            >
              Estúdio LED (USB / .UFW) →
            </button>
          </div>
        )}

        <p style={{ fontSize: 12.5, lineHeight: 1.6 }}>{instructions}</p>

        {/* Native Live Progress Bar */}
        {flashProg && (
          <div className="launch-progress" style={{ maxWidth: "100%", marginTop: 0 }}>
            <div>
              <span style={{ color: flashProg.error ? "var(--error)" : "#e9dce4" }}>
                {flashProg.message}
              </span>
              <b>{flashProg.percent}%</b>
            </div>
            <div className="launch-track">
              <span
                className="launch-fill"
                style={{ width: `${flashProg.percent}%` }}
              />
            </div>
          </div>
        )}

        <div
          className="folder-guide"
          style={{
            padding: "11px 14px",
            borderColor: usbIdeal ? "rgba(74, 222, 128, 0.3)" : undefined,
          }}
        >
          {usbGuardText}
        </div>

        <div className="flex w-full flex-wrap items-center justify-between gap-3">
          <div className="flex flex-wrap gap-2.5">
            {step < 3 && (
              <button className="primary-button" onClick={triggerStepFlasher}>
                {channel === "store" ? (
                  <ExternalLink size={15} />
                ) : channel === "nexusmod" ? (
                  <Unlock size={15} />
                ) : (
                  <Zap size={15} />
                )}
                {channel === "native"
                  ? `Gravar .UFW (${step === 1 ? "Receptor" : "Controle"})`
                  : channel === "nexusmod"
                    ? "Abrir GameSir Nexus Modificado"
                    : channel === "local"
                      ? `Abrir Gravador Local (${step === 1 ? "Receptor" : "Controle"})`
                      : `Abrir ${profile.updater}`}
              </button>
            )}
            <button className="secondary-button" onClick={onRefresh}>
              <RefreshCw size={14} /> Verificar USB
            </button>
          </div>

          <button
            className="secondary-button"
            onClick={() => {
              if (step === 1) {
                setSelectedUfw("");
                setStep(2);
              } else if (step === 2) {
                setStep(3);
              } else {
                onClose();
                onGoTester();
              }
            }}
          >
            {step < 3 ? "Concluí esta etapa" : "Laboratório Competitivo 8KHz"}{" "}
            <ArrowRight size={14} />
          </button>
        </div>
      </div>
    </Dialog>
  );
}
