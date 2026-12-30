import React, { useMemo } from "react";
import {
  IconAlertTriangleFilled,
  IconBolt,
  IconBrandOpenai,
  IconChevronRight,
  IconCode,
  IconRefresh,
  IconShieldCheck,
  IconSparkles,
  IconTriangle,
} from "@tabler/icons-react";

const CONTINENTS = [
  [[6, 8], [26, 7], [30, 12], [25, 19], [20, 22], [17, 26], [13, 23], [9, 17], [5, 13]],
  [[31, 4], [38, 4], [37, 9], [32, 9]],
  [[21, 27], [28, 28], [32, 33], [27, 41], [23, 43], [21, 37], [19, 31]],
  [[43, 8], [55, 7], [58, 12], [54, 16], [48, 17], [43, 15], [42, 11]],
  [[43, 18], [54, 18], [59, 24], [55, 36], [49, 39], [45, 32], [41, 24]],
  [[56, 7], [84, 7], [90, 12], [86, 19], [81, 24], [75, 26], [68, 24], [61, 21], [57, 16]],
  [[85, 15], [89, 15], [88, 20], [84, 20]],
  [[75, 27], [85, 27], [86, 30], [76, 30]],
  [[79, 32], [90, 32], [91, 39], [82, 40], [78, 36]],
];

const ORIGIN = { x: 69.2, y: 20.6 };

const REGION_COORDS = {
  JP: { x: 87.8, y: 16.4, label: "TOKYO" },
  HK: { x: 77.6, y: 24.4, label: "HK" },
  TW: { x: 81.6, y: 22.4, label: "TAIWAN" },
  SG: { x: 75.4, y: 28.4, label: "SINGAPORE" },
  KR: { x: 83.4, y: 17.4, label: "SEOUL" },
  US: { x: 18.0, y: 17.5, label: "US" },
  CA: { x: 20.0, y: 12.2, label: "CANADA" },
  GB: { x: 45.2, y: 12.0, label: "LONDON" },
  DE: { x: 49.4, y: 12.4, label: "FRANKFURT" },
  NL: { x: 47.6, y: 12.0, label: "AMSTERDAM" },
  FR: { x: 46.8, y: 13.8, label: "PARIS" },
  AU: { x: 85.5, y: 36.2, label: "SYDNEY" },
  CN: { x: 74.0, y: 19.6, label: "CHINA" },
};

function pointInPoly(px, py, poly) {
  let inside = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const xi = poly[i][0], yi = poly[i][1];
    const xj = poly[j][0], yj = poly[j][1];
    const intersect = yi > py !== yj > py && px < ((xj - xi) * (py - yi)) / (yj - yi + 1e-6) + xi;
    if (intersect) inside = !inside;
  }
  return inside;
}

const WORLD_DOTS = (() => {
  const dots = [];
  for (let y = 4; y <= 43; y += 0.96) {
    for (let x = 4; x <= 95; x += 0.96) {
      if (CONTINENTS.some((poly) => pointInPoly(x, y, poly))) {
        dots.push([Number(x.toFixed(2)), Number(y.toFixed(2))]);
      }
    }
  }
  return dots;
})();

function fmtSpeed(bps) {
  const n = Number(bps) || 0;
  if (n < 1024) return `${Math.round(n)} B/s`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(n < 10240 ? 1 : 0)} KB/s`;
  if (n < 1024 * 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(2)} MB/s`;
  return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB/s`;
}

function fmtBytesCompact(bytes) {
  const n = Number(bytes) || 0;
  if (n <= 0) return "0 MB";
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(0)} KB`;
  if (n < 1024 * 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(1)} MB`;
  return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

function fmtDateShort(ts) {
  if (!ts) return "长期有效";
  const d = new Date(ts * 1000);
  const pad = (v) => String(v).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

export function ObsidianDashboard({
  overview,
  isAndroid,
  busy,
  pinnedDisplay,
  exitFlagCode,
  activeRelayNode,
  activeDelay,
  delays,
  uptimeSecs,
  fmtUptime,
  traffic,
  waveform,
  claudeLaunched,
  Flag,
  t = (k) => k,
  onSelectRelay,
  onDailyMode,
  onHopMode,
  onCopyIp,
  onToggleTun,
  onToggleCore,
  onProbeNow,
  onDrillTrip,
  onRefreshSubs,
  onNavigate,
  onLaunchApp,
  onLaunchAndroidApp,
  onImportSeedClick,
  onImportVerge,
  onRelaunchAdmin,
  onToggleAndroidVpnMode,
}) {
  const exitCode = (exitFlagCode || "JP").toUpperCase();
  const relayCode = (activeRelayNode?.region || "HK").toUpperCase();
  const h1 = REGION_COORDS[relayCode] || REGION_COORDS.HK;
  const h2 = REGION_COORDS[exitCode] || REGION_COORDS.JP;

  const hopMode = overview.store.hopMode || "dual";
  const isSingleRelay = hopMode === "single_relay";
  const isSingleExit = hopMode === "single_exit";
  const isTripped = !isSingleRelay && overview.gate.state === "tripped";
  const isOpen = overview.gate.state === "open";
  const isVerifying = !isSingleRelay && (overview.gate.state === "verifying" || overview.gate.state === "recovering");
  const aiCanLaunch = isSingleRelay ? overview.core.running : isOpen;

  const activeConns = Math.max(Number(traffic.activeConnections) || 0, Number(overview.gate.activeConnections) || 0);
  const dlText = isTripped || !overview.core.running ? "0 B/s" : fmtSpeed(traffic.downloadBps);
  const ulText = isTripped || !overview.core.running ? "0 B/s" : fmtSpeed(traffic.uploadBps);

  // Adaptive parabolic jump curves: dual (ORIGIN->H1->H2), single_exit (ORIGIN->H2), single_relay (ORIGIN->H1)
  const { arc1, arc2, m2x, m2y } = useMemo(() => {
    if (isSingleExit) {
      const dist = Math.hypot(h2.x - ORIGIN.x, h2.y - ORIGIN.y);
      const midx = (ORIGIN.x + h2.x) / 2;
      const midy = Math.min(ORIGIN.y, h2.y) - Math.min(15, Math.max(7.2, dist * 0.34));
      return {
        arc1: "",
        arc2: `M ${ORIGIN.x} ${ORIGIN.y} Q ${midx.toFixed(2)} ${midy.toFixed(2)} ${h2.x} ${h2.y}`,
        m2x: midx,
        m2y: midy,
      };
    }
    const dist1 = Math.hypot(h1.x - ORIGIN.x, h1.y - ORIGIN.y);
    const mid1x = (ORIGIN.x + h1.x) / 2;
    const mid1y = Math.min(ORIGIN.y, h1.y) - Math.min(13, Math.max(6.4, dist1 * 0.36));

    const dist2 = Math.hypot(h2.x - h1.x, h2.y - h1.y);
    const mid2x = (h1.x + h2.x) / 2;
    const mid2y = Math.min(h1.y, h2.y) - Math.min(14, Math.max(7.6, dist2 * 0.34));

    return {
      arc1: `M ${ORIGIN.x} ${ORIGIN.y} Q ${mid1x.toFixed(2)} ${mid1y.toFixed(2)} ${h1.x} ${h1.y}`,
      arc2: isSingleRelay ? "" : `M ${h1.x} ${h1.y} Q ${mid2x.toFixed(2)} ${mid2y.toFixed(2)} ${h2.x} ${h2.y}`,
      m2x: mid2x,
      m2y: mid2y,
    };
  }, [h1.x, h1.y, h2.x, h2.y, isSingleExit, isSingleRelay]);

  const mapDots = useMemo(() => {
    return WORLD_DOTS.map(([x, y]) => {
      const d1 = Math.hypot(x - h1.x, y - h1.y);
      const d2 = Math.hypot(x - h2.x, y - h2.y);
      const role = !isSingleRelay && d2 < 3.6 ? "h2" : !isSingleExit && d1 < 2.6 ? "h1" : "base";
      return { x, y, role };
    });
  }, [h1.x, h1.y, h2.x, h2.y, isSingleExit, isSingleRelay]);

  // Smooth 26-bar mirrored waveform from latest traffic samples with breathing floor
  const waveBars = useMemo(() => {
    const slice = waveform.slice(-26);
    let peak = 32 * 1024;
    for (const pt of slice) {
      if (pt.dl > peak) peak = pt.dl;
      if (pt.ul > peak) peak = pt.ul;
    }
    return slice.map((pt, idx) => {
      const runningOk = !isTripped && overview.core.running;
      const idleFloorDl = runningOk ? 3 + ((idx * 5) % 4) * 0.85 : 1.6;
      const idleFloorUl = runningOk ? 2 + ((idx * 3) % 3) * 0.65 : 1.2;
      const dlNorm = Math.pow((pt.dl || 0) / peak, 0.48) * 15;
      const ulNorm = Math.pow((pt.ul || 0) / peak, 0.48) * 9.5;
      return {
        dlH: runningOk ? Math.max(idleFloorDl, Math.min(16, dlNorm)) : 1.6,
        ulH: runningOk ? Math.max(idleFloorUl, Math.min(10, ulNorm)) : 1.2,
        active: runningOk && (pt.dl > 0 || pt.ul > 0),
      };
    });
  }, [waveform, isTripped, overview.core.running]);

  const primarySub = useMemo(() => {
    const subs = overview.store.relaySubscriptions || [];
    return subs.find((s) => s.enabled && s.totalBytes > 0) || subs.find((s) => s.enabled) || subs[0] || null;
  }, [overview.store.relaySubscriptions]);

  const quotaInfo = useMemo(() => {
    if (!primarySub || !primarySub.totalBytes) return null;
    const total = Number(primarySub.totalBytes) || 0;
    const used = (Number(primarySub.uploadBytes) || 0) + (Number(primarySub.downloadBytes) || 0);
    const remain = Math.max(0, total - used);
    const pct = total > 0 ? Math.max(3, Math.min(100, (remain / total) * 100)) : 0;
    const nowSec = Math.floor(Date.now() / 1000);
    const expireSoon = Boolean(primarySub.expireAt && primarySub.expireAt > nowSec && primarySub.expireAt - nowSec < 3 * 86400);
    const isLow = total > 0 && remain / total < 0.1;
    return {
      name: primarySub.name || "中转订阅",
      remainGb: (remain / 1024 ** 3).toFixed(2),
      totalGb: (total / 1024 ** 3).toFixed(0),
      pct,
      expire: fmtDateShort(primarySub.expireAt),
      isLow,
      expireSoon,
    };
  }, [primarySub]);

  return (
    <div className={`hw-open-dash ${!overview.core.running ? "stopped" : isTripped ? "tripped" : ""}`}>
      {/* Minimal Borderless Top Strip (Zero duplicate IP) */}
      <div className="hw-open-topbar">
        <button className="hw-route-inline" onClick={() => onNavigate("logs")} title={t("logs.title")}>
          <span className={`hw-dot ${!overview.core.running ? "" : isTripped ? "err" : isOpen ? "ok" : "amber"}`} />
          <span>{!overview.core.running ? t("dash.routeStopped") : isTripped ? t("dash.routeTripped") : isVerifying ? t("dash.routeVerifying") : t("dash.routeLocked")}</span>
          <span className="hw-sep-arrow">·</span>
          <span className="hw-hop1-txt">
            <Flag code={activeRelayNode?.region} /> {relayCode} {t("dash.relay")}
          </span>
          <span className="hw-sep-arrow">→</span>
          <span className={isTripped ? "hw-err-txt" : "hw-hop2-txt"}>
            {isTripped ? "BLOCKED" : `${h2.label} ${t("dash.static")}`}
          </span>
        </button>

        <div className="hw-top-actions">
          {!isAndroid ? (
            <button
              className={`hw-ghost-pill ${overview.store.tunEnabled && overview.isElevated ? "active" : ""}`}
              onClick={onToggleTun}
              disabled={busy}
            >
              <span className={`hw-dot ${overview.store.tunEnabled && overview.isElevated ? "ok" : ""}`} />
              <span>TUN</span>
            </button>
          ) : (
            <button
              className={`hw-ghost-pill ${overview.core.running ? "active" : ""}`}
              onClick={onToggleAndroidVpnMode}
              disabled={busy}
            >
              <span className={`hw-dot ${overview.core.running ? "ok" : ""}`} />
              <span>{overview.store.androidVpnMode === "ai_only" ? t("dash.aiOnly") : t("dash.globalSplit")}</span>
            </button>
          )}

          <button
            className={`hw-ghost-pill ${isTripped ? "err" : ""}`}
            onClick={onProbeNow}
            disabled={busy || !overview.core.running}
            title={isTripped ? t("dash.recover") : t("widget.probe")}
          >
            <IconRefresh size={13} stroke={2} className={busy ? "spin" : ""} />
            <span>{isTripped ? t("dash.recover") : t("widget.probe")}</span>
          </button>
        </div>
      </div>

      {/* Inline System Notices (Only when action required) */}
      {!isAndroid && overview.store.tunEnabled && !overview.isElevated && (
        <div className="hw-inline-banner warn">
          <span style={{ display: "inline-flex", alignItems: "center", gap: 7 }}>
            <IconAlertTriangleFilled size={15} />
            <span>{t("dash.tunWarn")}</span>
          </span>
          <button className="hw-ghost-pill active" disabled={busy} onClick={onRelaunchAdmin}>
            {t("dash.elevateNow")}
          </button>
        </div>
      )}

      {(!overview.store.activeExitRef || overview.store.relayNodes.length === 0) && (
        <div className="hw-inline-banner warn">
          <span style={{ display: "inline-flex", alignItems: "center", gap: 7 }}>
            <IconAlertTriangleFilled size={15} />
            <span>{t("dash.unconfiguredWarn")}</span>
          </span>
          <div style={{ display: "flex", gap: 6 }}>
            <button className="hw-ghost-pill" disabled={busy} onClick={onImportSeedClick}>{t("dash.importSeed")}</button>
            {overview.vergeImportAvailable && (
              <button className="hw-ghost-pill active" disabled={busy} onClick={onImportVerge}>{t("dash.importVerge")}</button>
            )}
          </div>
        </div>
      )}

      {/* FULL-BLEED OPEN DOT-MATRIX WORLD MAP WITH ANIMATED TWO-HOP JUMP */}
      <section className="hw-open-map-stage">
        <div className="hw-map-layer" aria-hidden="true">
          <svg viewBox="0 0 100 46" preserveAspectRatio="xMidYMid meet" className="hw-map-svg">
            <defs>
              <filter id="hwGlowSoft" x="-50%" y="-50%" width="200%" height="200%">
                <feGaussianBlur stdDeviation="0.65" result="b" />
                <feMerge>
                  <feMergeNode in="b" />
                  <feMergeNode in="SourceGraphic" />
                </feMerge>
              </filter>
            </defs>

            {mapDots.map((d, idx) => (
              <circle
                key={idx}
                cx={d.x}
                cy={d.y}
                r={d.role === "h2" ? 0.25 : d.role === "h1" ? 0.23 : 0.19}
                className={
                  d.role === "h2"
                    ? isTripped ? "hw-dot-h2 err" : "hw-dot-h2"
                    : d.role === "h1"
                      ? "hw-dot-h1"
                      : "hw-dot-base"
                }
              />
            ))}

            {/* Adaptive Hop Arcs */}
            {arc1 && <path d={arc1} className="hw-arc-1" />}
            {arc2 && <path d={arc2} className={`hw-arc-2 ${isTripped ? "tripped" : ""}`} />}

            {/* Live Jumping Energy Packets */}
            {overview.core.running && (
              <>
                {arc1 && (
                  <circle r="0.62" className="hw-packet-1" filter="url(#hwGlowSoft)">
                    <animateMotion dur="2.1s" repeatCount="indefinite" path={arc1} />
                  </circle>
                )}
                {arc2 && (!isTripped ? (
                  <circle r="0.72" className="hw-packet-2" filter="url(#hwGlowSoft)">
                    <animateMotion dur="1.7s" begin={arc1 ? "0.55s" : "0s"} repeatCount="indefinite" path={arc2} />
                  </circle>
                ) : (
                  <g transform={`translate(${m2x.toFixed(2)}, ${(m2y + 2.2).toFixed(2)})`}>
                    <circle r="1.7" className="hw-cut-bg" strokeWidth="0.35" />
                    <path d="M -0.65 -0.65 L 0.65 0.65 M 0.65 -0.65 L -0.65 0.65" className="hw-cut-x" strokeWidth="0.38" strokeLinecap="round" />
                  </g>
                ))}
              </>
            )}

            {/* Origin -> Hop 1 -> Hop 2 Precision Radar Beacons */}
            <circle cx={ORIGIN.x} cy={ORIGIN.y} r="1.05" fill="none" strokeWidth="0.16" className="hw-origin-ring" />
            <circle cx={ORIGIN.x} cy={ORIGIN.y} r="0.46" className="hw-origin-dot" />
            <text x={ORIGIN.x} y={ORIGIN.y + 2.55} textAnchor="middle" className="hw-map-tag muted">LOCAL</text>

            {!isSingleExit && (
              <>
                <circle cx={h1.x} cy={h1.y} r="1.7" fill="none" strokeWidth="0.16" className="hw-static-ring-h1" />
                {overview.core.running && <circle cx={h1.x} cy={h1.y} r="1.8" fill="none" strokeWidth="0.22" className="hw-ring-h1" />}
                <circle cx={h1.x} cy={h1.y} r="0.62" className="hw-beacon-h1" filter="url(#hwGlowSoft)" />
                <text x={h1.x} y={h1.y + 3.25} textAnchor="middle" className="hw-map-tag h1">H1 · {relayCode}</text>
              </>
            )}

            {!isSingleRelay && (
              <>
                <circle cx={h2.x} cy={h2.y} r="2.2" fill="none" strokeWidth="0.18" className={`hw-static-ring-h2 ${isTripped ? "err" : ""}`} />
                {overview.core.running && (
                  <>
                    <circle cx={h2.x} cy={h2.y} r="2.4" fill="none" strokeWidth="0.24" className={`hw-ring-h2 ${isTripped ? "err" : ""}`} />
                    <circle cx={h2.x} cy={h2.y} r="2.4" fill="none" strokeWidth="0.2" className={`hw-ring-h2 delay ${isTripped ? "err" : ""}`} />
                  </>
                )}
                <circle cx={h2.x} cy={h2.y} r="0.76" className={`hw-beacon-h2 ${isTripped ? "err" : ""}`} filter="url(#hwGlowSoft)" />
                <text x={h2.x} y={h2.y - 3.0} textAnchor="middle" className={`hw-map-tag h2 ${isTripped ? "err" : ""}`}>H2 · {h2.label}</text>
              </>
            )}
          </svg>
        </div>

        <div className="hw-hud-vignette" aria-hidden="true" />

        {/* Pure Typographic HUD Floating Directly on Open Canvas */}
        <div className="hw-hud-top">
          <div className="hw-ip-naked">
            <div className="hw-ip-meta">
              <Flag code={isSingleRelay ? activeRelayNode?.region : exitFlagCode} />
              <span>{isSingleRelay ? (overview.store.activeRelay || t("dash.addRelaySub")) : (overview.store.activeExitName || t("dash.noExit"))}</span>
              <span className={`hw-lock-chip ${!overview.core.running ? "stopped" : isSingleRelay ? "amber" : isTripped ? "err" : isOpen ? "ok" : "amber"}`}>
                {!overview.core.running
                  ? t("gate.stopped")
                  : isSingleRelay
                    ? t("hop.singleRelay")
                    : isTripped
                      ? t("gate.tripped")
                      : isVerifying
                        ? t("gate.verifying")
                        : t("gate.open")}
              </span>
            </div>
            <div
              className={`hw-ip-val mono ${isTripped ? "err" : ""} ${!isSingleRelay && !isTripped && onCopyIp ? "clickable" : ""}`}
              title={!isSingleRelay && !isTripped && onCopyIp ? t("dash.copiedIp") : undefined}
              onClick={() => {
                if (!isSingleRelay && !isTripped && pinnedDisplay && pinnedDisplay !== "—" && onCopyIp) {
                  onCopyIp(pinnedDisplay);
                }
              }}
            >
              {isSingleRelay ? `${relayCode} · ${t("hop.singleRelay")}` : isTripped ? "BLOCKED" : pinnedDisplay}
            </div>
            <div className="hw-ip-sub mono">
              {activeDelay > 0 && (
                <>
                  <span className="hw-kpi-item">{t("dash.latency")} <strong className="ok">{activeDelay} ms</strong></span>
                  <span className="hw-kpi-div" />
                </>
              )}
              <span className="hw-kpi-item">{t("dash.activeConns")} <strong>{activeConns}{t("dash.connsUnit") ? ` ${t("dash.connsUnit")}` : ""}</strong></span>
              <span className="hw-kpi-div" />
              <span className="hw-kpi-item">{t("dash.sessionTraffic")} <strong>{fmtBytesCompact(traffic.totalBytes)}</strong></span>
            </div>
          </div>

          <div className="hw-speed-naked">
            <div className="hw-speed-nums">
              <div className="hw-speed-item">
                <span className="hw-speed-k">↓ DOWN</span>
                <span className="hw-speed-v dl mono">{dlText}</span>
              </div>
              <div className="hw-speed-item">
                <span className="hw-speed-k">↑ UP</span>
                <span className="hw-speed-v ul mono">{ulText}</span>
              </div>
            </div>
            <svg viewBox="0 0 130 30" className="hw-mini-wave" preserveAspectRatio="none">
              {waveBars.map((b, i) => (
                <g key={i}>
                  <rect x={i * 5} y={17 - b.dlH} width="2.3" height={b.dlH} rx="1.15" className={b.active ? "hw-wbar-dl on" : "hw-wbar-dl"} />
                  <rect x={i * 5} y={19} width="2.3" height={b.ulH} rx="1.15" className={b.active ? "hw-wbar-ul on" : "hw-wbar-ul"} />
                </g>
              ))}
            </svg>
          </div>
        </div>

        {/* Bottom-Center Power Capsule on Open Canvas */}
        <div className="hw-hud-bottom">
          <div className="hw-legend-naked">
            <span><span className="hw-dot amber" /> {t("dash.legendH1")}</span>
            <span><span className={`hw-dot ${isTripped ? "err" : "ok"}`} /> {t("dash.legendH2")}</span>
          </div>

          {overview.core.running ? (
            <div className={`hw-power-capsule ${isTripped ? "tripped" : ""}`}>
              <span className={`hw-dot ${isTripped ? "err" : isOpen ? "ok" : "amber"}`} />
              <span>{isTripped ? t("dash.exitTripped") : isVerifying ? t("dash.verifyingExit") : t("dash.guarding")}</span>
              <span className="mono hw-cap-timer">{fmtUptime(uptimeSecs)}</span>
              <span className="hw-cap-sep" />
              <button
                className="hw-cap-action"
                disabled={busy}
                onClick={isTripped ? onProbeNow : onToggleCore}
              >
                {isTripped ? t("dash.reprobe") : t("dash.disconnect")}
              </button>
            </div>
          ) : (
            <button className="hw-power-capsule stopped" disabled={busy} onClick={onToggleCore}>
              <span>{isAndroid ? t("dash.startVpnGuard") : t("dash.startGuard")}</span>
            </button>
          )}

          <div className="hw-legend-naked mono">{t("dash.zeroLeak")}</div>
        </div>
      </section>

      {/* SINGLE-LAYER HAIRLINE-DIVIDED 3-COLUMN BOTTOM CONSOLE (ZERO NESTED CARDS) */}
      <section className="hw-bottom-console">
        {/* Col 1: AI Cage Flat Launchpad */}
        <div className="hw-console-col">
          <div className="hw-col-head">
            <span>{t("dash.aiQuick")}</span>
            <button className="hw-col-link" onClick={() => onNavigate("ai-cage")}>
              {t("dash.all")} <IconChevronRight size={12} />
            </button>
          </div>

          <div className="hw-ai-flat-grid">
            {isAndroid ? (
              (overview.androidAiApps || []).slice(0, 2).map((app) => (
                <button
                  key={app.packageName}
                  className={`hw-ai-flat-btn ${!isOpen || !app.installed ? "locked" : ""}`}
                  disabled={busy || !app.installed || !isOpen}
                  onClick={() => onLaunchAndroidApp(app.packageName)}
                >
                  <span className="hw-ai-badge" style={{ background: "rgba(46,229,157,0.16)", color: "var(--hw-hop2)" }}>
                    {app.label.slice(0, 2).toUpperCase()}
                  </span>
                  <div className="hw-ai-flat-meta">
                    <div className="hw-ai-flat-name">{app.label}</div>
                    <div className="hw-ai-flat-sub">{!app.installed ? t("dash.notInstalled") : isOpen ? t("dash.safeOpen") : t("dash.blocked")}</div>
                  </div>
                </button>
              ))
            ) : (
              <>
                <button
                  className={`hw-ai-flat-btn primary ${!aiCanLaunch ? "locked" : ""}`}
                  disabled={busy || !aiCanLaunch}
                  onClick={() => onLaunchApp("claude-desktop")}
                >
                  <span className="hw-ai-badge primary"><IconSparkles size={14} stroke={1.9} /></span>
                  <div className="hw-ai-flat-meta">
                    <div className="hw-ai-flat-name">Claude</div>
                    {(!aiCanLaunch || claudeLaunched) && <div className="hw-ai-flat-sub">{!aiCanLaunch ? t("dash.blocked") : t("dash.running")}</div>}
                  </div>
                </button>

                <button
                  className={`hw-ai-flat-btn ${!aiCanLaunch ? "locked" : ""}`}
                  disabled={busy || !aiCanLaunch}
                  onClick={() => onLaunchApp("antigravity")}
                >
                  <span className="hw-ai-badge"><IconTriangle size={14} stroke={1.9} /></span>
                  <div className="hw-ai-flat-meta">
                    <div className="hw-ai-flat-name">Antigravity</div>
                    {!aiCanLaunch && <div className="hw-ai-flat-sub">{t("dash.blocked")}</div>}
                  </div>
                </button>

                <button
                  className={`hw-ai-flat-btn ${!aiCanLaunch ? "locked" : ""}`}
                  disabled={busy || !aiCanLaunch}
                  onClick={() => onLaunchApp("codex-desktop")}
                >
                  <span className="hw-ai-badge"><IconBrandOpenai size={15} stroke={1.85} /></span>
                  <div className="hw-ai-flat-meta">
                    <div className="hw-ai-flat-name">Codex</div>
                    {!aiCanLaunch && <div className="hw-ai-flat-sub">{t("dash.blocked")}</div>}
                  </div>
                </button>

                <button
                  className="hw-ai-flat-btn"
                  disabled={busy}
                  onClick={() => onNavigate("logs", null, "diagnostics")}
                >
                  <span className="hw-ai-badge"><IconShieldCheck size={14} stroke={1.9} /></span>
                  <div className="hw-ai-flat-meta">
                    <div className="hw-ai-flat-name">{t("dash.cleanCheck")}</div>
                  </div>
                </button>
              </>
            )}
          </div>
        </div>

        {/* Col 2: Adaptive Single/Dual-Hop Switcher & Rows */}
        <div className="hw-console-col">
          <div className="hw-col-head">
            <span>{t("dash.twoHop")}</span>
            <button className="hw-col-link" onClick={() => onNavigate("proxies", isSingleExit ? "exit" : "relay")}>
              {t("dash.nodePool")} <IconChevronRight size={12} />
            </button>
          </div>

          {onHopMode && (
            <div className="hw-hop-mode-seg" role="tablist">
              {[
                ["dual", t("hop.dual")],
                ["single_exit", t("hop.singleExit")],
                ["single_relay", t("hop.singleRelay")],
              ].map(([m, label]) => (
                <button
                  key={m}
                  type="button"
                  role="tab"
                  aria-selected={hopMode === m}
                  className={hopMode === m ? "active" : ""}
                  disabled={busy}
                  onClick={() => { if (hopMode !== m) onHopMode(m); }}
                >
                  {label}
                </button>
              ))}
            </div>
          )}

          <div className="hw-hop-flat-list">
            {hopMode === "dual" && <span className="hw-hop-connector" aria-hidden="true" />}
            {!isSingleExit && (
              <div className="hw-hop-flat-row">
                <span className="hw-hop-tag h1">H1</span>
                <select
                  className="hw-hop-select"
                  value={overview.store.activeRelay || ""}
                  onChange={(e) => onSelectRelay(e.target.value)}
                  disabled={overview.store.relayNodes.length === 0}
                >
                  {overview.store.relayNodes.length === 0 && <option value="">{t("dash.addRelaySub")}</option>}
                  {overview.store.relayNodes.map((r) => (
                    <option key={r.name} value={r.name}>
                      {r.name}{delays[r.name] > 0 ? ` (${delays[r.name]} ms)` : ""}
                    </option>
                  ))}
                </select>
                <span className="mono hw-hop1-txt" style={{ fontSize: 11.5, flexShrink: 0 }}>
                  {activeDelay > 0 ? `${activeDelay}ms` : ""}
                </span>
              </div>
            )}

            {!isSingleRelay && (
              <button className="hw-hop-flat-row clickable" onClick={() => onNavigate("proxies", "exit")}>
                <span className="hw-hop-tag h2">H2</span>
                <span className="hw-hop-exit-name">
                  <Flag code={exitFlagCode} /> {overview.store.activeExitName || t("dash.configExit")}
                </span>
                <span className="mono hw-hop2-txt" style={{ fontSize: 11.5, flexShrink: 0 }}>
                  {isTripped ? "BLOCKED" : pinnedDisplay}
                </span>
              </button>
            )}
          </div>
        </div>

        {/* Col 3: Mode Tabs + Slim Quota Line */}
        <div className="hw-console-col">
          <div className="hw-col-head">
            <span>{quotaInfo ? t("dash.modeAndQuota") : t("dash.modeAndNodes")}</span>
            <button className="hw-col-link" onClick={() => onNavigate("profiles")}>
              {t("dash.manage")} <IconChevronRight size={12} />
            </button>
          </div>

          {isAndroid ? (
            <div className="hw-mode-flat">
              {[
                ["ai_only", t("dash.modeAiOnly")],
                ["global", t("dash.globalSplit")],
              ].map(([m, label]) => {
                const active = (overview.store.androidVpnMode || "ai_only") === m;
                return (
                  <button
                    key={m}
                    className={`hw-mode-tab ${active ? "active" : ""}`}
                    disabled={busy}
                    onClick={() => { if (!active) onToggleAndroidVpnMode(); }}
                  >
                    {label}
                  </button>
                );
              })}
            </div>
          ) : (
            <div className="hw-mode-flat">
              {[
                ["rule", t("dash.modeRule")],
                ["global", t("dash.modeGlobal")],
                ["direct", t("dash.modeDirect")],
              ].map(([m, label]) => (
                <button
                  key={m}
                  className={`hw-mode-tab ${overview.store.dailyMode === m ? "active" : ""}`}
                  onClick={() => onDailyMode(m)}
                >
                  {label}
                </button>
              ))}
            </div>
          )}

          <div className="hw-quota-flat">
            {quotaInfo ? (
              <>
                <div className="hw-quota-line">
                  <span className="hw-quota-name">{quotaInfo.name}</span>
                  <span className="mono hw-quota-nums">{quotaInfo.remainGb} / {quotaInfo.totalGb} GB</span>
                </div>
                <div className="hw-bar-track">
                  <div className="hw-bar-fill" style={{ width: `${quotaInfo.pct}%` }} />
                </div>
                <div className="hw-quota-foot">
                  <span>{t("dash.expire")} {quotaInfo.expire}</span>
                  {(quotaInfo.isLow || quotaInfo.expireSoon) ? (
                    <span className="hw-quota-warn">
                      {quotaInfo.isLow ? t("dash.quotaLow") : t("dash.expireSoon")}
                    </span>
                  ) : (
                    <span>{t("dash.loadedNodes", { count: overview.store.relayNodes.length })}</span>
                  )}
                </div>
              </>
            ) : (
              <div className="hw-quota-foot" style={{ paddingTop: 4 }}>
                <span>{t("dash.loadedNodes", { count: overview.store.relayNodes.length })}</span>
                <button className="hw-col-link" onClick={onRefreshSubs}>{t("dash.syncNow")}</button>
              </div>
            )}
          </div>
        </div>
      </section>
    </div>
  );
}
