import { useState } from "react";
import { IconKey, IconRefresh } from "@tabler/icons-react";

function fmtTokens(n) {
  const num = Number(n) || 0;
  if (num >= 100_000_000) return `${(num / 100_000_000).toFixed(2)}亿`;
  if (num >= 10_000) return `${(num / 10_000).toFixed(num >= 1_000_000 ? 1 : 2)}万`;
  return num.toLocaleString();
}

function fmtExact(n) {
  return (Number(n) || 0).toLocaleString();
}

function fmtResetCountdown(iso) {
  if (!iso) return "—";
  const target = Date.parse(iso);
  if (!Number.isFinite(target)) return "—";
  const diffSec = Math.max(0, Math.floor((target - Date.now()) / 1000));
  if (diffSec === 0) return "即将重置";
  const d = Math.floor(diffSec / 86400);
  const h = Math.floor((diffSec % 86400) / 3600);
  const m = Math.floor((diffSec % 3600) / 60);
  if (d > 0) return `${d}d ${h}h`;
  if (h > 0) return `${h}h ${m}m`;
  return `${Math.max(1, m)}m`;
}

function fmtDuration(mins) {
  const m = Number(mins) || 0;
  if (m >= 60) return `${Math.floor(m / 60)}h ${m % 60}m`;
  return `${m}m`;
}

function providerBarClass(id, low) {
  if (low) return "err";
  if (id === "volcengine") return "ve";
  if (id === "antigravity") return "ag";
  return "cx";
}

export function AiQuotaPage({
  quotaSnap,
  range,
  onRangeChange,
  loading,
  onRefresh,
  volcengineConfigured,
  volcengineAkHint,
  onSaveVolcengine,
  busy,
  t,
}) {
  const [akOpen, setAkOpen] = useState(false);
  const [akInput, setAkInput] = useState("");
  const [skInput, setSkInput] = useState("");

  const totalTokens = quotaSnap?.totalTokens || 0;
  const inputTokens = quotaSnap?.inputTokens || 0;
  const cachedTokens = quotaSnap?.cachedTokens || 0;
  const outputTokens = quotaSnap?.outputTokens || 0;
  const cacheHitPct = quotaSnap?.cacheHitPct || 0;
  const messages = quotaSnap?.messages || 0;
  const activeMinutes = quotaSnap?.activeMinutes || 0;
  const tpm = quotaSnap?.tpm || 0;
  const trend = quotaSnap?.trend7d || [];
  const providers = quotaSnap?.providers || [];

  const nonCacheIn = Math.max(0, inputTokens - cachedTokens);
  const barSum = Math.max(1, nonCacheIn + cachedTokens + outputTokens);
  const maxTrend = Math.max(1, ...trend.map((d) => (d.codex || 0) + (d.antigravity || 0) + (d.volcengine || 0)));

  const handleSave = async () => {
    if (!akInput.trim() || !skInput.trim()) return;
    await onSaveVolcengine(akInput.trim(), skInput.trim());
    setAkInput("");
    setSkInput("");
    setAkOpen(false);
  };

  return (
    <div className="dv-quota-page">
      <div className="fc-page-head" style={{ flexWrap: "wrap", gap: 12 }}>
        <h1 className="fc-page-title">{t("quota.title")}</h1>
        <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
          <div className="fc-settings-tabs" role="tablist">
            {[
              ["today", t("quota.rangeToday")],
              ["7d", t("quota.range7d")],
              ["30d", t("quota.range30d")],
              ["all", t("quota.rangeAll")],
            ].map(([id, label]) => (
              <button
                key={id}
                type="button"
                role="tab"
                aria-selected={range === id}
                className={`fc-settings-tab ${range === id ? "active" : ""}`}
                onClick={() => onRangeChange(id)}
              >
                {label}
              </button>
            ))}
          </div>
          <button
            type="button"
            className="fc-btn tonal sm"
            onClick={() => setAkOpen((v) => !v)}
          >
            <IconKey size={14} stroke={1.9} />
            <span>{t("quota.configVe")}</span>
          </button>
          <button
            type="button"
            className="fc-btn filled sm"
            disabled={loading}
            onClick={() => onRefresh(true)}
          >
            <IconRefresh size={14} stroke={2} className={loading ? "spin" : ""} />
            <span>{t("logs.refresh")}</span>
          </button>
        </div>
      </div>

      {akOpen && (
        <div className="dv-quota-ak-drawer">
          <div className="dv-quota-eyebrow">
            <span>{t("quota.veDrawerTitle")}</span>
            {volcengineConfigured && (
              <span style={{ color: "var(--m3-ok)" }} className="mono">
                {volcengineAkHint || t("quota.veSaved")}
              </span>
            )}
          </div>
          <div className="dv-quota-ak-grid">
            <input
              className="m3-input mono"
              type="password"
              placeholder={volcengineConfigured ? volcengineAkHint || "Access Key" : "Access Key (AK)"}
              value={akInput}
              onChange={(e) => setAkInput(e.target.value)}
            />
            <input
              className="m3-input mono"
              type="password"
              placeholder={volcengineConfigured ? "••••••••（留空保持不变）" : "Secret Key (SK)"}
              value={skInput}
              onChange={(e) => setSkInput(e.target.value)}
            />
            <button
              type="button"
              className="fc-btn filled sm"
              disabled={busy || !akInput.trim() || !skInput.trim()}
              onClick={() => void handleSave()}
            >
              {t("quota.veSaveBtn")}
            </button>
            <button
              type="button"
              className="fc-btn tonal sm"
              onClick={() => setAkOpen(false)}
            >
              {t("common.cancel")}
            </button>
          </div>
        </div>
      )}

      {/* Row 1: Hero TOTAL TOKENS + Live TPM */}
      <div className="dv-quota-row-top">
        <div className="fc-card dv-quota-card">
          <div className="dv-quota-eyebrow">
            <span>TOTAL TOKENS</span>
            <span className="mono">
              {t("quota.cacheHit")} <strong style={{ color: "var(--m3-ok)" }}>{cacheHitPct}%</strong>
            </span>
          </div>
          <div className="dv-quota-hero-row">
            <div>
              <div className="dv-quota-hero-val">
                <span className="dv-quota-hero-num">{fmtExact(totalTokens)}</span>
                <span className="dv-quota-hero-approx">≈ {fmtTokens(totalTokens)}</span>
              </div>
              <div className="dv-quota-hero-sub mono">
                Codex · Antigravity · Volcengine
              </div>
            </div>
            <div className="dv-quota-side-stats">
              <div>
                <div className="dv-quota-mini-val">{fmtExact(messages)}</div>
                <div className="dv-quota-mini-lbl">{t("quota.messages")}</div>
              </div>
              <div>
                <div className="dv-quota-mini-val">{fmtDuration(activeMinutes)}</div>
                <div className="dv-quota-mini-lbl">{t("quota.activeTime")}</div>
              </div>
            </div>
          </div>
          <div className="dv-quota-stacked-bar">
            <div style={{ width: `${(nonCacheIn / barSum) * 100}%`, background: "#2dd4bf" }} />
            <div style={{ width: `${(cachedTokens / barSum) * 100}%`, background: "var(--m3-ok)" }} />
            <div style={{ width: `${(outputTokens / barSum) * 100}%`, background: "#f59e0b" }} />
          </div>
          <div className="dv-quota-legend mono">
            <span><i className="dv-qdot" style={{ background: "#2dd4bf" }} />{t("quota.input")} {fmtTokens(nonCacheIn)}</span>
            <span><i className="dv-qdot" style={{ background: "var(--m3-ok)" }} />{t("quota.cached")} {fmtTokens(cachedTokens)}</span>
            <span><i className="dv-qdot" style={{ background: "#f59e0b" }} />{t("quota.output")} {fmtTokens(outputTokens)}</span>
          </div>
        </div>

        <div className="fc-card dv-quota-card">
          <div className="dv-quota-eyebrow">
            <span>{t("quota.tpmTitle")}</span>
            <span className="dv-quota-live-dot">
              <i className="dv-qdot" style={{ background: "var(--m3-ok)" }} />
              {loading ? t("quota.syncing") : t("quota.localOnly")}
            </span>
          </div>
          <div style={{ display: "flex", alignItems: "baseline", gap: 8 }}>
            <span className="dv-quota-tpm-num">{fmtTokens(tpm)}</span>
            <span className="dv-quota-mini-lbl">tokens / min</span>
          </div>
          <svg className="dv-quota-spark" viewBox="0 0 260 54" preserveAspectRatio="none">
            <defs>
              <linearGradient id="dvQuotaSpark" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stopColor="#2dd4bf" stopOpacity="0.3" />
                <stop offset="100%" stopColor="#2dd4bf" stopOpacity="0" />
              </linearGradient>
            </defs>
            {(() => {
              const pts = trend.length ? trend.map((d) => (d.codex || 0) + (d.antigravity || 0) + (d.volcengine || 0)) : [0, 0, 0, 0, 0, 0, 0];
              const mx = Math.max(1, ...pts);
              const coords = pts.map((val, i) => {
                const x = (i / Math.max(1, pts.length - 1)) * 260;
                const y = 48 - (val / mx) * 38;
                return `${x.toFixed(1)},${y.toFixed(1)}`;
              });
              const line = `M ${coords.join(" L ")}`;
              const area = `${line} L 260,54 L 0,54 Z`;
              return (
                <>
                  <path d={area} fill="url(#dvQuotaSpark)" />
                  <path d={line} fill="none" stroke="#2dd4bf" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
                </>
              );
            })()}
          </svg>
          <div className="dv-quota-legend mono" style={{ justifyContent: "space-between" }}>
            <span>Codex JSONL</span>
            <span>agy usage</span>
          </div>
        </div>
      </div>

      {/* Row 2: Clean 7-Day Trend + 3-Provider Breakdown | Quota Panel */}
      <div className="dv-quota-row-mid">
        <div className="fc-card dv-quota-card">
          <div className="dv-quota-eyebrow">
            <span>{t("quota.trend7d")}</span>
            <div style={{ display: "flex", gap: 12, textTransform: "none", letterSpacing: 0 }}>
              <span><i className="dv-qdot" style={{ background: "#2dd4bf" }} />Codex</span>
              <span><i className="dv-qdot" style={{ background: "#3b82f6" }} />Antigravity</span>
              <span><i className="dv-qdot" style={{ background: "#2563eb" }} />{t("quota.volcengineShort")}</span>
            </div>
          </div>

          <div className="dv-trend-chart">
            <div className="dv-trend-gridline" style={{ top: "18%" }} />
            <div className="dv-trend-gridline" style={{ top: "48%" }} />
            <div className="dv-trend-gridline" style={{ top: "78%" }} />
            {trend.map((d) => {
              const sum = (d.codex || 0) + (d.antigravity || 0) + (d.volcengine || 0);
              const hPx = sum > 0 ? Math.max(8, Math.round((sum / maxTrend) * 116)) : 3;
              const safeSum = Math.max(1, sum);
              return (
                <div key={d.day} className="dv-trend-col">
                  <span className="dv-trend-tip mono">{fmtTokens(sum)}</span>
                  <div className="dv-trend-stack" style={{ height: `${hPx}px` }}>
                    <div style={{ height: `${((d.codex || 0) / safeSum) * 100}%`, background: "#2dd4bf" }} />
                    <div style={{ height: `${((d.antigravity || 0) / safeSum) * 100}%`, background: "#3b82f6" }} />
                    <div style={{ height: `${((d.volcengine || 0) / safeSum) * 100}%`, background: "#2563eb" }} />
                  </div>
                  <span className="dv-trend-day">{d.day}</span>
                </div>
              );
            })}
          </div>

          <div className="dv-prov-dist">
            {providers.map((p) => {
              const share = totalTokens > 0 ? Math.round((p.totalTokens / totalTokens) * 100) : 0;
              const dotColor = p.id === "volcengine" ? "#2563eb" : p.id === "antigravity" ? "#3b82f6" : "#2dd4bf";
              return (
                <div key={p.id} className="dv-prov-dist-row">
                  <div className="dv-prov-dist-name">
                    <i className="dv-qdot" style={{ background: dotColor }} />
                    <span>{p.id === "volcengine" ? t("quota.volcengineShort") : p.name}</span>
                  </div>
                  <div className="dv-q-track">
                    <div className={`dv-q-fill ${providerBarClass(p.id, false)}`} style={{ width: `${share}%` }} />
                  </div>
                  <span className="dv-prov-dist-val mono">{p.totalTokens > 0 ? fmtTokens(p.totalTokens) : "—"}</span>
                  <span className="dv-prov-dist-share mono">{p.totalTokens > 0 ? `${share}%` : "—"}</span>
                </div>
              );
            })}
          </div>
        </div>

        <div className="fc-card dv-quota-card">
          <div className="dv-quota-eyebrow">
            <span>{t("quota.panelTitle")}</span>
            <span>{t("quota.remaining")}</span>
          </div>

          {providers.map((p) => (
            <div key={p.id} className="dv-provider-block">
              <div className="dv-provider-head">
                <span>{p.name}</span>
                <span className="dv-provider-plan">{p.plan}</span>
              </div>
              {p.windows && p.windows.length > 0 ? (
                p.windows.map((w) => (
                  <div key={w.label} className="dv-q-row">
                    <span className="dv-q-label">{w.label}</span>
                    <span className="dv-q-reset mono">{fmtResetCountdown(w.resetsAt)}</span>
                    <div className="dv-q-track">
                      <div
                        className={`dv-q-fill ${providerBarClass(p.id, w.low)}`}
                        style={{ width: `${Math.max(2, w.remainingPct)}%` }}
                      />
                    </div>
                    <span className={`dv-q-pct mono ${w.low ? "err" : ""}`}>{w.remainingPct}%</span>
                  </div>
                ))
              ) : (
                <div className="dv-quota-empty-row">
                  {p.error || (p.id === "volcengine" ? t("quota.veUnconfigured") : t("quota.noData"))}
                </div>
              )}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
