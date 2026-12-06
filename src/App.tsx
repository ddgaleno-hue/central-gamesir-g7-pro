import { open } from "@tauri-apps/plugin-dialog";
import { AlertTriangle, X } from "lucide-react";
import { AnimatePresence, motion, MotionConfig } from "motion/react";
import { useCallback, useEffect, useRef, useState } from "react";
import { Backdrop } from "./components/Backdrop";
import { ButtonEffects } from "./components/ButtonEffects";
import { Screen, SideRail } from "./components/SideRail";
import { TitleBar } from "./components/TitleBar";
import { WizardChannel, WizardModal } from "./components/WizardModal";
import {
  api,
  AppView,
  DockBatteryStages,
  EditionKey,
  GamepadSnapshot,
  onDownloadProgress,
  onGameProfileActivated,
  PollingBenchmarkResult,
} from "./lib/api";
import { Library } from "./screens/Library";
import { Play } from "./screens/Play";
import { Settings, StudioTab } from "./screens/Settings";

const EMPTY_PAD: GamepadSnapshot = {
  connected: false,
  slot: 99,
  packet: 0,
  buttonsMask: 0,
  pressedButtons: [],
  leftTrigger: 0,
  rightTrigger: 0,
  thumbLx: 0,
  thumbLy: 0,
  thumbRx: 0,
  thumbRy: 0,
};

const SCREENS_ORDER: Screen[] = ["play", "library", "settings"];

export default function App() {
  const [view, setView] = useState<AppView | null>(null);
  const [screen, setScreen] = useState<Screen>("play");
  const [studioTab, setStudioTab] = useState<StudioTab>("tester");
  const [edition, setEdition] = useState<EditionKey>("Wuchang");
  const [gamepad, setGamepad] = useState<GamepadSnapshot>(EMPTY_PAD);
  const [recoilActive, setRecoilActive] = useState(false);
  const [wizard, setWizard] = useState<{ edition: EditionKey; channel: WizardChannel } | null>(
    null,
  );
  const [hideBanner, setHideBanner] = useState(false);
  const [notice, setNotice] = useState("");
  const prevNavMaskRef = useRef(0);

  const notify = useCallback((msg: string) => {
    setNotice(msg);
  }, []);

  const refresh = useCallback(async () => {
    try {
      const st = await api.getState();
      setView(st);
      if (["Wuchang", "ZZZ", "Stock", "G7Pro8K"].includes(st.config.selectedEdition)) {
        setEdition(st.config.selectedEdition as EditionKey);
      }
    } catch (e) {
      notify(String(e));
    }
  }, [notify]);

  useEffect(() => {
    void refresh();
    const stateTimer = window.setInterval(() => {
      void api.getState().then(setView).catch(() => {});
    }, 4500);

    const unGame = onGameProfileActivated((ev) => {
      notify(`🎮 Jogo detectado: ${ev.gameLabel} → ${ev.profileSlot} + LED Doca aplicado!`);
      void refresh();
    });

    const unDl = onDownloadProgress((ev) => {
      if (ev.done) {
        notify(ev.message);
        void refresh();
      }
    });

    const blockContext = (e: MouseEvent) => e.preventDefault();
    document.addEventListener("contextmenu", blockContext, true);

    return () => {
      window.clearInterval(stateTimer);
      void unGame.then((fn) => fn());
      void unDl.then((fn) => fn());
      document.removeEventListener("contextmenu", blockContext, true);
    };
  }, [refresh, notify]);

  useEffect(() => {
    const fast = (screen === "settings" && studioTab === "tester") || Boolean(wizard);
    const intervalMs = fast ? 16 : 180;
    const id = window.setInterval(() => {
      void api
        .pollGamepad()
        .then(([snap, rec]) => {
          setGamepad(snap);
          setRecoilActive(rec);
        })
        .catch(() => {});
    }, intervalMs);
    return () => window.clearInterval(id);
  }, [screen, studioTab, wizard]);

  // Stage 3 (v6.5) — Couch-Friendly Gamepad UI Navigation (LB / RB switches top-level screens when not in Lab Tester)
  useEffect(() => {
    const mask = gamepad.buttonsMask;
    const prev = prevNavMaskRef.current;
    prevNavMaskRef.current = mask;

    if (!gamepad.connected || !view?.config.gamepadNavEnabled || wizard) return;
    if (screen === "settings" && studioTab === "tester") return;

    const justPressed = mask & ~prev;
    // LB = 0x0100, RB = 0x0200
    if ((justPressed & 0x0100) !== 0) {
      setScreen((cur) => {
        const idx = SCREENS_ORDER.indexOf(cur);
        return SCREENS_ORDER[(idx + SCREENS_ORDER.length - 1) % SCREENS_ORDER.length];
      });
    } else if ((justPressed & 0x0200) !== 0) {
      setScreen((cur) => {
        const idx = SCREENS_ORDER.indexOf(cur);
        return SCREENS_ORDER[(idx + 1) % SCREENS_ORDER.length];
      });
    }
  }, [gamepad.buttonsMask, gamepad.connected, view?.config.gamepadNavEnabled, wizard, screen, studioTab]);

  useEffect(() => {
    if (!notice) return;
    const t = window.setTimeout(() => setNotice(""), 5000);
    return () => window.clearTimeout(t);
  }, [notice]);

  const handleSelectEdition = (ed: EditionKey) => {
    setEdition(ed);
    if (view) {
      void api
        .savePrefs(ed, view.config.selectedTheme, view.config.dockRgb)
        .then(setView)
        .catch(() => {});
    }
  };

  const handlePickFirmwareDir = async () => {
    const dir = await open({
      directory: true,
      title: "Selecione a pasta Firmware (contendo Stock, Wuchang, ZZZ, 8K e .UFW)",
    });
    if (typeof dir !== "string") return;
    try {
      const updated = await api.setFirmwareDir(dir);
      setView(updated);
      notify(`Pasta Firmware definida: ${updated.config.firmwareDir}`);
    } catch (e) {
      notify(String(e));
    }
  };

  const handlePickJlDll = async () => {
    const file = await open({
      multiple: false,
      filters: [{ name: "Motor JieLi GIP", extensions: ["dll"] }],
      title: "Selecione a biblioteca oficial JL_Upgrade_Gip.dll",
    });
    if (typeof file !== "string") return;
    try {
      const updated = await api.setJlDllPath(file);
      setView(updated);
      notify("✓ Biblioteca JL_Upgrade_Gip.dll vinculada ao Motor Nativo!");
    } catch (e) {
      notify(String(e));
    }
  };

  const handlePickNexusDir = async () => {
    const dir = await open({
      directory: true,
      title:
        "Selecione a pasta do GameSir Nexus Modificado/Portátil (ex: pasta 'app' contendo AppxManifest.xml)",
    });
    if (typeof dir !== "string") return;
    try {
      const [updated, msg] = await api.setNexusAppDir(dir);
      setView(updated);
      notify(msg);
    } catch (e) {
      notify(String(e));
    }
  };

  const handleLaunchNexusMod = async () => {
    if (!view?.unlockedNexus.present) {
      await handlePickNexusDir();
      return;
    }
    try {
      const msg = await api.launchUnlockedNexus();
      notify(msg);
    } catch (e) {
      notify(String(e));
    }
  };

  const handlePickG7pairDir = async () => {
    const dir = await open({
      directory: true,
      title: "Selecione a pasta g7pair (contendo G7Pair.exe e prepare-dongle.ps1)",
    });
    if (typeof dir !== "string") return;
    try {
      const updated = await api.setG7pairDir(dir);
      setView(updated);
      notify(`✓ Pasta G7Pair vinculada (${updated.g7pair.version ?? updated.g7pair.status})`);
    } catch (e) {
      notify(String(e));
    }
  };

  const handleExtractUfwsAny = async () => {
    const file = await open({
      multiple: false,
      filters: [
        {
          name: "Pacote Oficial GameSir (.MSIX / .APPX / .DLL / .EXE)",
          extensions: ["msix", "appx", "dll", "exe", "zip"],
        },
      ],
      title:
        "Selecione um pacote .MSIX ou HJC.GameSir.Nexus2_0.dll para extrair os containers .UFW oficiais",
    });
    if (typeof file !== "string") return;
    try {
      const [updated, msg] = await api.extractUfwsFromSource(file);
      setView(updated);
      notify(msg);
    } catch (e) {
      notify(String(e));
    }
  };

  const handleSaveDockStages = async (stages: DockBatteryStages) => {
    try {
      const [updated, msg] = await api.saveDockStages(stages);
      setView(updated);
      notify(msg);
    } catch (e) {
      notify(String(e));
    }
  };

  const handleApplyDockLiveUsb = async (stages: DockBatteryStages) => {
    try {
      const [updated, msg] = await api.applyDockLiveGip(stages);
      setView(updated);
      notify(msg);
    } catch (e) {
      notify(String(e));
    }
  };

  const handlePatchUfwPermanent = async (
    ufwPath: string,
    stages: DockBatteryStages,
  ): Promise<string | null> => {
    try {
      const [updated, outFile, msg] = await api.patchUfwDockColors(ufwPath, stages);
      setView(updated);
      notify(msg);
      return outFile;
    } catch (e) {
      notify(String(e));
      return null;
    }
  };

  const handleCloseConflicts = async () => {
    try {
      const [updated, msg] = await api.closeConflictsSafe();
      setView(updated);
      notify(msg);
    } catch (e) {
      notify(String(e));
    }
  };

  const handleBenchmarkPolling = async (): Promise<PollingBenchmarkResult | null> => {
    try {
      const res = await api.benchmarkPollingRate(1800);
      notify(`✓ Polling Rate aferido: ${res.avgHz} Hz (${res.ratingTier})`);
      return res;
    } catch (e) {
      notify(String(e));
      return null;
    }
  };

  const handleVerifyHash = async (expected: string) => {
    const file = await open({
      multiple: false,
      title: "Selecione o arquivo para calcular o SHA-256",
    });
    if (typeof file !== "string") return;
    try {
      const [hash, verdict] = await api.verifyFileHash(file, expected);
      notify(`SHA-256: ${hash.slice(0, 16)}... (${verdict})`);
    } catch (e) {
      notify(String(e));
    }
  };

  const handleExportReport = async () => {
    const dir = await open({
      directory: true,
      title: "Escolha onde salvar o Relatório de Diagnóstico JSON v7.0",
    });
    if (typeof dir !== "string") return;
    try {
      notify(await api.exportReport(dir));
    } catch (e) {
      notify(String(e));
    }
  };

  const showDevWarn =
    Boolean(view && !view.developerMode && view.unlockedNexus.present) && !hideBanner;

  return (
    <MotionConfig reducedMotion="never">
      <div className="relative flex h-screen select-none flex-col overflow-hidden text-[var(--fg)]">
        <Backdrop />
        <ButtonEffects />
        <TitleBar
          devices={view?.devices ?? []}
          gamepadActive={gamepad.connected}
          activeGame={view?.activeGame}
          minimizeToTray={view?.config.minimizeToTray}
          onHideToTray={() => {
            void api
              .hideToTray()
              .catch((e) => notify(String(e)));
          }}
          onRefresh={() => {
            void refresh();
            notify("Estado USB, edição conectada e catálogo .UFW atualizados");
          }}
        />

        <div className="relative z-10 flex min-h-0 flex-1">
          <SideRail screen={screen} navigate={setScreen} version={view?.appVersion} />

          <main className="relative flex-1 overflow-hidden">
            <AnimatePresence>
              {showDevWarn && (
                <motion.div
                  className="update-bar"
                  initial={{ opacity: 0, y: -12 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{ opacity: 0, y: -12 }}
                >
                  <span className="update-dot" />
                  <div className="update-text">
                    <strong>Modo de Desenvolvedor do Windows desativado</strong>
                    <span>
                      Ative uma única vez para abrir o GameSir Nexus Modificado e liberar o botão
                      Update.
                    </span>
                  </div>
                  <button
                    className="update-go"
                    onClick={() =>
                      void api.openSystemLink("devmode").catch((e) => notify(String(e)))
                    }
                  >
                    <AlertTriangle size={14} /> Ativar
                  </button>
                  <button
                    className="update-close"
                    aria-label="Ocultar aviso"
                    onClick={() => setHideBanner(true)}
                  >
                    <X size={14} />
                  </button>
                </motion.div>
              )}
            </AnimatePresence>

            <AnimatePresence mode="wait">
              <motion.div
                key={screen}
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                exit={{ opacity: 0 }}
                transition={{ duration: 0.22, ease: "easeInOut" }}
                className="screen-stage"
              >
                {view &&
                  (screen === "play" ? (
                    <Play
                      view={view}
                      edition={edition}
                      onSelectEdition={handleSelectEdition}
                      onOpenWizard={(ed, ch) => setWizard({ edition: ed, channel: ch })}
                      onLaunchNexusMod={() => void handleLaunchNexusMod()}
                      onGoLibrary={() => setScreen("library")}
                      onGoUsb={() => {
                        setStudioTab("usb");
                        setScreen("settings");
                      }}
                      onGoDockStudio={() => {
                        setStudioTab("dock");
                        setScreen("settings");
                      }}
                    />
                  ) : screen === "library" ? (
                    <Library
                      view={view}
                      onOpenWizard={(ed, ch) => {
                        handleSelectEdition(ed);
                        setWizard({ edition: ed, channel: ch });
                      }}
                      onDownloadEdition={(ed) =>
                        void api
                          .downloadOfficialPackage(ed)
                          .then(notify)
                          .catch((e) => notify(String(e)))
                      }
                      onPickFirmwareDir={() => void handlePickFirmwareDir()}
                      onPickJlDll={() => void handlePickJlDll()}
                      onPickNexusDir={() => void handlePickNexusDir()}
                      onLaunchNexusMod={() => void handleLaunchNexusMod()}
                      onExtractUfwsAny={() => void handleExtractUfwsAny()}
                      onExtract8k={() =>
                        void api
                          .extract8kZip()
                          .then((m) => {
                            notify(m);
                            void refresh();
                          })
                          .catch((e) => notify(String(e)))
                      }
                      onCreateBackup={(lbl) =>
                        void api
                          .createManualBackup(lbl)
                          .then(([v, m]) => {
                            setView(v);
                            notify(m);
                          })
                          .catch((e) => notify(String(e)))
                      }
                      onRestoreBackup={(id) =>
                        void api
                          .restoreBackupSnapshot(id)
                          .then(([v, m]) => {
                            setView(v);
                            notify(m);
                          })
                          .catch((e) => notify(String(e)))
                      }
                      onOpenFolder={(w) =>
                        void api.openFolder(w).catch((e) => notify(String(e)))
                      }
                      onOpenLink={(u) =>
                        void api.openSystemLink(u).catch((e) => notify(String(e)))
                      }
                      onSavePrefs={(ed, th, rgb) =>
                        void api
                          .savePrefs(ed, th, rgb)
                          .then((v) => {
                            setView(v);
                            notify("Tema visual atualizado!");
                          })
                          .catch((e) => notify(String(e)))
                      }
                      onSaveDockStages={(st) => void handleSaveDockStages(st)}
                      onApplyDockLiveUsb={(st) => void handleApplyDockLiveUsb(st)}
                      onPatchUfwPermanent={(ufwPath, st) =>
                        void handlePatchUfwPermanent(ufwPath, st)
                      }
                      onExportReport={() => void handleExportReport()}
                    />
                  ) : (
                    <Settings
                      view={view}
                      activeTab={studioTab}
                      onChangeTab={setStudioTab}
                      gamepad={gamepad}
                      recoilActive={recoilActive}
                      onToggleRecoil={() =>
                        void api
                          .toggleRecoilTest()
                          .then((on) => {
                            setRecoilActive(on);
                            notify(
                              on
                                ? "Recuo LT/RT ativado (8s) — puxe os gatilhos!"
                                : "Recuo LT/RT encerrado.",
                            );
                          })
                          .catch((e) => notify(String(e)))
                      }
                      onBenchmarkPolling={handleBenchmarkPolling}
                      onSaveDockStages={(st) => void handleSaveDockStages(st)}
                      onApplyDockLiveUsb={(st) => void handleApplyDockLiveUsb(st)}
                      onPatchUfwPermanent={(ufwPath, st) =>
                        void handlePatchUfwPermanent(ufwPath, st)
                      }
                      onSavePrefs={(ed, th, rgb) =>
                        void api.savePrefs(ed, th, rgb).then(setView).catch(() => {})
                      }
                      onSaveAutomation={(tr, nv, gw) =>
                        void api
                          .saveAutomationPrefs(tr, nv, gw)
                          .then((v) => {
                            setView(v);
                            notify("Preferências de Automação & Bandeja salvas!");
                          })
                          .catch((e) => notify(String(e)))
                      }
                      onAddGameRule={(exe, lbl, slot) =>
                        void api
                          .addGameRule(exe, lbl, slot)
                          .then(([v, m]) => {
                            setView(v);
                            notify(m);
                          })
                          .catch((e) => notify(String(e)))
                      }
                      onRemoveGameRule={(exe) =>
                        void api
                          .removeGameRule(exe)
                          .then((v) => {
                            setView(v);
                            notify(`Regra removida: ${exe}`);
                          })
                          .catch((e) => notify(String(e)))
                      }
                      onHideToTray={() =>
                        void api.hideToTray().catch((e) => notify(String(e)))
                      }
                      onCloseConflicts={() => void handleCloseConflicts()}
                      onPrepareDongleNative={() =>
                        void api
                          .prepareDongleNative()
                          .then(notify)
                          .catch((e) => notify(String(e)))
                      }
                      onPickG7pairDir={() => void handlePickG7pairDir()}
                      onLaunchNexusMod={() => void handleLaunchNexusMod()}
                      onRefresh={() => {
                        void refresh();
                        notify("Barramento USB e edição conectada verificados");
                      }}
                      onLaunchG7Pair={() =>
                        void api
                          .launchG7Pair()
                          .then(notify)
                          .catch((e) => notify(String(e)))
                      }
                      onUsbipdUnbind={() =>
                        void api
                          .usbipdUnbind()
                          .then(notify)
                          .catch((e) => notify(String(e)))
                      }
                      onInstallUsbipd={() =>
                        void api
                          .installUsbipd()
                          .then(notify)
                          .catch((e) => notify(String(e)))
                      }
                      onVerifyFileHash={(exp) => void handleVerifyHash(exp)}
                      onOpenFolder={(w) =>
                        void api.openFolder(w).catch((e) => notify(String(e)))
                      }
                      onOpenLink={(t) =>
                        void api.openSystemLink(t).catch((e) => notify(String(e)))
                      }
                      onExportReport={() => void handleExportReport()}
                    />
                  ))}
              </motion.div>
            </AnimatePresence>
          </main>
        </div>

        {wizard && view && (
          <WizardModal
            view={view}
            edition={wizard.edition}
            initialChannel={wizard.channel}
            gamepad={gamepad}
            onClose={() => setWizard(null)}
            onRefresh={() => void refresh()}
            onCloseConflicts={() => void handleCloseConflicts()}
            onStartNativeUfw={(ufwPath) =>
              void api
                .startNativeUfwFlash(ufwPath)
                .then(notify)
                .catch((e) => notify(String(e)))
            }
            onPatchUfwInPlace={(ufwPath) =>
              handlePatchUfwPermanent(ufwPath, view.config.dockStages)
            }
            onLaunchNexusMod={() => void handleLaunchNexusMod()}
            onLaunchLocal={(m, t) =>
              void api
                .launchLocalFlasher(m, t)
                .then(notify)
                .catch((e) => notify(String(e)))
            }
            onOpenStore={(url) =>
              void api.openSystemLink(url).catch((e) => notify(String(e)))
            }
            onGoTester={() => {
              setStudioTab("tester");
              setScreen("settings");
            }}
            onGoDockStudio={() => {
              setStudioTab("dock");
              setScreen("settings");
            }}
          />
        )}

        <AnimatePresence>
          {notice && (
            <motion.div
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: 10 }}
              className="panel fixed bottom-6 left-1/2 z-50 max-w-[90vw] -translate-x-1/2 border border-[#ff7a5c66] px-4 py-2.5 text-[12px] font-medium shadow-2xl"
            >
              {notice}
            </motion.div>
          )}
        </AnimatePresence>
      </div>
    </MotionConfig>
  );
}
