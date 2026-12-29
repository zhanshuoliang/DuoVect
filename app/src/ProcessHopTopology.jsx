import { useCallback, useEffect, useMemo, useRef, useState } from "react";

const FALLBACK_PROCESS = "System / Socket";
const DEFAULT_TOPO_LIMIT = 12;

function routeColor(route, isDark) {
  if (route === "hop2") return isDark ? "#2ee59d" : "#059669";
  if (route === "hop1") return isDark ? "#f59e0b" : "#d97706";
  if (route === "reject") return isDark ? "#f43f5e" : "#e11d48";
  return isDark ? "#60a5fa" : "#2563eb";
}

function processInitials(name) {
  const clean = String(name || "").replace(/\.(exe|app|bin)$/i, "").trim();
  if (!clean) return "SY";
  const parts = clean.split(/[\s._-]+/).filter(Boolean);
  if (parts.length >= 2) {
    return (parts[0][0] + parts[1][0]).toUpperCase();
  }
  return clean.slice(0, 2).toUpperCase();
}

function routePriority(rk) {
  if (rk === "hop2") return 3;
  if (rk === "hop1") return 2;
  if (rk === "reject") return 1;
  return 0;
}

function fmtRate(bps) {
  if (!Number.isFinite(bps) || bps < 512) return "";
  if (bps >= 1024 * 1024) return `${(bps / (1024 * 1024)).toFixed(1)} MB/s`;
  return `${Math.round(bps / 1024)} KB/s`;
}

export function ProcessHopTopology({
  mode = "topo",
  connections = [],
  overview,
  pinnedDisplay,
  resolvedTheme = "dark",
  fmtBytes,
  busy = false,
  onBypassProcess,
  onInspectProcess,
  t,
}) {
  const [selectedProc, setSelectedProc] = useState(null);
  const [hoveredProc, setHoveredProc] = useState(null);
  const [showAllProcs, setShowAllProcs] = useState(false);

  const stageRef = useRef(null);
  const canvasRef = useRef(null);
  const procRefs = useRef({});
  const h1Ref = useRef(null);
  const directHubRef = useRef(null);
  const h2Ref = useRef(null);

  // Persistent refs so 3s polling or hover/click NEVER resets particle positions
  const linksRef = useRef([]);
  const particlesMapRef = useRef(new Map());
  const prevTotalsRef = useRef({ ts: 0, map: new Map() });
  const geomSizeRef = useRef({ width: 1, height: 1 });
  const stateRef = useRef({
    processes: [],
    isDark: true,
    isTripped: false,
    activeName: null,
    activeRoute: null,
  });

  const isDark = resolvedTheme !== "light";
  const hopMode = overview?.store?.hopMode || "dual";
  const isSingleRelay = hopMode === "single_relay";
  const isSingleExit = hopMode === "single_exit";
  const isTwoCol = isSingleRelay || isSingleExit;
  const isTripped = !isSingleRelay && overview?.gate?.state === "tripped";
  const activeRelay = overview?.store?.activeRelay || "Hop 1 Relay";
  const activeExitName = overview?.store?.activeExitName || "Static Exit";
  const exitIpLabel = pinnedDisplay && pinnedDisplay !== "—" ? pinnedDisplay : activeExitName;

  const allProcesses = useMemo(() => {
    const map = new Map();
    for (const c of connections || []) {
      const rawProc = (c.process || "").trim();
      const name = rawProc || FALLBACK_PROCESS;
      const bytes = (Number(c.download) || 0) + (Number(c.upload) || 0);
      const rk = c.routeKind === "hop2" || c.routeKind === "hop1" || c.routeKind === "reject" ? c.routeKind : "direct";
      let entry = map.get(name);
      if (!entry) {
        entry = {
          name,
          isFallback: !rawProc,
          bytes: 0,
          count: 0,
          route: rk,
          topHost: c.host || "",
          topHostBytes: -1,
          rule: c.rule || "",
          chains: Array.isArray(c.chains) ? c.chains : [],
        };
        map.set(name, entry);
      }
      entry.bytes += bytes;
      entry.count += 1;
      if (routePriority(rk) > routePriority(entry.route)) {
        entry.route = rk;
        if (c.rule) entry.rule = c.rule;
        if (Array.isArray(c.chains) && c.chains.length) entry.chains = c.chains;
      }
      if (bytes > entry.topHostBytes && c.host) {
        entry.topHostBytes = bytes;
        entry.topHost = c.host;
      }
    }
    const sorted = Array.from(map.values()).sort((a, b) => b.bytes - a.bytes || b.count - a.count);
    const now = performance.now();
    const prev = prevTotalsRef.current;
    const elapsedSec = prev.ts > 0 ? Math.max(0.5, (now - prev.ts) / 1000) : 0;
    const nextMap = new Map();
    for (const entry of sorted) {
      nextMap.set(entry.name, entry.bytes);
      const oldBytes = prev.map.get(entry.name);
      if (elapsedSec > 0 && oldBytes != null && entry.bytes >= oldBytes) {
        entry.rateBps = (entry.bytes - oldBytes) / elapsedSec;
      } else {
        entry.rateBps = 0;
      }
    }
    prevTotalsRef.current = { ts: now, map: nextMap };
    return sorted;
  }, [connections]);

  const topoProcesses = useMemo(
    () => (showAllProcs ? allProcesses : allProcesses.slice(0, DEFAULT_TOPO_LIMIT)),
    [allProcesses, showAllProcs],
  );

  // Stable signature for geometry rebuilds (only changes when visible list/order/route changes)
  const topoSig = useMemo(
    () => topoProcesses.map((p) => `${p.name}:${p.route}`).join("|"),
    [topoProcesses],
  );

  const activeName = hoveredProc || selectedProc;
  const activeProc = useMemo(
    () => allProcesses.find((p) => p.name === activeName) || null,
    [allProcesses, activeName],
  );

  // Keep stateRef up to date on every render without restarting rAF loop
  stateRef.current = {
    processes: topoProcesses,
    isDark,
    isTripped,
    activeName,
    activeRoute: activeProc?.route || null,
  };

  // Clear stale selection if process disappears
  useEffect(() => {
    if (selectedProc && !allProcesses.some((p) => p.name === selectedProc)) {
      setSelectedProc(null);
    }
  }, [allProcesses, selectedProc]);

  const rebuildGeometry = useCallback(() => {
    const stage = stageRef.current;
    const canvas = canvasRef.current;
    if (!stage || !canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const sr = stage.getBoundingClientRect();
    const width = Math.max(1, sr.width);
    const height = Math.max(1, sr.height);
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    canvas.width = Math.round(width * dpr);
    canvas.height = Math.round(height * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    geomSizeRef.current = { width, height };

    const relPoint = (el, side) => {
      if (!el) return null;
      const er = el.getBoundingClientRect();
      return {
        x: side === "right" ? er.right - sr.left : er.left - sr.left,
        y: er.top - sr.top + er.height / 2,
      };
    };

    const h1L = relPoint(h1Ref.current, "left");
    const h1R = relPoint(h1Ref.current, "right");
    const drL = relPoint(directHubRef.current, "left");
    const h2L = relPoint(h2Ref.current, "left");

    const { processes, isTripped: trippedNow } = stateRef.current;
    const nextLinks = [];
    const activeKeys = new Set();
    let hasHop2 = false;

    for (const proc of processes) {
      const el = procRefs.current[proc.name];
      const pR = relPoint(el, "right");
      if (!pR) continue;
      const target = proc.route === "direct" ? drL : isSingleExit ? h2L : h1L;
      if (!target) continue;
      const dx = Math.max(40, Math.abs(target.x - pR.x) * 0.52);
      activeKeys.add(proc.name);
      nextLinks.push({
        key: proc.name,
        proc: proc.name,
        route: proc.route,
        isBridge: false,
        bytes: proc.bytes,
        p0: pR,
        c1: { x: pR.x + dx, y: pR.y },
        c2: { x: target.x - dx, y: target.y },
        p3: target,
      });
      if (proc.route === "hop2") hasHop2 = true;
    }

    if (!isTwoCol && hasHop2 && h1R && h2L) {
      const dx = Math.max(40, Math.abs(h2L.x - h1R.x) * 0.52);
      activeKeys.add("__bridge__");
      nextLinks.push({
        key: "__bridge__",
        proc: "__bridge__",
        route: trippedNow ? "reject" : "hop2",
        isBridge: true,
        bytes: 1,
        p0: h1R,
        c1: { x: h1R.x + dx, y: h1R.y },
        c2: { x: h2L.x - dx, y: h2L.y },
        p3: h2L,
      });
    }

    linksRef.current = nextLinks;

    // Preserve existing particle t positions — only add new links and prune removed ones
    const pMap = particlesMapRef.current;
    for (const existingKey of Array.from(pMap.keys())) {
      if (!activeKeys.has(existingKey)) {
        pMap.delete(existingKey);
      }
    }
    const maxBytes = Math.max(1, ...processes.map((p) => p.bytes));
    for (const lnk of nextLinks) {
      const desiredCount = lnk.isBridge ? 3 : Math.max(1, Math.min(3, Math.ceil((lnk.bytes / maxBytes) * 3)));
      const speed = lnk.isBridge ? 0.34 : 0.24 + Math.min(0.28, (lnk.bytes / maxBytes) * 0.24);
      const existing = pMap.get(lnk.key);
      if (!existing) {
        const seeded = [];
        for (let i = 0; i < desiredCount; i += 1) {
          seeded.push({
            t: (i / desiredCount + Math.random() * 0.12) % 1,
            speed,
          });
        }
        pMap.set(lnk.key, seeded);
      } else {
        // Keep existing particle t values intact; gently update speed and count
        for (const pt of existing) {
          pt.speed = speed;
        }
        while (existing.length < desiredCount) {
          existing.push({ t: Math.random(), speed });
        }
        if (existing.length > desiredCount) {
          existing.length = desiredCount;
        }
      }
    }
  }, []);

  // Rebuild geometry when visible process list/routes or gate state changes
  useEffect(() => {
    if (mode !== "topo" || allProcesses.length === 0) return undefined;
    rebuildGeometry();
    const stage = stageRef.current;
    if (!stage) return undefined;
    const ro = new ResizeObserver(() => {
      rebuildGeometry();
    });
    ro.observe(stage);
    return () => {
      ro.disconnect();
    };
  }, [mode, allProcesses.length, topoSig, isTripped, rebuildGeometry]);

  // Single continuous 60fps animation loop — NEVER restarts on poll or hover
  useEffect(() => {
    if (mode !== "topo") return undefined;
    const reducedMotion =
      typeof window !== "undefined" &&
      window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches;

    let rafId = 0;
    let lastTime = performance.now();

    const cubicAt = (p0, c1, c2, p3, tVal) => {
      const mt = 1 - tVal;
      return {
        x: mt * mt * mt * p0.x + 3 * mt * mt * tVal * c1.x + 3 * mt * tVal * tVal * c2.x + tVal * tVal * tVal * p3.x,
        y: mt * mt * mt * p0.y + 3 * mt * mt * tVal * c1.y + 3 * mt * tVal * tVal * c2.y + tVal * tVal * tVal * p3.y,
      };
    };

    const drawFrame = (now) => {
      const canvas = canvasRef.current;
      const ctx = canvas?.getContext("2d");
      const dt = Math.min(0.05, Math.max(0.001, (now - lastTime) / 1000));
      lastTime = now;

      if (ctx) {
        const { width, height } = geomSizeRef.current;
        const { isDark: dark, isTripped: tripped, activeName: hoverOrSel, activeRoute } = stateRef.current;
        const links = linksRef.current;
        const pMap = particlesMapRef.current;

        ctx.clearRect(0, 0, width, height);
        const baseStroke = dark ? "rgba(148, 163, 184, 0.15)" : "rgba(15, 23, 42, 0.09)";

        // Base curves
        for (const lnk of links) {
          const isHighlighted =
            !hoverOrSel ||
            lnk.proc === hoverOrSel ||
            (lnk.isBridge && activeRoute === "hop2");
          const color = routeColor(lnk.route, dark);

          ctx.save();
          ctx.beginPath();
          ctx.moveTo(lnk.p0.x, lnk.p0.y);
          ctx.bezierCurveTo(lnk.c1.x, lnk.c1.y, lnk.c2.x, lnk.c2.y, lnk.p3.x, lnk.p3.y);

          if (lnk.isBridge && tripped) {
            ctx.setLineDash([6, 6]);
            ctx.strokeStyle = color;
            ctx.globalAlpha = isHighlighted ? 0.85 : 0.35;
            ctx.lineWidth = 2;
          } else {
            ctx.strokeStyle = isHighlighted && hoverOrSel ? color : baseStroke;
            ctx.globalAlpha = hoverOrSel ? (isHighlighted ? 0.72 : 0.18) : (lnk.isBridge ? 0.5 : 1);
            ctx.lineWidth = isHighlighted && hoverOrSel ? 2.2 : lnk.isBridge ? 2 : 1.4;
          }
          ctx.stroke();
          ctx.restore();

          if (lnk.isBridge && tripped) {
            const mid = cubicAt(lnk.p0, lnk.c1, lnk.c2, lnk.p3, 0.5);
            ctx.save();
            ctx.fillStyle = routeColor("reject", dark);
            ctx.beginPath();
            ctx.arc(mid.x, mid.y, 11, 0, Math.PI * 2);
            ctx.fill();
            ctx.strokeStyle = "#ffffff";
            ctx.lineWidth = 2.2;
            ctx.beginPath();
            ctx.moveTo(mid.x - 4, mid.y - 4);
            ctx.lineTo(mid.x + 4, mid.y + 4);
            ctx.moveTo(mid.x + 4, mid.y - 4);
            ctx.lineTo(mid.x - 4, mid.y + 4);
            ctx.stroke();
            ctx.restore();
          }
        }

        // Moving glowing particles
        if (!reducedMotion) {
          for (const lnk of links) {
            const pts = pMap.get(lnk.key);
            if (!pts) continue;
            if (lnk.isBridge && tripped) continue;
            const isHighlighted =
              !hoverOrSel ||
              lnk.proc === hoverOrSel ||
              (lnk.isBridge && activeRoute === "hop2");
            const color = routeColor(lnk.route, dark);

            for (const pt of pts) {
              pt.t = (pt.t + dt * pt.speed) % 1;
              if (hoverOrSel && !isHighlighted) continue;

              const pos = cubicAt(lnk.p0, lnk.c1, lnk.c2, lnk.p3, pt.t);
              const tailPos = cubicAt(lnk.p0, lnk.c1, lnk.c2, lnk.p3, Math.max(0, pt.t - 0.035));
              ctx.save();
              ctx.strokeStyle = color;
              ctx.lineWidth = hoverOrSel ? 2.6 : 2;
              ctx.globalAlpha = hoverOrSel ? 0.65 : 0.4;
              ctx.lineCap = "round";
              ctx.beginPath();
              ctx.moveTo(tailPos.x, tailPos.y);
              ctx.lineTo(pos.x, pos.y);
              ctx.stroke();

              ctx.shadowColor = color;
              ctx.shadowBlur = hoverOrSel ? 12 : 8;
              ctx.fillStyle = color;
              ctx.globalAlpha = 0.96;
              ctx.beginPath();
              ctx.arc(pos.x, pos.y, hoverOrSel ? 3.2 : 2.5, 0, Math.PI * 2);
              ctx.fill();
              ctx.restore();
            }
          }
        }
      }

      if (!reducedMotion) {
        rafId = requestAnimationFrame(drawFrame);
      }
    };

    rafId = requestAnimationFrame(drawFrame);
    return () => {
      cancelAnimationFrame(rafId);
    };
  }, [mode]);

  if (allProcesses.length === 0) {
    return (
      <div className="dv-topo-empty">
        {t("conn.empty")}
      </div>
    );
  }

  const routeLabel = (rk) =>
    rk === "direct" ? t("conn.routeDirect")
      : rk === "hop2" ? t("conn.routeHop2")
      : rk === "reject" ? t("conn.routeReject")
      : t("conn.routeHop1");

  const hasAnyHop2 = topoProcesses.some((p) => p.route === "hop2");
  const hasAnyHop1 = topoProcesses.some((p) => p.route === "hop1");
  const hasAnyDirect = topoProcesses.some((p) => p.route === "direct");

  const h1Dim = Boolean(activeProc && activeProc.route === "direct");
  const drDim = Boolean(activeProc && activeProc.route !== "direct");
  const h2Dim = Boolean(activeProc && activeProc.route !== "hop2");

  if (mode === "cards") {
    return (
      <div className="dv-hc-grid">
        {allProcesses.map((proc) => {
          const color = routeColor(proc.route, isDark);
          const canBypass = proc.route === "hop1" && !proc.isFallback && onBypassProcess;
          return (
            <div key={proc.name} className={`dv-hc-card ${proc.route}`}>
              <div className="dv-hc-head">
                <div className="dv-hc-proc">
                  <div
                    className="dv-topo-proc-icon"
                    style={{
                      background: `color-mix(in srgb, ${color} 18%, transparent)`,
                      color,
                    }}
                  >
                    {processInitials(proc.name)}
                  </div>
                  <div style={{ minWidth: 0 }}>
                    <div className="dv-topo-proc-name mono">{proc.name}</div>
                    <div className="dv-topo-proc-meta">
                      {proc.topHost || "—"} · {t("conn.connsUnit", { count: proc.count })}
                    </div>
                  </div>
                </div>
                <span className="dv-hc-bytes mono" style={{ color }}>
                  {fmtRate(proc.rateBps) || fmtBytes(proc.bytes)}
                </span>
              </div>

              <div className="dv-hc-rail">
                <span className="dv-hc-node">APP</span>
                <span className={`dv-hc-wire ${proc.route}`} />
                {proc.route === "direct" ? (
                  <span className="dv-hc-node direct">DIRECT</span>
                ) : (
                  <>
                    <span className="dv-hc-node hop1">H1</span>
                    {proc.route === "hop2" && (
                      <>
                        <span className={`dv-hc-wire ${isTripped ? "reject" : "hop2"}`} />
                        <span className={`dv-hc-node ${isTripped ? "reject" : "hop2"}`}>
                          {isTripped ? "CUT" : "H2"}
                        </span>
                      </>
                    )}
                  </>
                )}
              </div>

              <div className="dv-hc-foot">
                <span className={`dv-route-badge ${proc.route}`}>{routeLabel(proc.route)}</span>
                <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                  {!proc.isFallback && onInspectProcess && (
                    <button
                      type="button"
                      className="fc-btn tonal sm"
                      onClick={() => onInspectProcess(proc.name)}
                    >
                      {t("conn.viewDetails")}
                    </button>
                  )}
                  {canBypass && (
                    <button
                      type="button"
                      className="fc-btn outlined sm"
                      disabled={busy}
                      onClick={() => onBypassProcess(proc.name)}
                    >
                      {t("conn.bypassProcess")}
                    </button>
                  )}
                </div>
              </div>
            </div>
          );
        })}
      </div>
    );
  }

  return (
    <div className="dv-topo-card">
      <div className="dv-topo-head">
        <span className="dv-topo-title">
          {t("conn.viewTopo")} · {allProcesses.length}
        </span>
        <div style={{ display: "flex", alignItems: "center", gap: 10, flexWrap: "wrap" }}>
          <span className="dv-topo-hint">{t("conn.topoHint")}</span>
          {allProcesses.length > DEFAULT_TOPO_LIMIT && (
            <button
              type="button"
              className="fc-btn tonal sm"
              onClick={() => setShowAllProcs((v) => !v)}
            >
              {showAllProcs
                ? t("conn.showTop")
                : t("conn.showAll", { count: allProcesses.length })}
            </button>
          )}
        </div>
      </div>

      <div className={`dv-topo-stage ${isTwoCol ? "two-col" : ""}`} ref={stageRef}>
        <canvas ref={canvasRef} className="dv-topo-canvas" />

        {/* Column 1: Active Processes */}
        <div className="dv-topo-col">
          {topoProcesses.map((proc) => {
            const color = routeColor(proc.route, isDark);
            const isSelected = selectedProc === proc.name;
            const isDim = Boolean(activeName && activeName !== proc.name);
            return (
              <button
                key={proc.name}
                type="button"
                ref={(el) => { procRefs.current[proc.name] = el; }}
                className={`dv-topo-proc ${isSelected ? "selected" : ""} ${isDim ? "dim" : ""}`}
                onMouseEnter={() => setHoveredProc(proc.name)}
                onMouseLeave={() => setHoveredProc((cur) => (cur === proc.name ? null : cur))}
                onClick={() => setSelectedProc((cur) => (cur === proc.name ? null : proc.name))}
              >
                <div className="dv-topo-proc-left">
                  <div
                    className="dv-topo-proc-icon"
                    style={{
                      background: `color-mix(in srgb, ${color} 18%, transparent)`,
                      color,
                    }}
                  >
                    {processInitials(proc.name)}
                  </div>
                  <div className="dv-topo-proc-text">
                    <div className="dv-topo-proc-name mono">{proc.name}</div>
                    <div className="dv-topo-proc-meta">
                      {t("conn.connsUnit", { count: proc.count })}
                    </div>
                  </div>
                </div>
                <span className="dv-topo-proc-spd mono" style={{ color }}>
                  {fmtRate(proc.rateBps) || fmtBytes(proc.bytes)}
                </span>
              </button>
            );
          })}
        </div>

        <div className="dv-topo-gap" />

        {/* Column 2: Adaptive Hubs */}
        <div className="dv-topo-col dv-topo-col-hubs">
          {!isSingleExit ? (
            <div
              ref={h1Ref}
              className={`dv-topo-hub hop1 ${h1Dim || (!activeProc && !hasAnyHop1 && !hasAnyHop2) ? "dim" : ""}`}
            >
              <span className="dv-topo-hub-badge" style={{ color: routeColor("hop1", isDark) }}>
                {isSingleRelay ? "SINGLE HOP · RELAY" : "HOP 1 · RELAY"}
              </span>
              <div className="dv-topo-hub-title">{activeRelay}</div>
              <div className="dv-topo-hub-sub">{t("conn.hop1")}</div>
            </div>
          ) : (
            <div
              ref={h2Ref}
              className={`dv-topo-hub ${isTripped ? "err" : "hop2"} ${h2Dim || (!activeProc && !hasAnyHop2) ? "dim" : ""}`}
            >
              <span
                className="dv-topo-hub-badge"
                style={{ color: routeColor(isTripped ? "reject" : "hop2", isDark) }}
              >
                {isTripped ? t("conn.topoCut") : t("conn.topoLocked")}
              </span>
              <div className="dv-topo-hub-title mono">{exitIpLabel}</div>
              <div className="dv-topo-hub-sub">{activeExitName}</div>
            </div>
          )}

          <div
            ref={directHubRef}
            className={`dv-topo-hub direct ${drDim || (!activeProc && !hasAnyDirect) ? "dim" : ""}`}
          >
            <span className="dv-topo-hub-badge" style={{ color: routeColor("direct", isDark) }}>
              DIRECT
            </span>
            <div className="dv-topo-hub-title">{t("conn.routeDirect")}</div>
            <div className="dv-topo-hub-sub">{t("conn.topoDirectSub")}</div>
          </div>
        </div>

        {!isTwoCol && (
          <>
            <div className="dv-topo-gap" />

            {/* Column 3: Hop 2 Static Exit */}
            <div className="dv-topo-col dv-topo-col-hubs">
              <div
                ref={h2Ref}
                className={`dv-topo-hub ${isTripped ? "err" : "hop2"} ${h2Dim || (!activeProc && !hasAnyHop2) ? "dim" : ""}`}
              >
                <span
                  className="dv-topo-hub-badge"
                  style={{ color: routeColor(isTripped ? "reject" : "hop2", isDark) }}
                >
                  {isTripped ? t("conn.topoCut") : t("conn.topoLocked")}
                </span>
                <div className="dv-topo-hub-title mono">{exitIpLabel}</div>
                <div className="dv-topo-hub-sub">{activeExitName}</div>
              </div>
            </div>
          </>
        )}
      </div>

      {/* Bottom Inspector Bar */}
      {activeProc && (
        <div className="dv-topo-inspector">
          <div className="dv-topo-inspector-main">
            <span className={`dv-route-badge ${activeProc.route}`}>{routeLabel(activeProc.route)}</span>
            <span className="mono" style={{ fontWeight: 700, fontSize: 13 }}>{activeProc.name}</span>
            {activeProc.topHost && (
              <span className="mono dv-topo-inspector-meta">{activeProc.topHost}</span>
            )}
            {activeProc.rule && (
              <span className="dv-topo-inspector-meta">· {activeProc.rule}</span>
            )}
            <span className="mono dv-topo-inspector-meta">
              · {fmtBytes(activeProc.bytes)} · {t("conn.connsUnit", { count: activeProc.count })}
            </span>
          </div>
          <div className="dv-topo-inspector-actions">
            {activeProc.route === "direct" ? (
              <span className="dv-topo-inspector-meta">{t("conn.topoDirectNote")}</span>
            ) : activeProc.route === "hop1" && !activeProc.isFallback && onBypassProcess ? (
              <button
                type="button"
                className="fc-btn outlined sm"
                disabled={busy}
                onClick={() => onBypassProcess(activeProc.name)}
              >
                {t("conn.bypassProcess")}
              </button>
            ) : null}
            {!activeProc.isFallback && onInspectProcess && (
              <button
                type="button"
                className="fc-btn tonal sm"
                onClick={() => onInspectProcess(activeProc.name)}
              >
                {t("conn.viewDetails")}
              </button>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
