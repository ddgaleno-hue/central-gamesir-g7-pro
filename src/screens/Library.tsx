import {
  ArchiveRestore,
  ArrowUpRight,
  Cpu,
  Download,
  FileArchive,
  FolderCog,
  FolderOpen,
  PackageOpen,
  Palette,
  Save,
  Unlock,
  Zap,
} from "lucide-react";
import { useEffect, useState } from "react";
import { DockLightingStudio } from "../components/DockLightingStudio";
import { GlowCard } from "../components/GlowCard";
import { WizardChannel } from "../components/WizardModal";
import {
  AppView,
  COLOR_THEMES,
  DockBatteryStages,
  DownloadProgressEvent,
  EditionKey,
  onDownloadProgress,
  THEME_AUTO_PALETTES,
} from "../lib/api";
import { getControllerArt } from "../lib/controllerArt";

export function Library({
  view,
  onOpenWizard,
  onDownloadEdition,
  onPickFirmwareDir,
  onPickJlDll,
  onPickNexusDir,
  onLaunchNexusMod,
  onExtractUfwsAny,
  onExtract8k,
  onCreateBackup,
  onRestoreBackup,
  onOpenFolder,
  onOpenLink,
  onSavePrefs,
  onSaveDockStages,
  onApplyDockLiveUsb,
  onPatchUfwPermanent,
  onExportReport,
}: {
  view: AppView;
  onOpenWizard: (ed: EditionKey, chan: WizardChannel) => void;
  onDownloadEdition: (ed: EditionKey) => void;
  onPickFirmwareDir: () => void;
  onPickJlDll: () => void;
  onPickNexusDir: () => void;
  onLaunchNexusMod: () => void;
  onExtractUfwsAny: () => void;
  onExtract8k: () => void;
  onCreateBackup: (label: string) => void;
  onRestoreBackup: (id: string) => void;
  onOpenFolder: (which: "firmware" | "g7pair" | "nexus" | "backups" | "appdata") => void;
  onOpenLink: (url: string) => void;
  onSavePrefs: (edition: string, theme: string, rgb: string) => void;
  onSaveDockStages: (stages: DockBatteryStages) => void;
  onApplyDockLiveUsb: (stages: DockBatteryStages) => void;
  onPatchUfwPermanent: (ufwPath: string, stages: DockBatteryStages) => void;
  onExportReport: () => void;
}) {
  const [dlProg, setDlProg] = useState<DownloadProgressEvent | null>(null);
  const [autoSyncPalette, setAutoSyncPalette] = useState<boolean>(true);

  useEffect(() => {
    const unlisten = onDownloadProgress((ev) => setDlProg(ev));
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, []);

  return (
    <div className="page library-page">
      <div className="page-heading">
        <div>
          <span className="kicker">
            SUITE V7.0 · DOWNLOADER INTEGRADO, COFRE DE BACKUPS, NEXUS MOD &amp; SHA-256
          </span>
          <h1>
            Biblioteca da Família <span className="sunset shifting">GameSir G7 Pro</span>
          </h1>
          <p>
            Baixe pacotes oficiais com verificação SHA-256 automática, restaure backups do Cofre e
            aplique paletas da comunidade na Doca de Carregamento.
          </p>
        </div>

        <div className="flex items-center gap-2.5">
          <button className="secondary-button" onClick={onPickFirmwareDir}>
            <FolderCog size={15} /> Pasta Firmware
          </button>
          <button className="secondary-button" onClick={() => onOpenFolder("firmware")}>
            <FolderOpen size={15} /> Abrir Pasta
          </button>
        </div>
      </div>

      {/* Live Official Downloader Progress Bar */}
      {dlProg && (
        <div className="settings-card glass-card" style={{ marginBottom: 18, padding: "14px 18px" }}>
          <div className="flex items-center justify-between text-[12px]">
            <span style={{ color: dlProg.error ? "var(--error)" : "#f2e8ee" }}>
              <b>[{dlProg.edition}]</b> {dlProg.message}
            </span>
            <b>{dlProg.percent}%</b>
          </div>
          <div className="launch-track" style={{ marginTop: 8 }}>
            <span className="launch-fill" style={{ width: `${dlProg.percent}%` }} />
          </div>
        </div>
      )}

      <div className="editions-grid">
        {view.profiles.map((prof) => {
          const inv = view.inventory.find((i) => i.model === prof.key);
          const rxReady = inv?.receiverReady ?? false;
          const txReady = inv?.controllerReady ?? false;
          const hasZip = inv?.archivePresent ?? false;
          const ufwMatches = view.nativeEngine.ufwCatalog.filter(
            (u) => u.editionHint === prof.key,
          ).length;
          const defaultChan: WizardChannel =
            prof.key === "G7Pro8K"
              ? "local"
              : view.unlockedNexus.present
                ? "nexusmod"
                : ufwMatches > 0 && view.nativeEngine.jlDllPresent
                  ? "native"
                  : "local";
          const artSrc = getControllerArt(prof.key, view.config.selectedTheme);

          return (
            <GlowCard key={prof.key} className="shelf-item" beam>
              <div className="edition-card-inner">
                <div
                  className={`edition-card-art art-canvas theme-${prof.key}`}
                  onClick={() => onOpenWizard(prof.key, defaultChan)}
                >
                  <img
                    className="controller-shelf-photo"
                    src={artSrc}
                    alt={prof.name}
                    draggable={false}
                  />
                  <span className="art-badge-sub">{prof.shortTag}</span>
                  <span className="art-ver-chip">{prof.versionBadge}</span>
                </div>

                <div className="edition-card-info">
                  <div className="shelf-title" style={{ flex: 0, marginBottom: 6 }}>
                    <h3 style={{ fontSize: 17 }} title={prof.name}>
                      {prof.name}
                    </h3>
                    <p title={prof.crossFlashInfo}>{prof.crossFlashInfo}</p>
                  </div>

                  <div className="shelf-rule" />

                  <ul className="shelf-facts">
                    {prof.key !== "G7Pro8K" ? (
                      <li>
                        <i className={rxReady || ufwMatches > 0 ? "ok" : "warn"} />
                        <span>Receptor ({prof.receiverVersion})</span>
                        <b className={rxReady || ufwMatches > 0 ? "ok" : "warn"}>
                          {rxReady
                            ? "Exe Verificado"
                            : ufwMatches > 0
                              ? `${ufwMatches} .UFW Pronto(s)`
                              : "Ausente na pasta"}
                        </b>
                      </li>
                    ) : (
                      <li>
                        <i className="ok" />
                        <span>Atualizador Regular</span>
                        <b className="ok">GameSir Connect (8KHz)</b>
                      </li>
                    )}
                    <li>
                      <i className={txReady || ufwMatches > 0 ? "ok" : "warn"} />
                      <span>Controle ({prof.controllerVersion})</span>
                      <b className={txReady || ufwMatches > 0 ? "ok" : "warn"}>
                        {txReady
                          ? "Exe Verificado"
                          : ufwMatches > 0
                            ? "Container .UFW Pronto"
                            : hasZip && prof.key === "G7Pro8K"
                              ? "ZIP pronto p/ extrair"
                              : "Ausente na pasta"}
                      </b>
                    </li>
                  </ul>

                  <div className="edition-card-actions">
                    <button
                      className="mini-btn primary"
                      onClick={() => onOpenWizard(prof.key, defaultChan)}
                    >
                      <Zap size={13} /> Assistente
                    </button>

                    {!txReady && (
                      <button
                        className="mini-btn"
                        title="Baixa o pacote oficial, verifica SHA-256 e auto-extrai na pasta Firmware"
                        onClick={() => onDownloadEdition(prof.key)}
                      >
                        <Download size={12} /> Baixar Oficial
                      </button>
                    )}

                    {prof.key !== "G7Pro8K" && (
                      <button
                        className="mini-btn"
                        onClick={() => onOpenWizard(prof.key, "nexusmod")}
                      >
                        <Unlock size={12} /> Nexus Mod
                      </button>
                    )}

                    {prof.key === "G7Pro8K" && !txReady && hasZip && (
                      <button className="mini-btn" onClick={onExtract8k}>
                        <FileArchive size={13} /> Extrair ZIP 8K
                      </button>
                    )}

                    <button className="mini-btn" onClick={() => onOpenLink(prof.packageUrl)}>
                      Drive <ArrowUpRight size={12} />
                    </button>
                  </div>
                </div>
              </div>
            </GlowCard>
          );
        })}
      </div>

      {/* Estúdio Completo de Iluminação da Doca por Bateria */}
      <section className="settings-card glass-card" style={{ marginTop: 26 }}>
        <h3>Iluminação da Doca (0–100%) · Códigos G7DOCK, Patcher .UFW &amp; USB/GIP</h3>
        <p className="card-description">
          Gere ou importe códigos curtos da comunidade (<code>G7DOCK:...</code>), sincronize as
          barras com o tema da sua carcaça e grave permanentemente no <code>.UFW</code> ou via
          cabo USB/GIP.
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

      {/* Cofre Automático de Backups (Stage 1 v6.3) */}
      <section className="settings-card glass-card" style={{ marginTop: 18 }}>
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h3>Cofre Automático de Backups (Pontos de Restauração Pré-Flash)</h3>
            <p className="card-description" style={{ marginBottom: 8 }}>
              Antes de qualquer gravação ou injeção no <code>.UFW</code>, um snapshot é salvo em{" "}
              <code>%LOCALAPPDATA%\CentralG7Pro\Backups</code>.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <button
              className="secondary-button"
              onClick={() => onCreateBackup(`Backup Manual (${view.config.selectedEdition})`)}
            >
              <Save size={14} /> Criar Ponto Agora
            </button>
            <button className="secondary-button" onClick={() => onOpenFolder("backups")}>
              <FolderOpen size={14} /> Abrir Cofre
            </button>
          </div>
        </div>

        {view.backups.length === 0 ? (
          <p className="muted">
            Nenhum backup salvo ainda. O primeiro ponto será criado automaticamente antes do seu
            próximo flash ou ao clicar em &ldquo;Criar Ponto Agora&rdquo;.
          </p>
        ) : (
          <div className="vault-list">
            {view.backups.slice(0, 5).map((b) => {
              const dt = new Date(b.createdUnix * 1000).toLocaleString("pt-BR");
              return (
                <div key={b.id} className="vault-item">
                  <div>
                    <strong>{b.label}</strong>
                    <small>
                      {dt} · {b.detectedEdition} (PID {b.detectedPid})
                      {b.sourceUfwName ? ` · UFW: ${b.sourceUfwName}` : ""}
                    </small>
                  </div>
                  <button
                    className="mini-btn"
                    onClick={() => onRestoreBackup(b.id)}
                  >
                    <ArchiveRestore size={13} /> Restaurar
                  </button>
                </div>
              );
            })}
          </div>
        )}
      </section>

      <div className="library-grid" style={{ gridTemplateColumns: "repeat(2, minmax(0, 1fr))" }}>
        <section className="library-tile">
          <Unlock size={19} />
          <h3>GameSir Nexus Modificado (Liberar Atualização)</h3>
          <p>
            Registra em Modo Desenvolvedor e abre a versão portátil desbloqueada do GameSir Nexus
            (pasta <code>app</code> / 2.5.24) para liberar o botão Update sem o bloqueio da Store.
          </p>
          <small title={view.unlockedNexus.directory ?? "Pasta não vinculada"}>
            {view.unlockedNexus.present
              ? `✓ Pronto (${view.unlockedNexus.identityName ?? "Nexus"} v${
                  view.unlockedNexus.version ?? "2.5.24"
                })`
              : "Selecione a pasta 'app' ou 'NexusBridge' (contendo AppxManifest.xml)"}
          </small>
          <div className="library-tile-actions">
            <button className="primary-button" onClick={onLaunchNexusMod}>
              <Unlock size={15} /> Abrir Nexus Desbloqueado
            </button>
            <button className="secondary-button" onClick={onPickNexusDir}>
              <FolderCog size={15} /> Vincular Pasta
            </button>
          </div>
        </section>

        <section className="library-tile">
          <Cpu size={19} />
          <h3>Motor Nativo JieLi (JL_Upgrade_Gip.dll)</h3>
          <p>
            Comunicação direta em Rust com containers oficiais JLUFW (.ufw), leitura automática de
            CRC/VID/PID e barra de progresso integrada — zero dependência externa.
          </p>
          <small title={view.nativeEngine.jlDllPath ?? "Não vinculada"}>
            {view.nativeEngine.jlDllPresent
              ? `✓ Ativa (${view.nativeEngine.jlDllPath})`
              : "Copie JL_Upgrade_Gip.dll para a pasta Firmware ou localize abaixo"}
          </small>
          <div className="library-tile-actions">
            <button className="secondary-button" onClick={onPickJlDll}>
              <FolderCog size={15} />{" "}
              {view.nativeEngine.jlDllPresent ? "Alterar DLL" : "Localizar JL_Upgrade_Gip.dll"}
            </button>
          </div>
        </section>

        <section className="library-tile">
          <PackageOpen size={19} />
          <h3>Extrator Universal → .UFW Oficiais</h3>
          <p>
            Extrai automaticamente em Rust puro todos os pacotes JLUFW (.ufw) de qualquer instalador
            .msix/.appx ou biblioteca oficial HJC.GameSir.Nexus2_0.dll para{" "}
            <code>Firmware\UFW_Oficiais</code>.
          </p>
          <small>{`${view.nativeEngine.ufwCount} arquivo(s) .UFW catalogado(s) atualmente`}</small>
          <div className="library-tile-actions">
            <button className="primary-button" onClick={onExtractUfwsAny}>
              <PackageOpen size={15} /> Extrair .UFW de MSIX / DLL
            </button>
          </div>
        </section>

        <section className="library-tile">
          <Palette size={19} />
          <h3>Carcaça / Tema Visual (18 Cores + Sincronia Auto)</h3>
          <p>
            Escolha a edição visual do seu controle Stock para atualizar as fotos em toda a Central
            e sincronizar automaticamente as 4 cores da Doca com a faceplate.
          </p>
          <select
            className="select-dark"
            style={{ width: "100%", marginBottom: 8 }}
            value={view.config.selectedTheme}
            onChange={(e) => {
              const newTheme = e.target.value;
              onSavePrefs(view.config.selectedEdition, newTheme, view.config.dockRgb);
              if (autoSyncPalette && THEME_AUTO_PALETTES[newTheme]) {
                onSaveDockStages(THEME_AUTO_PALETTES[newTheme]);
              }
            }}
          >
            {COLOR_THEMES.map((t) => (
              <option key={t.value} value={t.value}>
                {t.label}
              </option>
            ))}
          </select>
          <label
            className="flex items-center gap-2 text-[11px] text-white/75"
            style={{ cursor: "pointer", marginBottom: 8 }}
          >
            <input
              type="checkbox"
              checked={autoSyncPalette}
              onChange={(e) => setAutoSyncPalette(e.target.checked)}
            />
            Sugerir/aplicar paleta da Doca ao trocar a carcaça
          </label>
          <div className="library-tile-actions">
            <button className="settings-link-inline" onClick={onExportReport}>
              Exportar Relatório JSON v7.0 <ArrowUpRight size={13} />
            </button>
          </div>
        </section>
      </div>
    </div>
  );
}
