import {
  ArrowUpRight,
  BatteryCharging,
  CheckCircle2,
  Cpu,
  HardDrive,
  ShieldCheck,
  Unlock,
  Usb,
  Zap,
} from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import logo from "../assets/logo.png";
import { GlowCard } from "../components/GlowCard";
import { LaunchCard } from "../components/LaunchCard";
import { WizardChannel } from "../components/WizardModal";
import { AppView, EditionKey } from "../lib/api";
import { getControllerArt } from "../lib/controllerArt";

const rise = (delay: number) => ({
  initial: { opacity: 0, y: 20 },
  animate: { opacity: 1, y: 0 },
  transition: { duration: 0.6, delay, type: "spring" as const },
});

export function Play({
  view,
  edition,
  onSelectEdition,
  onOpenWizard,
  onLaunchNexusMod,
  onGoLibrary,
  onGoUsb,
  onGoDockStudio,
}: {
  view: AppView;
  edition: EditionKey;
  onSelectEdition: (k: EditionKey) => void;
  onOpenWizard: (ed: EditionKey, chan: WizardChannel) => void;
  onLaunchNexusMod: () => void;
  onGoLibrary: () => void;
  onGoUsb: () => void;
  onGoDockStudio: () => void;
}) {
  const profile = view.profiles.find((p) => p.key === edition) ?? view.profiles[0];
  const devs = view.devices;
  const activeDev = devs.length === 1 ? devs[0] : null;
  const usbIdeal = Boolean(activeDev && activeDev.canFlashGip);
  const readyCount = view.inventory.filter((i) => i.controllerReady || i.receiverReady).length;
  const ufwCount = view.nativeEngine.ufwCount;
  const heroControllerImg = getControllerArt(edition, view.config.selectedTheme);

  const detectedKey = activeDev?.editionKeyHint as EditionKey | null;
  const canSyncTab = Boolean(
    detectedKey &&
      ["Wuchang", "ZZZ", "Stock", "G7Pro8K"].includes(detectedKey) &&
      detectedKey !== edition,
  );

  const usbVal =
    devs.length === 0
      ? "Desconectado"
      : devs.length === 1
        ? `${devs[0].editionKeyHint ?? "PID"} ${devs[0].pid}`
        : `${devs.length} Plugados`;

  const usbSub =
    devs.length === 0
      ? "Conecte 1 dispositivo por vez (Dongle ou Cabo)"
      : devs.length === 1
        ? `${devs[0].detectedEdition}${
            devs[0].firmwareVersion ? ` · FW v${devs[0].firmwareVersion}` : ""
          }`
        : "Desconecte um! Grave sempre 1 por vez.";

  const defaultChan: WizardChannel =
    edition === "G7Pro8K"
      ? "local"
      : view.unlockedNexus.present
        ? "nexusmod"
        : ufwCount > 0 && view.nativeEngine.jlDllPresent
          ? "native"
          : "local";

  return (
    <div className="page home-page">
      <motion.div className="home-banner-wrap" {...rise(0.08)}>
        <div className="home-banner-glow" />
        <GlowCard className="home-banner" beam>
          <div className="home-banner-wrapper">
            <div className="home-brand-line">
              <img src={logo} alt="" />
              <span>
                Central <b>GameSir G7 Pro</b> · Suite v7.0
              </span>
            </div>

            <h1 className="home-banner-title">
              {edition === "Stock"
                ? "Stock Original"
                : edition === "G7Pro8K"
                  ? "G7 Pro 8K PC"
                  : `Edição ${profile.shortTag}`}
            </h1>

            {/* Live Connected Hardware Identification Banner */}
            {activeDev ? (
              <div className="connected-edition-row">
                <span className="connected-edition-chip">
                  <CheckCircle2 size={13} />
                  Detectado: <b>{activeDev.detectedEdition}</b>
                  {activeDev.firmwareVersion
                    ? ` · FW v${activeDev.firmwareVersion}`
                    : ` · PID ${activeDev.pid}`}
                </span>
                {canSyncTab && detectedKey && (
                  <button
                    type="button"
                    className="connected-sync-btn"
                    onClick={() => onSelectEdition(detectedKey)}
                  >
                    Mudar p/ aba {detectedKey} →
                  </button>
                )}
              </div>
            ) : devs.length > 1 ? (
              <div className="connected-edition-row">
                <span className="connected-edition-chip warn">
                  ⚠ {devs.length} dispositivos conectados simultaneamente — deixe apenas 1!
                </span>
              </div>
            ) : null}

            <div className="edition-pills">
              {view.profiles.map((p) => (
                <button
                  key={p.key}
                  className={`edition-pill ${p.key === edition ? "active" : ""}`}
                  onClick={() => onSelectEdition(p.key)}
                >
                  {p.key === "Wuchang"
                    ? "Wuchang 5.4.2"
                    : p.key === "ZZZ"
                      ? "ZZZ 6.3.7"
                      : p.key === "Stock"
                        ? "Stock Original"
                        : "8K PC V5.08"}
                </button>
              ))}
            </div>

            <div className="home-banner-actions">
              <button
                className="primary-button"
                onClick={() => onOpenWizard(edition, defaultChan)}
              >
                <Zap size={15} /> Assistente Guiado
              </button>
              <button
                className="secondary-button"
                disabled={edition === "G7Pro8K"}
                onClick={() => onOpenWizard(edition, "native")}
              >
                <Cpu size={14} /> .UFW Nativo
              </button>
              <button
                className="secondary-button"
                disabled={edition === "G7Pro8K"}
                onClick={onLaunchNexusMod}
                title="Abre o GameSir Nexus Modificado / Desbloqueado para liberar atualizações"
              >
                <Unlock size={14} /> Nexus Mod
              </button>
              <button className="secondary-button" onClick={onGoDockStudio}>
                <BatteryCharging size={14} /> LED Doca
              </button>
            </div>

            <span className="home-banner-hint">{profile.packageNote}</span>
          </div>

          <AnimatePresence mode="wait">
            <motion.img
              key={`${edition}-${view.config.selectedTheme}`}
              src={heroControllerImg}
              alt={profile.name}
              draggable={false}
              className="home-hero-controller"
              initial={{ opacity: 0, x: 24, scale: 0.94 }}
              animate={{ opacity: 1, x: 0, scale: 1 }}
              exit={{ opacity: 0, x: -16, scale: 0.96 }}
              transition={{ duration: 0.32, ease: "easeOut" }}
            />
          </AnimatePresence>
        </GlowCard>

        <div className="home-launch-card">
          <LaunchCard
            editionKey={edition}
            selectedTheme={view.config.selectedTheme}
            shortTag={profile.shortTag}
            versionBadge={profile.versionBadge}
            usbConnected={usbIdeal}
            label={edition === "Stock" ? "RESTAURAR" : "GRAVAR"}
            onClick={() => onOpenWizard(edition, defaultChan)}
          />
        </div>
      </motion.div>

      <motion.div className="home-strip" {...rise(0.18)}>
        <Stat
          icon={<Usb size={16} />}
          value={usbVal}
          label="Identificação do Controle Conectado"
          sub={usbSub}
          tone={usbIdeal ? "good" : "warn"}
          onClick={onGoUsb}
        />
        <Stat
          icon={<HardDrive size={16} />}
          value={`${readyCount}/4 Exe · ${ufwCount} UFW`}
          label="Catálogo Local & Imagens .UFW"
          sub={view.config.firmwareDir}
          tone={readyCount > 0 || ufwCount > 0 ? "good" : "warn"}
          onClick={onGoLibrary}
        />
        <Stat
          icon={<ShieldCheck size={16} />}
          value={
            view.unlockedNexus.present
              ? `Nexus ${view.unlockedNexus.version ?? "Mod"}`
              : view.nativeEngine.jlDllPresent
                ? "Motor .UFW Ativo"
                : "Modo Local"
          }
          label="Nexus Modificado, Motor JieLi & G7Pair"
          sub={`Nexus Mod: ${view.unlockedNexus.present ? "Pronto" : "Vincular"} · G7Pair: ${
            view.g7pair.version ? `v${view.g7pair.version}` : view.g7pair.status
          }`}
          tone={
            view.unlockedNexus.present || view.nativeEngine.jlDllPresent || readyCount > 0
              ? "good"
              : "warn"
          }
          onClick={onGoLibrary}
        />
      </motion.div>
    </div>
  );
}

function Stat({
  icon,
  value,
  label,
  sub,
  tone,
  onClick,
}: {
  icon: React.ReactNode;
  value: string;
  label: string;
  sub: string;
  tone?: "good" | "warn";
  onClick: () => void;
}) {
  return (
    <button className={`home-stat ${tone ? `tone-${tone}` : ""}`} onClick={onClick}>
      <span className="home-stat-icon">{icon}</span>
      <div>
        <strong>{value}</strong>
        <span>{label}</span>
        <small title={sub}>{sub}</small>
      </div>
      <ArrowUpRight size={14} className="home-stat-go" />
    </button>
  );
}
