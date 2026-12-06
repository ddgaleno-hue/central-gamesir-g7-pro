import { open } from "@tauri-apps/plugin-dialog";
import {
  BatteryCharging,
  Check,
  ClipboardCopy,
  ClipboardPaste,
  Copy,
  Cpu,
  Palette,
  RotateCcw,
  Sparkles,
  Usb,
} from "lucide-react";
import { useEffect, useState } from "react";
import {
  clampStage2GreenBlue,
  decodeCommunityShareCode,
  DOCK_STAGE_PRESETS,
  DockBatteryStages,
  encodeCommunityShareCode,
  THEME_AUTO_PALETTES,
  UfwImageInfo,
} from "../lib/api";

type StageKey = keyof DockBatteryStages;

const STAGE_META: {
  key: StageKey;
  badge: string;
  title: string;
  barsDesc: string;
  litIndices: number[];
  lockRedZero?: boolean;
  factoryPreview: string;
}[] = [
  {
    key: "s1Low",
    badge: "0% – 25%",
    title: "Bateria Crítica (Estágio 1)",
    barsDesc: "1 barra central acesa",
    litIndices: [2],
    factoryPreview: "#FF3B30",
  },
  {
    key: "s2Mid",
    badge: "26% – 50%",
    title: "Carga Média (Estágio 2)",
    barsDesc: "3 barras centrais · Hardware #00GGBB",
    litIndices: [1, 2, 3],
    lockRedZero: true,
    factoryPreview: "#00C8FF",
  },
  {
    key: "s3High",
    badge: "51% – 75%",
    title: "Carga Alta (Estágio 3)",
    barsDesc: "5 barras em carregamento",
    litIndices: [0, 1, 2, 3, 4],
    factoryPreview: "#FFB347",
  },
  {
    key: "s4Full",
    badge: "76% – 100%",
    title: "Carga Completa (Estágio 4)",
    barsDesc: "5 barras fixas na base",
    litIndices: [0, 1, 2, 3, 4],
    factoryPreview: "#4ADE80",
  },
];

export function DockLightingStudio({
  stages,
  selectedTheme = "standard",
  controllerUfws = [],
  compact = false,
  onSaveStages,
  onApplyLiveUsb,
  onPatchUfwPermanent,
  onImportThemeAndStages,
}: {
  stages: DockBatteryStages;
  selectedTheme?: string;
  controllerUfws?: UfwImageInfo[];
  compact?: boolean;
  onSaveStages: (next: DockBatteryStages) => void;
  onApplyLiveUsb?: (next: DockBatteryStages) => void;
  onPatchUfwPermanent?: (ufwPath: string, next: DockBatteryStages) => void;
  onImportThemeAndStages?: (theme: string | undefined, next: DockBatteryStages) => void;
}) {
  const [draft, setDraft] = useState<DockBatteryStages>(stages);
  const [previewIdx, setPreviewIdx] = useState<number>(3);
  const [selectedBaseUfw, setSelectedBaseUfw] = useState<string>("");
  const [shareInput, setShareInput] = useState<string>("");
  const [shareStatus, setShareStatus] = useState<string>("");

  useEffect(() => {
    setDraft(stages);
  }, [stages]);

  useEffect(() => {
    const cleanCtrl = controllerUfws.filter(
      (u) => u.role === "Controller" && !u.fileName.includes("_DockRGB"),
    );
    if (cleanCtrl.length > 0 && !selectedBaseUfw) {
      setSelectedBaseUfw(cleanCtrl[0].fullPath);
    }
  }, [controllerUfws, selectedBaseUfw]);

  const activeMeta = STAGE_META[previewIdx];
  const rawVal = draft[activeMeta.key];
  const effectivePreviewColor =
    rawVal === "ORIGINAL" ? activeMeta.factoryPreview : rawVal;

  const updateStage = (key: StageKey, value: string, lockRed?: boolean) => {
    const formatted =
      value === "ORIGINAL"
        ? "ORIGINAL"
        : lockRed
          ? clampStage2GreenBlue(value)
          : value.toUpperCase();
    setDraft((prev) => ({ ...prev, [key]: formatted }));
  };

  const unifyAllFromFull = () => {
    const baseColor = draft.s4Full === "ORIGINAL" ? "#00E5FF" : draft.s4Full;
    const next: DockBatteryStages = {
      s1Low: baseColor,
      s2Mid: clampStage2GreenBlue(baseColor),
      s3High: baseColor,
      s4Full: baseColor,
    };
    setDraft(next);
    onSaveStages(next);
  };

  const syncFromFaceplateTheme = () => {
    const matched = THEME_AUTO_PALETTES[selectedTheme] ?? THEME_AUTO_PALETTES.standard;
    setDraft(matched);
    onSaveStages(matched);
    setShareStatus(`✓ Paleta sincronizada com a faceplate '${selectedTheme}'!`);
  };

  const handleCopyShareCode = async () => {
    const code = encodeCommunityShareCode(draft, selectedTheme);
    setShareInput(code);
    try {
      await navigator.clipboard.writeText(code);
      setShareStatus("✓ Código G7DOCK copiado para a área de transferência!");
    } catch {
      setShareStatus(`Código gerado: ${code}`);
    }
  };

  const handleImportShareCode = () => {
    const parsed = decodeCommunityShareCode(shareInput);
    if (!parsed) {
      setShareStatus("⚠ Formato inválido! Use ex: G7DOCK:FF3B30-00D4FF-FFB347-4ADE80:rulong");
      return;
    }
    setDraft(parsed.stages);
    if (onImportThemeAndStages) {
      onImportThemeAndStages(parsed.theme, parsed.stages);
    } else {
      onSaveStages(parsed.stages);
    }
    setShareStatus("✓ Código da comunidade importado e aplicado!");
  };

  const handleTriggerPermanentPatch = async () => {
    if (!onPatchUfwPermanent) return;
    let targetPath = selectedBaseUfw;
    if (!targetPath) {
      const picked = await open({
        multiple: false,
        filters: [{ name: "Container JieLi UFW do Controle", extensions: ["ufw"] }],
        title:
          "Selecione um arquivo .UFW de Controle (Stock 2.51, Wuchang 5.42 ou ZZZ 6.37) para injetar as cores da doca",
      });
      if (typeof picked !== "string") return;
      targetPath = picked;
      setSelectedBaseUfw(picked);
    }
    onPatchUfwPermanent(targetPath, draft);
  };

  const ctrlList = controllerUfws.filter(
    (u) => u.role === "Controller" && !u.fileName.includes("_DockRGB"),
  );

  return (
    <div className={`dock-studio ${compact ? "is-compact" : ""}`}>
      {/* Visual 5-Bar GameSir G7 Pro Charging Dock Simulator */}
      <div className="dock-visualizer">
        <div className="dock-vis-header">
          <span className="dock-vis-kicker">
            <BatteryCharging size={14} /> SIMULADOR AO VIVO DA DOCA · {activeMeta.badge}
          </span>
          <span className="dock-vis-sub">
            {rawVal === "ORIGINAL" ? `Fábrica (${effectivePreviewColor})` : rawVal} ·{" "}
            {activeMeta.barsDesc}
          </span>
        </div>

        <div
          className="dock-pedestal"
          style={
            {
              "--dock-glow": effectivePreviewColor,
            } as React.CSSProperties
          }
        >
          <div className="dock-bars-row">
            {[0, 1, 2, 3, 4].map((barIdx) => {
              const isLit = activeMeta.litIndices.includes(barIdx);
              return (
                <span
                  key={barIdx}
                  className={`dock-led-bar ${isLit ? "lit" : ""}`}
                  style={
                    isLit
                      ? {
                          background: effectivePreviewColor,
                          boxShadow: `0 0 14px ${effectivePreviewColor}, 0 0 28px ${effectivePreviewColor}88`,
                        }
                      : undefined
                  }
                />
              );
            })}
          </div>
          <div className="dock-pedestal-base">GAMESIR G7 PRO CHARGING DOCK</div>
        </div>

        <div className="dock-preset-pills">
          <button
            type="button"
            className="dock-preset-chip highlight"
            onClick={syncFromFaceplateTheme}
            title="Aplica automaticamente uma paleta de 4 níveis combinando com a cor da carcaça escolhida"
          >
            <Palette size={11} /> Sincronizar c/ Carcaça ({selectedTheme})
          </button>
          {DOCK_STAGE_PRESETS.map((pr) => (
            <button
              key={pr.name}
              type="button"
              className="dock-preset-chip"
              onClick={() => {
                setDraft(pr.stages);
                onSaveStages(pr.stages);
              }}
            >
              <Sparkles size={11} /> {pr.name}
            </button>
          ))}
        </div>
      </div>

      {/* 4 Battery Level Cards */}
      <div className="dock-stages-grid">
        {STAGE_META.map((st, idx) => {
          const val = draft[st.key];
          const isOrig = val === "ORIGINAL";
          const pickerVal = isOrig ? st.factoryPreview : val;

          return (
            <div
              key={st.key}
              className={`dock-stage-card ${previewIdx === idx ? "active" : ""}`}
              onMouseEnter={() => setPreviewIdx(idx)}
              onClick={() => setPreviewIdx(idx)}
            >
              <div className="dock-stage-top">
                <span className="dock-stage-pct">{st.badge}</span>
                {st.lockRedZero && (
                  <span
                    className="dock-hw-lock"
                    title="O hardware físico da doca no estágio 26–50% aceita apenas canais Verde + Azul (R=00)"
                  >
                    #00GGBB
                  </span>
                )}
              </div>

              <strong className="dock-stage-title">{st.title}</strong>
              <small className="dock-stage-desc">{st.barsDesc}</small>

              <div className="dock-stage-controls">
                <label className="dock-color-well" title="Clique para escolher a cor deste nível">
                  <input
                    type="color"
                    value={pickerVal}
                    onChange={(e) => updateStage(st.key, e.target.value, st.lockRedZero)}
                  />
                  <span
                    className="dock-color-preview"
                    style={{ background: pickerVal }}
                  />
                  <code>{isOrig ? "ORIGINAL" : val}</code>
                </label>

                <button
                  type="button"
                  className={`mini-btn ${isOrig ? "active-orig" : ""}`}
                  title="Restaurar este nível para a cor original de fábrica"
                  onClick={(e) => {
                    e.stopPropagation();
                    updateStage(
                      st.key,
                      isOrig ? st.factoryPreview : "ORIGINAL",
                      st.lockRedZero,
                    );
                  }}
                >
                  <RotateCcw size={12} /> {isOrig ? "Fábrica" : "Original"}
                </button>
              </div>
            </div>
          );
        })}
      </div>

      {/* Community Share Code Bar (Stage 1 v6.3) */}
      <div className="share-code-bar">
        <div className="flex flex-wrap items-center gap-2" style={{ width: "100%" }}>
          <input
            type="text"
            className="input-dark"
            style={{ flex: 1, minWidth: 240, fontFamily: "monospace", fontSize: 11 }}
            placeholder="Cole um código da comunidade (ex: G7DOCK:FF3B30-00D4FF-FFB347-4ADE80:rulong)"
            value={shareInput}
            onChange={(e) => setShareInput(e.target.value)}
          />
          <button type="button" className="mini-btn" onClick={() => void handleCopyShareCode()}>
            <ClipboardCopy size={13} /> Gerar &amp; Copiar Código
          </button>
          <button type="button" className="mini-btn primary" onClick={handleImportShareCode}>
            <ClipboardPaste size={13} /> Importar Código
          </button>
        </div>
        {shareStatus && (
          <small className="muted" style={{ fontSize: 10.5 }}>
            {shareStatus}
          </small>
        )}
      </div>

      {/* Dual Hardware Application Box: Option A (.UFW Permanent) + Option B (Live USB/GIP) */}
      {(onApplyLiveUsb || onPatchUfwPermanent) && (
        <div className="dock-apply-modes">
          <div className="dock-mode-card">
            <div>
              <span className="kicker">MODO 1 · PERMANENTE NO CONTROLE E NO XBOX</span>
              <strong>Patcher Nativo .UFW (Backup Automático + CRC16 JieLi)</strong>
              <p>
                Cria ponto de restauração automático no Cofre, injeta as 4 cores no container{" "}
                <code>.UFW</code> e salva em <code>Firmware\UFW_Custom\*_DockRGB.ufw</code>.
              </p>
            </div>
            <div className="flex flex-wrap items-center gap-2" style={{ marginTop: 8 }}>
              {ctrlList.length > 0 && (
                <select
                  className="select-dark"
                  style={{ flex: 1, minWidth: 200 }}
                  value={selectedBaseUfw}
                  onChange={(e) => setSelectedBaseUfw(e.target.value)}
                >
                  {ctrlList.map((u) => (
                    <option key={u.fullPath} value={u.fullPath}>
                      {u.fileName} {u.versionHint ? `(v${u.versionHint})` : ""}
                    </option>
                  ))}
                </select>
              )}
              {onPatchUfwPermanent && (
                <button
                  type="button"
                  className="primary-button"
                  onClick={() => void handleTriggerPermanentPatch()}
                >
                  <Cpu size={14} /> Gerar .UFW Permanente
                </button>
              )}
            </div>
          </div>

          <div className="dock-mode-card">
            <div>
              <span className="kicker">MODO 2 · TEMPO REAL NO PC (SEM REGRAVAR FIRMWARE)</span>
              <strong>Pacote Direto via Cabo USB / HID / GIP</strong>
              <p>
                Envia o quadro de iluminação de 64 bytes (Report <code>0xA5</code>) direto para as
                interfaces USB <code>VID_3537</code> do controle conectado.
              </p>
            </div>
            <div
              className="flex flex-wrap items-center gap-2"
              style={{ marginTop: "auto", paddingTop: 8 }}
            >
              {onApplyLiveUsb && (
                <button
                  type="button"
                  className="secondary-button"
                  onClick={() => onApplyLiveUsb(draft)}
                >
                  <Usb size={14} /> Enviar Pacote USB/GIP Agora
                </button>
              )}
            </div>
          </div>
        </div>
      )}

      <div className="dock-studio-footer">
        <span className="muted" style={{ fontSize: 11 }}>
          * No estágio <b>26%–50%</b>, o canal Vermelho é travado automaticamente em{" "}
          <code>00</code> conforme especificação elétrica da doca GameSir.
        </span>

        <div className="flex flex-wrap items-center gap-2.5">
          <button type="button" className="secondary-button" onClick={unifyAllFromFull}>
            <Copy size={14} /> Replicar Cor Cheia (0–100%)
          </button>
          <button
            type="button"
            className="secondary-button"
            onClick={() => onSaveStages(draft)}
          >
            <Check size={15} /> Salvar Perfil JSON
          </button>
        </div>
      </div>
    </div>
  );
}
