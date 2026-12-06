import { AnimatePresence, motion } from "motion/react";
import {
  Activity,
  BatteryCharging,
  BookOpen,
  Cpu,
  Download,
  ExternalLink,
  FileCheck2,
  FolderCog,
  FolderOpen,
  Gamepad2,
  Gauge,
  Plus,
  Radio,
  RefreshCw,
  RotateCcw,
  ShieldAlert,
  ShieldCheck,
  Sparkles,
  Trash2,
  Unlock,
  Usb,
  Vibrate,
  Zap,
} from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { DockLightingStudio } from "../components/DockLightingStudio";
import {
  AppView,
  DockBatteryStages,
  GamepadSnapshot,
  PollingBenchmarkResult,
} from "../lib/api";

export type StudioTab =
  | "tester"
  | "dock"
  | "automation"
  | "pair"
  | "usb"
  | "prereqs"
  | "faq";

const TABS: { id: StudioTab; name: string; icon: typeof Gamepad2 }[] = [
  { id: "tester", name: "Lab Competitivo 8K", icon: Gauge },
  { id: "dock", name: "LED Doca (0–100%)", icon: BatteryCharging },
  { id: "automation", name: "Automação & Tray", icon: Sparkles },
  { id: "pair", name: "Parear 2.4G (Nativo)", icon: Radio },
  { id: "usb", name: "Scanner USB & Conflitos", icon: Usb },
  { id: "prereqs", name: "Ambiente Windows", icon: ShieldCheck },
  { id: "faq", name: "FAQ & Atalhos", icon: BookOpen },
];

const ALL_BUTTONS = [
  "A",
  "B",
  "X",
  "Y",
  "LB",
  "RB",
  "View",
  "Menu",
  "L3",
  "R3",
  "D-Up",
  "D-Down",
  "D-Left",
  "D-Right",
];

const SECTORS = 36;

export function Settings({
  view,
  activeTab,
  onChangeTab,
  gamepad,
  recoilActive,
  onToggleRecoil,
  onBenchmarkPolling,
  onSaveDockStages,
  onApplyDockLiveUsb,
  onPatchUfwPermanent,
  onSavePrefs,
  onSaveAutomation,
  onAddGameRule,
  onRemoveGameRule,
  onHideToTray,
  onCloseConflicts,
  onPrepareDongleNative,
  onPickG7pairDir,
  onLaunchNexusMod,
  onRefresh,
  onLaunchG7Pair,
  onUsbipdUnbind,
  onInstallUsbipd,
  onVerifyFileHash,
  onOpenFolder,
  onOpenLink,
  onExportReport,
}: {
  view: AppView;
  activeTab: StudioTab;
  onChangeTab: (t: StudioTab) => void;
  gamepad: GamepadSnapshot;
  recoilActive: boolean;
  onToggleRecoil: () => void;
  onBenchmarkPolling: () => Promise<PollingBenchmarkResult | null>;
  onSaveDockStages: (stages: DockBatteryStages) => void;
  onApplyDockLiveUsb: (stages: DockBatteryStages) => void;
  onPatchUfwPermanent: (ufwPath: string, stages: DockBatteryStages) => void;
  onSavePrefs: (ed: string, th: string, rgb: string) => void;
  onSaveAutomation: (tray: boolean, nav: boolean, watcher: boolean) => void;
  onAddGameRule: (exe: string, label: string, slot: string) => void;
  onRemoveGameRule: (exe: string) => void;
  onHideToTray: () => void;
  onCloseConflicts: () => void;
  onPrepareDongleNative: () => void;
  onPickG7pairDir: () => void;
  onLaunchNexusMod: () => void;
  onRefresh: () => void;
  onLaunchG7Pair: () => void;
  onUsbipdUnbind: () => void;
  onInstallUsbipd: () => void;
  onVerifyFileHash: (expected: string) => void;
  onOpenFolder: (which: "firmware" | "g7pair" | "nexus" | "backups" | "appdata") => void;
  onOpenLink: (target: string) => void;
  onExportReport: () => void;
}) {
  const [expectedHash, setExpectedHash] = useState("");
  const [turboHz, setTurboHz] = useState(0);
  const prevMaskRef = useRef(0);
  const timestampsRef = useRef<number[]>([]);

  // Stage 2 (v6.4) — Polling Benchmark + 360° Circularity + Deadzone Inspector state
  const [benchBusy, setBenchBusy] = useState(false);
  const [benchRes, setBenchRes] = useState<PollingBenchmarkResult | null>(null);
  const [recCirc, setRecCirc] = useState(false);
  const [leftBins, setLeftBins] = useState<number[]>(() => Array(SECTORS).fill(0));
  const [rightBins, setRightBins] = useState<number[]>(() => Array(SECTORS).fill(0));
  const [minStickRaw, setMinStickRaw] = useState<number>(0);
  const [minTrigRaw, setMinTrigRaw] = useState<number>(0);

  // Stage 3 (v6.5) — Add Game Rule form
  const [newRuleExe, setNewRuleExe] = useState("");
  const [newRuleLabel, setNewRuleLabel] = useState("");
  const [newRuleSlot, setNewRuleSlot] = useState("M1 · Principal");

  useEffect(() => {
    const now = performance.now() / 1000;
    timestampsRef.current = timestampsRef.current.filter((t) => now - t <= 1.0);
    const newlyPressed = gamepad.buttonsMask & ~prevMaskRef.current;
    if (newlyPressed !== 0) {
      timestampsRef.current.push(now);
    }
    prevMaskRef.current = gamepad.buttonsMask;
    setTurboHz(timestampsRef.current.length);
  }, [gamepad.packet, gamepad.buttonsMask]);

  // Update 360° Circularity bins & Deadzone Inspector
  useEffect(() => {
    if (!gamepad.connected) return;
    const rawRadialL = Math.hypot(gamepad.thumbLx, gamepad.thumbLy);
    const rawRadialR = Math.hypot(gamepad.thumbRx, gamepad.thumbRy);
    const activeRadial = Math.max(rawRadialL, rawRadialR);
    if (activeRadial > 15 && (minStickRaw === 0 || activeRadial < minStickRaw)) {
      setMinStickRaw(Math.round(activeRadial));
    }
    const minT = Math.max(gamepad.leftTrigger, gamepad.rightTrigger);
    if (minT > 0 && (minTrigRaw === 0 || minT < minTrigRaw)) {
      setMinTrigRaw(minT);
    }

    if (!recCirc) return;
    const normL = Math.min(1.25, rawRadialL / 32767);
    const normR = Math.min(1.25, rawRadialR / 32767);

    if (normL > 0.35) {
      const ang = (Math.atan2(gamepad.thumbLy, gamepad.thumbLx) * 180) / Math.PI;
      const idx = Math.floor(((ang + 360) % 360) / (360 / SECTORS)) % SECTORS;
      setLeftBins((prev) => {
        if (normL <= prev[idx]) return prev;
        const copy = [...prev];
        copy[idx] = normL;
        return copy;
      });
    }
    if (normR > 0.35) {
      const ang = (Math.atan2(gamepad.thumbRy, gamepad.thumbRx) * 180) / Math.PI;
      const idx = Math.floor(((ang + 360) % 360) / (360 / SECTORS)) % SECTORS;
      setRightBins((prev) => {
        if (normR <= prev[idx]) return prev;
        const copy = [...prev];
        copy[idx] = normR;
        return copy;
      });
    }
  }, [gamepad, recCirc, minStickRaw, minTrigRaw]);

  const calcCircMetrics = (bins: number[]) => {
    const filled = bins.filter((v) => v > 0.45);
    if (filled.length < 8) return { errorPct: null as number | null, coverage: filled.length };
    const avgErr =
      (filled.reduce((acc, v) => acc + Math.abs(v - 1.0), 0) / filled.length) * 100;
    return {
      errorPct: Math.round(avgErr * 10) / 10,
      coverage: filled.length,
    };
  };

  const leftMetrics = useMemo(() => calcCircMetrics(leftBins), [leftBins]);
  const rightMetrics = useMemo(() => calcCircMetrics(rightBins), [rightBins]);

  const buildPolygonPoints = (bins: number[]) => {
    const pts: string[] = [];
    for (let i = 0; i < SECTORS; i++) {
      const r = bins[i] > 0.1 ? Math.min(1.12, bins[i]) * 42 : 0;
      if (r === 0) continue;
      const rad = ((i * (360 / SECTORS) + 5) * Math.PI) / 180;
      const x = 50 + Math.cos(rad) * r;
      const y = 50 - Math.sin(rad) * r;
      pts.push(`${x.toFixed(1)},${y.toFixed(1)}`);
    }
    return pts.join(" ");
  };

  const lxPct = Math.round((gamepad.thumbLx / 32767) * 100);
  const lyPct = Math.round((gamepad.thumbLy / 32767) * 100);
  const rxPct = Math.round((gamepad.thumbRx / 32767) * 100);
  const ryPct = Math.round((gamepad.thumbRy / 32767) * 100);
  const lMag = Math.min(100, Math.round(Math.hypot(lxPct, lyPct)));
  const rMag = Math.min(100, Math.round(Math.hypot(rxPct, ryPct)));
  const ltPct = Math.round((gamepad.leftTrigger / 255) * 100);
  const rtPct = Math.round((gamepad.rightTrigger / 255) * 100);

  return (
    <div className="page settings-page">
      <div className="settings-layout">
        <nav className="settings-nav" aria-label="Seções do Estúdio">
          {TABS.map((t) => (
            <button
              key={t.id}
              aria-current={activeTab === t.id ? "page" : undefined}
              onClick={() => onChangeTab(t.id)}
            >
              <t.icon size={16} />
              {t.name}
              {activeTab === t.id && <motion.i layoutId="setting-marker" />}
            </button>
          ))}
        </nav>

        <section className="settings-content">
          <AnimatePresence mode="wait">
            <motion.div
              key={activeTab}
              initial={{ opacity: 0, y: 8 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -5 }}
              transition={{ duration: 0.18 }}
            >
              {activeTab === "tester" && (
                <>
                  <div className="settings-section-heading">
                    <span className="kicker">
                      ETAPA 2 · POLLING RATE 8KHZ, CIRCULARIDADE 360°, DEADZONE &amp; RECUO
                    </span>
                    <h2>Laboratório Competitivo GameSir G7 Pro</h2>
                  </div>

                  <div className="inline-notice">
                    <span>
                      {gamepad.connected
                        ? `✓ Controle no Slot XInput #${gamepad.slot + 1} (Pacote #${gamepad.packet})`
                        : "Aguardando controle XInput... Conecte por USB-C ou ligue o receptor 2.4G."}
                    </span>
                    <div className="flex flex-wrap items-center gap-2">
                      <button
                        className={`mini-btn ${recCirc ? "primary" : ""}`}
                        onClick={() => setRecCirc((v) => !v)}
                      >
                        <Cpu size={13} />{" "}
                        {recCirc ? "Pausar Circularidade 360°" : "Gravar Circularidade 360°"}
                      </button>
                      <button
                        className="mini-btn"
                        onClick={() => {
                          setLeftBins(Array(SECTORS).fill(0));
                          setRightBins(Array(SECTORS).fill(0));
                          setMinStickRaw(0);
                          setMinTrigRaw(0);
                        }}
                      >
                        <RotateCcw size={13} /> Zerar Traçado
                      </button>
                      <button className="mini-btn primary" onClick={onToggleRecoil}>
                        <Vibrate size={13} />{" "}
                        {recoilActive ? "Parar Recuo" : "Recuo LT/RT (8s)"}
                      </button>
                    </div>
                  </div>

                  {/* 360° Circularity Vector Sticks */}
                  <div className="tester-grid">
                    <div className="stick-box">
                      <div className="stick-well">
                        <svg viewBox="0 0 100 100" className="circ-svg">
                          <circle
                            cx="50"
                            cy="50"
                            r="42"
                            fill="none"
                            stroke="rgba(255,255,255,0.14)"
                            strokeWidth="1"
                          />
                          {leftBins.some((v) => v > 0.1) && (
                            <polygon
                              points={buildPolygonPoints(leftBins)}
                              fill="rgba(255, 122, 92, 0.22)"
                              stroke="#ff7a5c"
                              strokeWidth="1.5"
                            />
                          )}
                        </svg>
                        <div
                          className="stick-dot"
                          style={{
                            left: `${50 + lxPct * 0.42}%`,
                            top: `${50 - lyPct * 0.42}%`,
                          }}
                        />
                      </div>
                      <div>
                        <span className="kicker">ANALÓGICO ESQUERDO (LS · TMR/HALL)</span>
                        <strong style={{ fontSize: 15, display: "block", marginTop: 4 }}>
                          X: {lxPct}% | Y: {lyPct}% ({lMag}%)
                        </strong>
                        <small className="muted" style={{ display: "block" }}>
                          Circularidade:{" "}
                          <b style={{ color: "var(--success)" }}>
                            {leftMetrics.errorPct !== null
                              ? `${leftMetrics.errorPct}% erro médio (${leftMetrics.coverage}/36 setores)`
                              : "Ative 'Gravar' e gire 360°"}
                          </b>
                        </small>
                      </div>
                    </div>

                    <div className="stick-box">
                      <div className="stick-well">
                        <svg viewBox="0 0 100 100" className="circ-svg">
                          <circle
                            cx="50"
                            cy="50"
                            r="42"
                            fill="none"
                            stroke="rgba(255,255,255,0.14)"
                            strokeWidth="1"
                          />
                          {rightBins.some((v) => v > 0.1) && (
                            <polygon
                              points={buildPolygonPoints(rightBins)}
                              fill="rgba(74, 222, 128, 0.2)"
                              stroke="#4ade80"
                              strokeWidth="1.5"
                            />
                          )}
                        </svg>
                        <div className="stick-sniper-ring" title="Anel de referência Sniper 50%" />
                        <div
                          className="stick-dot"
                          style={{
                            left: `${50 + rxPct * 0.42}%`,
                            top: `${50 - ryPct * 0.42}%`,
                          }}
                        />
                      </div>
                      <div>
                        <span className="kicker">ANALÓGICO DIREITO (RS · SNIPER 50%)</span>
                        <strong style={{ fontSize: 15, display: "block", marginTop: 4 }}>
                          X: {rxPct}% | Y: {ryPct}% ({rMag}%)
                        </strong>
                        <small className="muted" style={{ display: "block" }}>
                          Circularidade:{" "}
                          <b style={{ color: "var(--success)" }}>
                            {rightMetrics.errorPct !== null
                              ? `${rightMetrics.errorPct}% erro médio (${rightMetrics.coverage}/36 setores)`
                              : "Ative 'Gravar' e gire 360°"}
                          </b>
                        </small>
                      </div>
                    </div>
                  </div>

                  {/* Real Polling Rate & Jitter Benchmark + Deadzone Inspector */}
                  <div className="settings-two">
                    <section className="settings-card glass-card">
                      <div className="flex items-center justify-between gap-2">
                        <h3>Medidor Real de Polling Rate (Hz) &amp; Jitter</h3>
                        <button
                          className="mini-btn primary"
                          disabled={benchBusy}
                          onClick={() => {
                            setBenchBusy(true);
                            void onBenchmarkPolling()
                              .then((res) => {
                                if (res) setBenchRes(res);
                              })
                              .finally(() => setBenchBusy(false));
                          }}
                        >
                          <Gauge size={13} />{" "}
                          {benchBusy ? "Aferindo (gire LS)..." : "Medir Polling Rate"}
                        </button>
                      </div>
                      <p className="card-description" style={{ marginBottom: 12 }}>
                        Gire continuamente o Analógico Esquerdo (LS) durante 1.8s após clicar para
                        medir a frequência real de pacotes e o jitter em microssegundos.
                      </p>

                      {benchRes ? (
                        <div>
                          <div className="perf-head">
                            <strong>{benchRes.avgHz} Hz</strong>
                            <span className="perf-label s4">{benchRes.ratingTier}</span>
                          </div>
                          <p className="perf-sub" style={{ marginTop: 8 }}>
                            Intervalo médio: <b>{benchRes.avgIntervalMs} ms</b> (min{" "}
                            {benchRes.minIntervalMs} ms / máx {benchRes.maxIntervalMs} ms) · Jitter:{" "}
                            <b>{benchRes.jitterUs} µs</b> ({benchRes.samples} amostras)
                          </p>
                        </div>
                      ) : (
                        <p className="muted">
                          Clique em &ldquo;Medir Polling Rate&rdquo; e mova o analógico em círculos
                          para aferir 250Hz / 500Hz / 1000Hz / 8000Hz.
                        </p>
                      )}
                    </section>

                    <section className="settings-card glass-card">
                      <h3>Inspetor de Zona Morta (Deadzone) &amp; Turbo</h3>
                      <p className="card-description" style={{ marginBottom: 10 }}>
                        Menor sinal bruto detectado (0–32767 nos analógicos e 0–255 nos gatilhos) +
                        contador de disparos por segundo.
                      </p>
                      <div className="perf-refs">
                        <div>
                          <span>Deadzone Mínima Analógico (Bruto)</span>
                          <b>
                            {minStickRaw > 0
                              ? `${minStickRaw} / 32767 (${((minStickRaw / 32767) * 100).toFixed(2)}%)`
                              : "Toque levemente no analógico"}
                          </b>
                        </div>
                        <div>
                          <span>Ativação Inicial Gatilho Hair-Trigger</span>
                          <b>
                            {minTrigRaw > 0
                              ? `${minTrigRaw} / 255 (${((minTrigRaw / 255) * 100).toFixed(1)}%)`
                              : "Pressione levemente LT ou RT"}
                          </b>
                        </div>
                        <div>
                          <span>Taxa de Disparo (Turbo / Rapid Press)</span>
                          <b>{turboHz} cliques/seg</b>
                        </div>
                      </div>
                    </section>
                  </div>

                  {/* Triggers + Buttons */}
                  <div className="settings-two">
                    <section className="settings-card glass-card">
                      <h3>Gatilhos Hall Effect (LT / RT)</h3>
                      <div style={{ marginBottom: 12, marginTop: 8 }}>
                        <div className="flex justify-between text-[11px]">
                          <span>Gatilho Esquerdo (LT)</span>
                          <b>
                            {ltPct}% ({gamepad.leftTrigger}/255)
                          </b>
                        </div>
                        <div className="trigger-meter">
                          <div className="trigger-fill" style={{ width: `${ltPct}%` }} />
                        </div>
                      </div>
                      <div>
                        <div className="flex justify-between text-[11px]">
                          <span>Gatilho Direito (RT)</span>
                          <b>
                            {rtPct}% ({gamepad.rightTrigger}/255)
                          </b>
                        </div>
                        <div className="trigger-meter">
                          <div className="trigger-fill" style={{ width: `${rtPct}%` }} />
                        </div>
                      </div>
                    </section>

                    <section className="settings-card glass-card">
                      <div className="flex items-center justify-between">
                        <h3>Mapa de Botões XInput</h3>
                        <button
                          className="settings-link-inline"
                          onClick={() => onOpenLink("gamepad_web")}
                        >
                          Web Tester <ExternalLink size={12} />
                        </button>
                      </div>
                      <div className="swatch-row" style={{ marginTop: 12 }}>
                        {ALL_BUTTONS.map((btn) => (
                          <span
                            key={btn}
                            className={`gp-btn-chip ${
                              gamepad.pressedButtons.includes(btn) ? "pressed" : ""
                            }`}
                          >
                            {btn}
                          </span>
                        ))}
                      </div>
                    </section>
                  </div>
                </>
              )}

              {activeTab === "dock" && (
                <>
                  <div className="settings-section-heading">
                    <span className="kicker">
                      CÓDIGOS DA COMUNIDADE, SINCRONIA DE CARCAÇA, PATCHER .UFW &amp; USB/GIP
                    </span>
                    <h2>Estúdio de Iluminação da Doca GameSir G7 Pro</h2>
                  </div>

                  <section className="settings-card glass-card">
                    <h3>Cores das 5 Barras LED por Nível de Bateria</h3>
                    <p className="card-description">
                      Simule quantas barras acendem em cada porcentagem, copie/importe códigos{" "}
                      <code>G7DOCK:...</code> e aplique permanentemente no <code>.UFW</code> ou via
                      USB/GIP.
                    </p>
                    <DockLightingStudio
                      stages={view.config.dockStages}
                      selectedTheme={view.config.selectedTheme}
                      controllerUfws={view.nativeEngine.ufwCatalog}
                      onSaveStages={onSaveDockStages}
                      onApplyLiveUsb={onApplyDockLiveUsb}
                      onPatchUfwPermanent={onPatchUfwPermanent}
                      onImportThemeAndStages={(th, st) => {
                        if (th) {
                          onSavePrefs(view.config.selectedEdition, th, st.s4Full);
                        }
                        onSaveDockStages(st);
                      }}
                    />
                  </section>
                </>
              )}

              {activeTab === "automation" && (
                <>
                  <div className="settings-section-heading">
                    <span className="kicker">
                      ETAPA 3 · BANDEJA DO SISTEMA (TRAY), PERFIS POR JOGO &amp; MODO CONTROLE
                    </span>
                    <h2>Automação Diária &amp; Qualidade de Vida</h2>
                  </div>

                  <section className="settings-card glass-card">
                    <h3>Preferências de Segundo Plano &amp; Navegação Couch-Friendly</h3>

                    <div className="setting-row">
                      <div>
                        <strong>Minimizar para a Bandeja do Sistema (System Tray) ao fechar</strong>
                        <p>
                          Mantém a Central leve ao lado do relógio do Windows com menu rápido para
                          aplicar LED da Doca e destravar o receptor.
                        </p>
                      </div>
                      <div className="flex items-center gap-3">
                        <button className="secondary-button" onClick={onHideToTray}>
                          Testar Bandeja Agora
                        </button>
                        <button
                          type="button"
                          className="toggle"
                          role="switch"
                          aria-checked={view.config.minimizeToTray}
                          onClick={() =>
                            onSaveAutomation(
                              !view.config.minimizeToTray,
                              view.config.gamepadNavEnabled,
                              view.config.gameWatcherEnabled,
                            )
                          }
                        >
                          <span />
                        </button>
                      </div>
                    </div>

                    <div className="setting-row">
                      <div>
                        <strong>Navegação por Controle na Interface (LB / RB)</strong>
                        <p>
                          Permite alternar entre as telas Início, Firmwares e Estúdio usando os
                          botões LB e RB do G7 Pro quando estiver jogando na TV/sofá.
                        </p>
                      </div>
                      <button
                        type="button"
                        className="toggle"
                        role="switch"
                        aria-checked={view.config.gamepadNavEnabled}
                        onClick={() =>
                          onSaveAutomation(
                            view.config.minimizeToTray,
                            !view.config.gamepadNavEnabled,
                            view.config.gameWatcherEnabled,
                          )
                        }
                      >
                        <span />
                      </button>
                    </div>

                    <div className="setting-row">
                      <div>
                        <strong>Game Watcher Automático (Perfis por Jogo em Segundo Plano)</strong>
                        <p>
                          Detecta jogos abertos a cada 5s e aplica automaticamente o preset RGB da
                          Doca + lembrete do perfil M1–M4.
                        </p>
                      </div>
                      <button
                        type="button"
                        className="toggle"
                        role="switch"
                        aria-checked={view.config.gameWatcherEnabled}
                        onClick={() =>
                          onSaveAutomation(
                            view.config.minimizeToTray,
                            view.config.gamepadNavEnabled,
                            !view.config.gameWatcherEnabled,
                          )
                        }
                      >
                        <span />
                      </button>
                    </div>
                  </section>

                  <section className="settings-card glass-card">
                    <h3>Regras de Jogos Monitorados pelo Game Watcher</h3>
                    <p className="card-description">
                      Adicione o executável de qualquer jogo: ele herdará as 4 cores atualmente
                      configuradas no seu Estúdio da Doca!
                    </p>

                    <div className="flex flex-wrap items-center gap-2" style={{ marginBottom: 14 }}>
                      <input
                        type="text"
                        className="input-dark"
                        placeholder="Executável (ex: eldenring.exe)"
                        value={newRuleExe}
                        onChange={(e) => setNewRuleExe(e.target.value)}
                      />
                      <input
                        type="text"
                        className="input-dark"
                        placeholder="Nome do Jogo (ex: Elden Ring)"
                        value={newRuleLabel}
                        onChange={(e) => setNewRuleLabel(e.target.value)}
                      />
                      <select
                        className="select-dark"
                        value={newRuleSlot}
                        onChange={(e) => setNewRuleSlot(e.target.value)}
                      >
                        <option value="M1 · Principal">M1 · Principal</option>
                        <option value="M2 · Soulslike / Ação">M2 · Soulslike / Ação</option>
                        <option value="M3 · FPS Hair Trigger">M3 · FPS Hair Trigger</option>
                        <option value="M4 · Corrida / Linear">M4 · Corrida / Linear</option>
                      </select>
                      <button
                        type="button"
                        className="primary-button"
                        onClick={() => {
                          onAddGameRule(newRuleExe, newRuleLabel, newRuleSlot);
                          setNewRuleExe("");
                          setNewRuleLabel("");
                        }}
                      >
                        <Plus size={14} /> Salvar Regra c/ Cores Atuais
                      </button>
                    </div>

                    <div className="vault-list">
                      {view.config.gameRules.map((rule) => (
                        <div key={rule.exeName} className="vault-item">
                          <div>
                            <strong>
                              {rule.label} <span className="role-badge">{rule.profileSlot}</span>
                            </strong>
                            <small>
                              Processo: <code>{rule.exeName}</code> · Cores:{" "}
                              {rule.dockStages.s1Low} / {rule.dockStages.s2Mid} /{" "}
                              {rule.dockStages.s3High} / {rule.dockStages.s4Full}
                            </small>
                          </div>
                          <button
                            type="button"
                            className="mini-btn"
                            onClick={() => onRemoveGameRule(rule.exeName)}
                          >
                            <Trash2 size={13} /> Remover
                          </button>
                        </div>
                      ))}
                    </div>
                  </section>
                </>
              )}

              {activeTab === "pair" && (
                <>
                  <div className="settings-section-heading">
                    <span className="kicker">
                      ETAPA 4 · ORQUESTRADOR GUIADO 2.4G, FACTORY HID &amp; USBIPD
                    </span>
                    <h2>Central Nativa de Pareamento 2.4 GHz</h2>
                  </div>

                  <section className="settings-card glass-card">
                    <h3>Ações Diretas de Pareamento &amp; Preparação Factory HID</h3>
                    <p className="card-description">
                      Execute a preparação Factory HID diretamente pela Central ou abra o G7Pair
                      v0.4.6 em Português com verificação de segurança USB.
                    </p>

                    <div className="setting-row">
                      <div>
                        <strong>Passo 1 Nativo: Preparar Receptor p/ Factory HID (Admin)</strong>
                        <p>
                          Executa o <code>prepare-dongle.ps1</code> diretamente pela Central sem
                          precisar abrir o terminal manualmente.
                        </p>
                      </div>
                      <button className="primary-button" onClick={onPrepareDongleNative}>
                        <Zap size={15} /> Preparar Dongle Agora
                      </button>
                    </div>

                    <div className="setting-row">
                      <div>
                        <strong>Passo 2: Abrir G7Pair em Português (--lang pt-BR)</strong>
                        <p>
                          Status do pacote:{" "}
                          {view.g7pair.version
                            ? `Verificado v${view.g7pair.version}`
                            : view.g7pair.status}
                        </p>
                      </div>
                      <div className="flex gap-2">
                        <button className="secondary-button" onClick={onLaunchG7Pair}>
                          <Radio size={15} /> Abrir G7Pair
                        </button>
                        <button
                          className="secondary-button"
                          title="Selecionar pasta do G7Pair"
                          onClick={onPickG7pairDir}
                        >
                          <FolderCog size={15} />
                        </button>
                        {view.g7pair.directory && (
                          <button
                            className="secondary-button"
                            title="Abrir pasta no Explorer"
                            onClick={() => onOpenFolder("g7pair")}
                          >
                            <FolderOpen size={15} />
                          </button>
                        )}
                      </div>
                    </div>

                    <div className="setting-row">
                      <div>
                        <strong>Desbloquear Receptor Preso (usbipd unbind --all)</strong>
                        <p>
                          Se o receptor sumir por mais de 30s após Prepare Dongle, libera o driver
                          USBIP com elevação UAC.
                        </p>
                      </div>
                      <button className="danger-button" onClick={onUsbipdUnbind}>
                        <Unlock size={15} /> Destravar Receptor
                      </button>
                    </div>

                    <div className="setting-row">
                      <div>
                        <strong>Instalar usbipd-win v5.3.0 (x64)</strong>
                        <p>
                          Status atual: {view.usbipdInstalled ? "✓ Instalado" : "⚠ Não encontrado"}{" "}
                          (não exige WSL nem Linux).
                        </p>
                      </div>
                      <div className="flex gap-2">
                        <button className="secondary-button" onClick={onInstallUsbipd}>
                          <Download size={15} /> Instalar via Winget
                        </button>
                        <button
                          className="secondary-button"
                          onClick={() => onOpenLink("usbipd_github")}
                        >
                          MSI GitHub <ExternalLink size={13} />
                        </button>
                      </div>
                    </div>
                  </section>
                </>
              )}

              {activeTab === "usb" && (
                <>
                  <div className="settings-section-heading">
                    <span className="kicker">
                      DETECÇÃO DE EDIÇÃO, ENCERRADOR DE CONFLITOS (1 CLIQUE) &amp; SHA-256
                    </span>
                    <h2>Scanner Nativo de Dispositivos GameSir</h2>
                  </div>

                  <section className="settings-card glass-card">
                    <div className="flex items-center justify-between">
                      <div>
                        <h3>Dispositivos Conectados (VID_3537 / VID_0F0D)</h3>
                        <p className="card-description">
                          Identifica automaticamente a edição conectada, revisão BCD do firmware e
                          compatibilidade com Xbox GIP.
                        </p>
                      </div>
                      <button className="primary-button" onClick={onRefresh}>
                        <RefreshCw size={15} /> Escanear Portas USB
                      </button>
                    </div>

                    <table className="usb-table">
                      <thead>
                        <tr>
                          <th>PID</th>
                          <th>Edição Detectada</th>
                          <th>Versão FW</th>
                          <th>Driver</th>
                          <th>Diagnóstico de Modo</th>
                        </tr>
                      </thead>
                      <tbody>
                        {view.devices.length === 0 ? (
                          <tr>
                            <td colSpan={5} style={{ color: "#a99ca6" }}>
                              Nenhum dispositivo GameSir G7 Pro conectado no momento.
                            </td>
                          </tr>
                        ) : (
                          view.devices.map((d) => (
                            <tr key={d.instanceId}>
                              <td>
                                <span className="role-badge">{d.pid}</span>
                              </td>
                              <td>
                                <b>{d.detectedEdition}</b>
                              </td>
                              <td style={{ fontFamily: "monospace" }}>
                                {d.firmwareVersion ? `v${d.firmwareVersion}` : "Via GIP"}
                              </td>
                              <td>{d.service || "-"}</td>
                              <td
                                style={{
                                  color: d.canFlashGip ? "var(--success)" : "var(--sun)",
                                }}
                              >
                                {d.roleHint}
                              </td>
                            </tr>
                          ))
                        )}
                      </tbody>
                    </table>
                  </section>

                  <section className="settings-card glass-card">
                    <h3>Encerrador Seguro de Processos Conflitantes &amp; SHA-256</h3>
                    <div className="setting-row">
                      <div>
                        <strong>
                          {view.conflicts.length === 0
                            ? "✓ Nenhum processo conflitante em execução"
                            : `⚠ Em segundo plano: ${view.conflicts.join(", ")}`}
                        </strong>
                        <p>
                          Encerre com 1 clique softwares que travam portas HID/GIP (Steam, Nexus,
                          Connect, DS4Windows, reWASD) antes de atualizar ou parear.
                        </p>
                      </div>
                      <div className="flex items-center gap-2">
                        {view.conflicts.length > 0 && (
                          <button className="danger-button" onClick={onCloseConflicts}>
                            <ShieldAlert size={15} /> Fechar Conflitos Agora
                          </button>
                        )}
                        <button className="secondary-button" onClick={onRefresh}>
                          <Activity size={15} /> Atualizar
                        </button>
                      </div>
                    </div>

                    <div className="setting-row">
                      <div style={{ paddingRight: 12 }}>
                        <strong>Calcular e Comparar SHA-256 de Arquivo</strong>
                        <input
                          type="text"
                          className="input-dark"
                          style={{ width: "100%", marginTop: 8 }}
                          placeholder="Opcional: cole os 64 caracteres hexadecimais esperados..."
                          value={expectedHash}
                          onChange={(e) => setExpectedHash(e.target.value)}
                        />
                      </div>
                      <button
                        className="secondary-button"
                        onClick={() => onVerifyFileHash(expectedHash)}
                      >
                        <FileCheck2 size={15} /> Escolher Arquivo
                      </button>
                    </div>
                  </section>
                </>
              )}

              {activeTab === "prereqs" && (
                <>
                  <div className="settings-section-heading">
                    <span className="kicker">DIAGNÓSTICO DO SISTEMA · NEXUS MOD &amp; MOTOR .UFW</span>
                    <h2>Estado do Ambiente Windows &amp; Motores Nativos</h2>
                  </div>

                  <div className="spec-grid">
                    <div className="spec panel">
                      <span className="spec-icon">
                        <ShieldCheck size={18} />
                      </span>
                      <div>
                        <strong>{view.developerMode ? "Ativado (OK)" : "Desativado"}</strong>
                        <small>MODO DESENVOLVEDOR (P/ NEXUS MOD)</small>
                      </div>
                    </div>
                    <div className="spec panel">
                      <span className="spec-icon">
                        <Unlock size={18} />
                      </span>
                      <div>
                        <strong>
                          {view.unlockedNexus.present
                            ? `Pronto (${view.unlockedNexus.version ?? "Portátil"})`
                            : "Não vinculado"}
                        </strong>
                        <small>GAMESIR NEXUS MODIFICADO</small>
                      </div>
                    </div>
                    <div className="spec panel">
                      <span className="spec-icon">
                        <ShieldAlert size={18} />
                      </span>
                      <div>
                        <strong>{view.smartAppControl.label}</strong>
                        <small>SMART APP CONTROL (WINDOWS 11)</small>
                      </div>
                    </div>
                    <div className="spec panel">
                      <span className="spec-icon">
                        <Usb size={18} />
                      </span>
                      <div>
                        <strong>
                          {view.nativeEngine.jlDllPresent
                            ? `DLL OK · ${view.nativeEngine.ufwCount} UFW`
                            : `${view.nativeEngine.ufwCount} UFW`}
                        </strong>
                        <small>MOTOR NATIVO JL_UPGRADE_GIP</small>
                      </div>
                    </div>
                  </div>

                  <section className="settings-card glass-card">
                    <h3>Ações Rápidas do Sistema</h3>
                    <div className="setting-row">
                      <div>
                        <strong>Abrir GameSir Nexus Modificado (Liberar Atualização)</strong>
                        <p>
                          Registra o AppxManifest.xml portátil e abre a janela desbloqueada do
                          GameSir Nexus.
                        </p>
                      </div>
                      <button className="primary-button" onClick={onLaunchNexusMod}>
                        <Unlock size={15} /> Iniciar Nexus Mod
                      </button>
                    </div>
                    <div className="setting-row">
                      <div>
                        <strong>Configurações de Modo Desenvolvedor do Windows</strong>
                        <p>Necessário estar ativado para abrir o pacote portátil do Nexus Mod.</p>
                      </div>
                      <button
                        className="secondary-button"
                        onClick={() => onOpenLink("devmode")}
                      >
                        Abrir Configurações
                      </button>
                    </div>
                    <div className="setting-row">
                      <div>
                        <strong>Segurança do Windows (Smart App Control)</strong>
                        <p>Desative caso o Windows 11 bloqueie pacotes portáteis não assinados.</p>
                      </div>
                      <button className="secondary-button" onClick={() => onOpenLink("sac")}>
                        Abrir Segurança
                      </button>
                    </div>
                    <div className="setting-row">
                      <div>
                        <strong>Exportar Relatório Completo de Diagnóstico v7.0</strong>
                        <p>
                          Salva um arquivo JSON com edição detectada, catálogo .UFW, backups, regras
                          de jogos e perfil de cores da doca.
                        </p>
                      </div>
                      <button className="secondary-button" onClick={onExportReport}>
                        Salvar Relatório JSON
                      </button>
                    </div>
                  </section>
                </>
              )}

              {activeTab === "faq" && (
                <>
                  <div className="settings-section-heading">
                    <span className="kicker">REFERÊNCIA RÁPIDA</span>
                    <h2>Atalhos de Hardware &amp; Solução de Problemas</h2>
                  </div>

                  <section className="settings-card glass-card">
                    <h3>Combinações de Botões no Controle G7 Pro</h3>
                    <div className="perf-refs">
                      <div>
                        <span>Sair do modo PC HID (PID 6701) para Xbox GIP Nativo</span>
                        <b>Segure Xbox + Share (3s no cabo)</b>
                      </div>
                      <div>
                        <span>Entrar em Factory HID p/ Pareamento no G7Pair</span>
                        <b>Chave no MEIO + D-Pad Cima + Esquerda ao plugar</b>
                      </div>
                      <div>
                        <span>Modo Bootloader / Recuperação p/ Gravadores Locais</span>
                        <b>Segure Xbox + Menu ao plugar USB-C</b>
                      </div>
                      <div>
                        <span>Trava Anti-Pause de Torneio</span>
                        <b>Segure M + R3 por 1s (3x âmbar = Ligado)</b>
                      </div>
                      <div>
                        <span>Restaurar Perfil Padrão se botões ficarem trocados</span>
                        <b>Segure M + Y (ou clipe 10s no Reset traseiro)</b>
                      </div>
                    </div>
                  </section>
                </>
              )}
            </motion.div>
          </AnimatePresence>
        </section>
      </div>
    </div>
  );
}
