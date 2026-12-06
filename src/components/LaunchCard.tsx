import { Play, Zap } from "lucide-react";
import { CSSProperties, PointerEvent, useRef } from "react";
import { EditionKey } from "../lib/api";
import { getControllerArt } from "../lib/controllerArt";

export function LaunchCard({
  editionKey,
  selectedTheme,
  shortTag,
  versionBadge,
  usbConnected,
  label,
  onClick,
}: {
  editionKey: EditionKey;
  selectedTheme?: string;
  shortTag: string;
  versionBadge: string;
  usbConnected: boolean;
  label: string;
  onClick: () => void;
}) {
  const ref = useRef<HTMLButtonElement>(null);
  const artSrc = getControllerArt(editionKey, selectedTheme);

  const move = (e: PointerEvent<HTMLButtonElement>) => {
    const el = ref.current;
    if (!el) return;
    const r = el.getBoundingClientRect();
    const x = (e.clientX - r.left) / r.width;
    const y = (e.clientY - r.top) / r.height;
    el.style.setProperty("--rx", `${(0.5 - y) * 16}deg`);
    el.style.setProperty("--ry", `${(x - 0.5) * 20}deg`);
    el.style.setProperty("--mx", `${x * 100}%`);
    el.style.setProperty("--my", `${y * 100}%`);
  };

  const leave = () => {
    const el = ref.current;
    if (!el) return;
    el.style.setProperty("--rx", "0deg");
    el.style.setProperty("--ry", "0deg");
  };

  return (
    <button
      ref={ref}
      className={`launch-card ${usbConnected ? "is-running" : "is-launch"}`}
      onClick={onClick}
      onPointerMove={move}
      onPointerLeave={leave}
      style={{ "--rx": "0deg", "--ry": "0deg", "--mx": "50%", "--my": "50%" } as CSSProperties}
    >
      <span className="launch-card-tilt">
        <span className="launch-card-edge" />
        <span className="launch-card-face">
          <span className="launch-card-art">
            <span className={`art-canvas theme-${editionKey}`}>
              <img
                className="controller-card-photo"
                src={artSrc}
                alt={shortTag}
                draggable={false}
              />
              <span className="art-badge-sub">{shortTag}</span>
              <span className="art-ver-chip">{versionBadge}</span>
            </span>
            <span className="launch-card-foil" />
            <span className="launch-card-tag">
              <i /> {usbConnected ? "USB ON" : editionKey === "G7Pro8K" ? "8K HZ" : "TRI-MODE"}
            </span>
            <span className="launch-card-play">
              <Zap size={22} />
            </span>
          </span>
          <span className="launch-card-stub">
            <span className="launch-card-stub-text">
              {usbConnected ? <span className="launch-dot" /> : <Play size={12} fill="currentColor" />}
              {label}
            </span>
            <span className="launch-card-code" />
          </span>
        </span>
      </span>
    </button>
  );
}
