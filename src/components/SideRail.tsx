import { Gamepad2, Library, Sliders } from "lucide-react";
import { motion } from "motion/react";

export type Screen = "play" | "library" | "settings";

const tabs = [
  { id: "play", label: "Início", icon: Gamepad2 },
  { id: "library", label: "Firmwares", icon: Library },
  { id: "settings", label: "Estúdio", icon: Sliders },
] as const;

export function SideRail({
  screen,
  navigate,
  version,
}: {
  screen: Screen;
  navigate: (s: Screen) => void;
  version?: string;
}) {
  return (
    <aside className="launcher-rail">
      <nav className="nav-capsule" aria-label="Navegação principal">
        {tabs.map((t) => (
          <button
            key={t.id}
            aria-label={t.label}
            aria-current={screen === t.id ? "page" : undefined}
            onClick={() => navigate(t.id)}
          >
            {screen === t.id && (
              <motion.span
                className="rail-selection"
                layoutId="rail-active"
                transition={{ type: "spring", stiffness: 380, damping: 32 }}
              />
            )}
            <t.icon size={19} />
            <small>{t.label}</small>
          </button>
        ))}
      </nav>
      <span className="rail-version">
        G7 PRO
        <br />v{version ?? "5.0"}
      </span>
    </aside>
  );
}
