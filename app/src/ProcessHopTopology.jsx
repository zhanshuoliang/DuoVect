import { useEffect, useMemo, useRef, useState } from "react";

const FALLBACK_PROCESS = "System / Socket";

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

export function ProcessHopTopology({
  mode = "topo",
  connections = [],
  overview,
  pinnedDisplay,
  resolvedTheme = "dark",
  fmtBytes,
  busy = false,
  onBypassProcess,
  t,
}) {
  const [selectedProc, setSelectedProc] = useState(null);
  const [hoveredProc, setHoveredProc] = useState(null);
  const stageRef = useRef(null);
  const canvasRef = useRef(null);
  const procRefs = useRef({});
  const h1Ref = useRef(null);
  const directHubRef = useRef(null);
  const h2Ref = useRef(null);

  const isDark = resolvedTheme !== "light";
  const isTripped = overview?.gate?.state === "tripped";
  const activeRelay = overview?.store?.activeRelay || "Hop 1 Relay";
  const activeExitName = overview?.store?.activeExitName || "Static Exit";
  const exitIpLabel = pinnedDisplay && pinnedDisplay !== "—" ? pinnedDisplay : activeExitName;

  const processes = useMemo(() => {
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
    return Array.from(map.values())
      .sort((a, b) => b.bytes - a.bytes || b.count - a.count)
      .slice(0, 8);
  }, [connections]);

  const activeName = hoveredProc || selectedProc;
  const activeProc = useMemo(
    () => processes.find((p) => p.name === activeName) || null,
    [processes, activeName],
  );

  // Clear stale selection if process disappears
  useEffect(() => {
    if (selectedProc && !processes.some((p) => p.name === selectedProc)) {
      setSelectedProc(null);
    }
  }, [processes, selectedProc]);

  // Animated 60fps Bezier particle flow engine for "topo" mode
  useEffect(() => {
    if (mode !== "topo" || processes.length === 0) return undefined;
    const stage = stageRef.current;
    const canvas = canvasRef.current;
    if (!stage || !canvas) return undefined;

    const ctx = canvas.getContext("2d");
    if (!ctx) return undefined;

    const reducedMotion =
      typeof window !== "undefined" &&
      window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches;

    let rafId = 0;
    let width = 0;
    let height = 0;
    let dpr = 1;
    let links = [];
    let particles = [];
    let lastTime = performance.now();

    const relPoint = (el, side) => {
      if (!el) return null;
      const sr = stage.getBoundingClientRect();
      const er = el.getBoundingClientRect();
      return {
        x: side === "right" ? er.right - sr.left : er.left - sr.left,
        y: er.top - sr.top + er.height / 2,
      };
    };

    const cubicAt = (p0, c1, c2, p3, tVal) => {
      const mt = 1 - tVal;
      return {
        x: mt * mt * mt * p0.x + 3 * mt * mt * tVal * c1.x + 3 * mt * tVal * tVal * c2.x + tVal * tVal * tVal * p3.x,
        y: mt * mt * mt * p0.y + 3 * mt * mt * tVal * c1.y + 3 * mt * tVal * tVal * c2.y + tVal * tVal * tVal * p3.y,
      };
    };

    const rebuildGeometry = () => {
      const sr = stage.getBoundingClientRect();
      width = Math.max(1, sr.width);
      height = Math.max(1, sr.height);
      dpr = Math.min(2, window.devicePixelRatio || 1);
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

      const h1L = relPoint(h1Ref.current, "left");
      const h1R = relPoint(h1Ref.current, "right");
      const drL = relPoint(directHubRef.current, "left");
      const h2L = relPoint(h2Ref.current, "left");

      const nextLinks = [];
      let hasHop2 = false;

      for (const proc of processes) {
        const el = procRefs.current[proc.name];
        const pR = relPoint(el, "right");
        if (!pR) continue;
        const target = proc.route === "direct" ? drL : h1L;
        if (!target) continue;
        const dx = Math.max(40, Math.abs(target.x - pR.x) * 0.52);
        nextLinks.push({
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

      if (hasHop2 && h1R && h2L) {
        const dx = Math.max(40, Math.abs(h2L.x - h1R.x) * 0.52);
        nextLinks.push({
          proc: "__bridge__",
          route: isTripped ? "reject" : "hop2",
          isBridge: true,
          bytes: 1,
          p0: h1R,
          c1: { x: h1R.x + dx, y: h1R.y },
          c2: { x: h2L.x - dx, y: h2L.y },
          p3: h2L,
        });
      }

      links = nextLinks;

      // Seed particles proportionally to link volume
      const nextParticles = [];
      const maxBytes = Math.max(1, ...processes.map((p) => p.bytes));
      links.forEach((lnk, li) => {
        const count = lnk.isBridge ? 3 : Math.max(1, Math.min(3, Math.ceil((lnk.bytes / maxBytes) * 3)));
        for (let i = 0; i < count; i += 1) {
          nextParticles.push({
            linkIndex: li,
            t: (i / count + Math.random() * 0.12) % 1,
            speed: lnk.isBridge ? 0.34 : 0.24 + Math.min(0.28, (lnk.bytes / maxBytes) * 0.24),
          });
        }
      });
      particles = nextParticles;
    };

    const drawFrame = (now) => {
      const dt = Math.min(0.05, Math.max(0.001, (now - lastTime) / 1000));
      lastTime = now;
      ctx.clearRect(0, 0, width, height);

      const baseStroke = isDark ? "rgba(148, 163, 184, 0.15)" : "rgba(15, 23, 42, 0.09)";

      // Base curves
      for (const lnk of links) {
        const isHighlighted =
          !activeName ||
          lnk.proc === activeName ||
          (lnk.isBridge && activeProc?.route === "hop2");
        const color = routeColor(lnk.route, isDark);

        ctx.save();
        ctx.beginPath();
        ctx.moveTo(lnk.p0.x, lnk.p0.y);
        ctx.bezierCurveTo(lnk.c1.x, lnk.c1.y, lnk.c2.x, lnk.c2.y, lnk.p3.x, lnk.p3.y);

        if (lnk.isBridge && isTripped) {
          ctx.setLineDash([6, 6]);
          ctx.strokeStyle = color;
          ctx.globalAlpha = isHighlighted ? 0.85 : 0.35;
          ctx.lineWidth = 2;
        } else {
          ctx.strokeStyle = isHighlighted && activeName ? color : baseStroke;
          ctx.globalAlpha = activeName ? (isHighlighted ? 0.72 : 0.18) : (lnk.isBridge ? 0.5 : 1);
          ctx.lineWidth = isHighlighted && activeName ? 2.2 : lnk.isBridge ? 2 : 1.4;
        }
        ctx.stroke();
        ctx.restore();

        // Draw cut marker on tripped bridge
        if (lnk.isBridge && isTripped) {
          const mid = cubicAt(lnk.p0, lnk.c1, lnk.c2, lnk.p3, 0.5);
          ctx.save();
          ctx.fillStyle = routeColor("reject", isDark);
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
        for (const pt of particles) {
          const lnk = links[pt.linkIndex];
          if (!lnk) continue;
          if (lnk.isBridge && isTripped) continue;
          pt.t = (pt.t + dt * pt.speed) % 1;
          const isHighlighted =
            !activeName ||
            lnk.proc === activeName ||
            (lnk.isBridge && activeProc?.route === "hop2");
          if (activeName && !isHighlighted) continue;

          const pos = cubicAt(lnk.p0, lnk.c1, lnk.c2, lnk.p3, pt.t);
          const color = routeColor(lnk.route, isDark);

          // Trailing comet dot
          const tailPos = cubicAt(lnk.p0, lnk.c1, lnk.c2, lnk.p3, Math.max(0, pt.t - 0.035));
          ctx.save();
          ctx.strokeStyle = color;
          ctx.lineWidth = activeName ? 2.6 : 2;
          ctx.globalAlpha = activeName ? 0.65 : 0.4;
          ctx.lineCap = "round";
          ctx.beginPath();
          ctx.moveTo(tailPos.x, tailPos.y);
          ctx.lineTo(pos.x, pos.y);
          ctx.stroke();

          ctx.shadowColor = color;
          ctx.shadowBlur = activeName ? 12 : 8;
          ctx.fillStyle = color;
          ctx.globalAlpha = 0.96;
          ctx.beginPath();
          ctx.arc(pos.x, pos.y, activeName ? 3.2 : 2.5, 0, Math.PI * 2);
          ctx.fill();
          ctx.restore();
        }
        rafId = requestAnimationFrame(drawFrame);
      }
    };

    rebuildGeometry();
    rafId = requestAnimationFrame(drawFrame);

    const ro = new ResizeObserver(() => {
      rebuildGeometry();
      if (reducedMotion) drawFrame(performance.now());
    });
    ro.observe(stage);

    return () => {
      cancelAnimationFrame(rafId);
      ro.disconnect();
    };
  }, [mode, processes, isDark, isTripped, activeName, activeProc?.route]);

  if (processes.length === 0) {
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

  const hasAnyHop2 = processes.some((p) => p.route === "hop2");
  const hasAnyHop1 = processes.some((p) => p.route === "hop1");
  const hasAnyDirect = processes.some((p) => p.route === "direct");

  const h1Dim = Boolean(activeProc && activeProc.route === "direct");
  const drDim = Boolean(activeProc && activeProc.route !== "direct");
  const h2Dim = Boolean(activeProc && activeProc.route !== "hop2");

  if (mode === "cards") {
    return (
      <div className="dv-hc-grid">
        {processes.map((proc) => {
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
                  {fmtBytes(proc.bytes)}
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
          );
        })}
      </div>
    );
  }

  return (
    <div className="dv-topo-card">
      <div className="dv-topo-head">
        <span className="dv-topo-title">{t("conn.viewTopo")}</span>
        <span className="dv-topo-hint">{t("conn.topoHint")}</span>
      </div>

      <div className="dv-topo-stage" ref={stageRef}>
        <canvas ref={canvasRef} className="dv-topo-canvas" />

        {/* Column 1: Active Processes */}
        <div className="dv-topo-col">
          {processes.map((proc) => {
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
                  {fmtBytes(proc.bytes)}
                </span>
              </button>
            );
          })}
        </div>

        <div className="dv-topo-gap" />

        {/* Column 2: Hop 1 Relay & DIRECT */}
        <div className="dv-topo-col dv-topo-col-hubs">
          <div
            ref={h1Ref}
            className={`dv-topo-hub hop1 ${h1Dim || (!activeProc && !hasAnyHop1 && !hasAnyHop2) ? "dim" : ""}`}
          >
            <span className="dv-topo-hub-badge" style={{ color: routeColor("hop1", isDark) }}>
              HOP 1 · RELAY
            </span>
            <div className="dv-topo-hub-title">{activeRelay}</div>
            <div className="dv-topo-hub-sub">{t("conn.hop1")}</div>
          </div>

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
          </div>
        </div>
      )}
    </div>
  );
}
