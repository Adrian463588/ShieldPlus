import { useCallback, useEffect, useState } from 'react';
import {
  getDiagnostics,
  getSettings,
  ollamaCancelActive,
  ollamaDiscover,
  ollamaProbeCloud,
  ollamaPullModel,
  readableApiError,
  updateSettings,
  type AppSettings,
  type DiagnosticsSnapshot,
  type OllamaCloudState,
  type OllamaDiscoveryStatus,
  type OllamaPullProgress,
} from '../api';

export type ThemeChoice = 'system' | 'light' | 'dark';

export function SettingsView({
  connected,
  theme,
  language,
  selectedModel,
  allowCloud,
  onThemeChange,
  onLanguageChange,
  onAiConfigChange,
}: {
  connected: boolean;
  theme: ThemeChoice;
  language: 'en' | 'id';
  selectedModel: string | null;
  allowCloud: boolean;
  onThemeChange: (next: ThemeChoice) => void;
  onLanguageChange: (next: 'en' | 'id') => void;
  onAiConfigChange: (model: string | null, allowCloud: boolean) => void;
}) {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [diagnostics, setDiagnostics] = useState<DiagnosticsSnapshot | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ollama, setOllama] = useState<OllamaDiscoveryStatus | null>(null);
  const [ollamaBusy, setOllamaBusy] = useState(false);
  const [pullTag, setPullTag] = useState('gemma4:e2b');
  const [pullConsent, setPullConsent] = useState(false);
  const [pullProg, setPullProg] = useState<OllamaPullProgress | null>(null);
  const [cloudProbe, setCloudProbe] = useState<{ state: OllamaCloudState; detail: string } | null>(null);

  const refreshOllama = useCallback(async () => {
    setOllamaBusy(true);
    try {
      const status = await ollamaDiscover(allowCloud);
      setOllama(status);
      if (!selectedModel && status.activeModel) {
        onAiConfigChange(status.activeModel, allowCloud);
      }
    } catch (reason) {
      setError(readableApiError(reason, 'Ollama loopback discovery failed.'));
    } finally {
      setOllamaBusy(false);
    }
  }, [allowCloud, onAiConfigChange, selectedModel]);

  useEffect(() => {
    let cancelled = false;
    void ollamaDiscover(allowCloud)
      .then((status) => {
        if (!cancelled) {
          setOllama(status);
          if (!selectedModel && status.activeModel) {
            onAiConfigChange(status.activeModel, allowCloud);
          }
        }
      })
      .catch(() => {
        /* local discovery stays optional on initial mount */
      });
    return () => {
      cancelled = true;
    };
  }, [allowCloud, onAiConfigChange, selectedModel]);

  const reload = useCallback(() => {
    if (!connected) return;
    setError(null);
    void Promise.all([getSettings(), getDiagnostics()])
      .then(([s, d]) => {
        setSettings(s);
        setDiagnostics(d);
      })
      .catch((reason: unknown) => {
        setError(readableApiError(reason, 'Unable to read service settings.'));
      });
  }, [connected]);

  useEffect(() => {
    if (!connected) return;
    let cancelled = false;
    void Promise.all([getSettings(), getDiagnostics()])
      .then(([s, d]) => {
        if (!cancelled) {
          setSettings(s);
          setDiagnostics(d);
          setError(null);
        }
      })
      .catch((reason: unknown) => {
        if (!cancelled) setError(readableApiError(reason, 'Unable to read service settings.'));
      });
    return () => {
      cancelled = true;
    };
  }, [connected]);

  const applyPatch = async (patch: Partial<Omit<AppSettings, 'revision'>>) => {
    if (!settings) return;
    setError(null);
    try {
      setSettings(await updateSettings(patch, settings.revision));
    } catch (reason) {
      setError(readableApiError(reason, 'Settings changed concurrently; reload and retry.'));
    }
  };

  return (
    <div>
      {error ? <div className="inline-alert error" role="alert">{error}</div> : null}

      <section className="surface-panel">
        <h2 className="panel-title">Appearance &amp; language</h2>
        <div className="form-grid" style={{ marginTop: 12 }}>
          <div className="field">
            <label htmlFor="set-theme">Theme</label>
            <select
              id="set-theme"
              className="select"
              value={theme}
              onChange={(e) => {
                const next = e.target.value as ThemeChoice;
                onThemeChange(next);
                if (settings) void applyPatch({ theme: next });
              }}
            >
              <option value="system">System default</option>
              <option value="light">Light</option>
              <option value="dark">Dark</option>
            </select>
          </div>
          <div className="field">
            <label htmlFor="set-lang">Language</label>
            <select
              id="set-lang"
              className="select"
              value={language}
              onChange={(e) => {
                const next = e.target.value as 'en' | 'id';
                onLanguageChange(next);
                if (settings) void applyPatch({ language: next });
              }}
            >
              <option value="en">English</option>
              <option value="id">Bahasa Indonesia</option>
            </select>
          </div>
        </div>
      </section>

      <section className="surface-panel">
        <h2 className="panel-title">Background &amp; scan behavior</h2>
        {!connected || !settings ? (
          <p className="muted-note">
            Connect to the protection service on Dashboard to modify persistent scan and tray settings.
          </p>
        ) : (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 6, marginTop: 8 }}>
            <label className="checkbox-row">
              <input
                type="checkbox"
                checked={settings.closeToTray}
                onChange={(e) => void applyPatch({ closeToTray: e.target.checked })}
              />
              <span>Minimize to system tray when window closes</span>
            </label>
            <label className="checkbox-row">
              <input
                type="checkbox"
                checked={settings.autoQuarantine}
                onChange={(e) => void applyPatch({ autoQuarantine: e.target.checked })}
              />
              <span>Automatically quarantine confirmed scan detections</span>
            </label>
            <label className="checkbox-row">
              <input
                type="checkbox"
                checked={settings.smartScanEnabled}
                onChange={(e) => void applyPatch({ smartScanEnabled: e.target.checked })}
              />
              <span>Cache clean unchanged files to accelerate Smart scans</span>
            </label>
          </div>
        )}
      </section>

      <section className="surface-panel">
        <div className="panel-header">
          <div>
            <h2 className="panel-title">Diagnostics &amp; About</h2>
            <p className="muted-note">Technical runtime details, database schema version, and recent errors (redacted).</p>
          </div>
          {connected ? (
            <button type="button" className="btn btn-compact" onClick={reload}>
              Refresh
            </button>
          ) : null}
        </div>
        {connected && diagnostics ? (
          <div className="kv-list">
            <div className="kv-key">Service mode</div>
            <div className="kv-val">{diagnostics.serviceMode} (PID {diagnostics.servicePid ?? '—'})</div>
            <div className="kv-key">IPC endpoint</div>
            <div className="kv-val"><code>{diagnostics.pipeName}</code></div>
            <div className="kv-key">Database (redacted)</div>
            <div className="kv-val"><code>{diagnostics.databasePathRedacted}</code> (v{diagnostics.schemaVersion})</div>
            <div className="kv-key">ClamAV engine</div>
            <div className="kv-val">
              {diagnostics.clamavVersion ?? 'Unavailable'}
              {diagnostics.clamavDbVersion ? ` (DB ${diagnostics.clamavDbVersion})` : ''}
            </div>
            <div className="kv-key">YARA-X ruleset</div>
            <div className="kv-val">{diagnostics.yaraGeneration ?? 'Unavailable'}</div>
            <div className="kv-key">Recent errors</div>
            <div className="kv-val">
              {diagnostics.recentErrors.length > 0 ? diagnostics.recentErrors.join(' | ') : 'None recorded'}
            </div>
          </div>
        ) : (
          <p className="muted-note">Local-first Windows security suite. Microsoft Defender stays enabled unless you configure policies separately.</p>
        )}
      </section>

      <section className="surface-panel">
        <div className="panel-header">
          <div>
            <h2 className="panel-title">Local AI Assistant (Ollama)</h2>
            <p className="muted-note">
              Reuses existing local Ollama models on <code>127.0.0.1:11434</code> without login or mandatory downloads.
            </p>
          </div>
          <button type="button" className="btn btn-compact" disabled={ollamaBusy} onClick={() => void refreshOllama()}>
            {ollamaBusy ? 'Checking...' : 'Detect Ollama'}
          </button>
        </div>

        {ollama ? (
          <div className="kv-list" style={{ marginBottom: 14 }}>
            <div className="kv-key">Runtime state</div>
            <div className="kv-val">
              <span className={`badge ${ollama.installState === 'healthy' ? 'badge-healthy' : 'badge-warning'}`}>
                {ollama.installState}
              </span>{' '}
              {ollama.version ? `v${ollama.version}` : ollama.lastError ?? ''}
            </div>
            <div className="kv-key">Detected binary / store</div>
            <div className="kv-val">
              <code>{ollama.binaryPath ?? 'Not found in PATH'}</code>
              {ollama.modelsDirOverride ? ` · OLLAMA_MODELS=${ollama.modelsDirOverride}` : ''}
            </div>
            <div className="kv-key">Active local model</div>
            <div className="kv-val">
              {ollama.localModels.length > 0 ? (
                <select
                  aria-label="Select local Ollama model"
                  className="select"
                  value={selectedModel ?? ollama.activeModel ?? ollama.recommendedDefaultModel}
                  onChange={(e) => onAiConfigChange(e.target.value, allowCloud)}
                >
                  {ollama.localModels.map((m) => (
                    <option key={m.name} value={m.name}>
                      {m.name} ({m.compatibility})
                    </option>
                  ))}
                  {allowCloud
                    ? ollama.cloudModels.map((m) => (
                        <option key={m.name} value={m.name}>
                          {m.name} (cloud chat-only)
                        </option>
                      ))
                    : null}
                </select>
              ) : (
                'No local models detected'
              )}
            </div>
          </div>
        ) : null}

        <div className="form-grid" style={{ marginBottom: 14 }}>
          <div className="field">
            <label htmlFor="ollama-pull-tag">Optional model pull (requires consent)</label>
            <input
              id="ollama-pull-tag"
              className="input"
              value={pullTag}
              onChange={(e) => setPullTag(e.target.value)}
              placeholder="gemma4:e2b"
            />
          </div>
          <label className="check-row" style={{ alignSelf: 'end', paddingBottom: 8 }}>
            <input type="checkbox" checked={pullConsent} onChange={(e) => setPullConsent(e.target.checked)} />
            <span>I consent to download this model from Ollama</span>
          </label>
          <div className="row-actions" style={{ alignSelf: 'end' }}>
            <button
              type="button"
              className="btn"
              disabled={!pullConsent || !pullTag.trim()}
              onClick={async () => {
                setError(null);
                try {
                  await ollamaPullModel(pullTag.trim(), true, setPullProg);
                  await refreshOllama();
                } catch (reason) {
                  setError(readableApiError(reason, 'Model download failed.'));
                }
              }}
            >
              Download model
            </button>
            {pullProg && !pullProg.done ? (
              <button type="button" className="btn btn-danger" onClick={() => void ollamaCancelActive()}>
                Cancel
              </button>
            ) : null}
          </div>
        </div>
        {pullProg ? (
          <p className="muted-note" style={{ marginBottom: 10 }}>
            Pull {pullProg.model}: {pullProg.status} ({pullProg.completedBytes} / {pullProg.totalBytes} bytes)
          </p>
        ) : null}

        <div className="surface-panel" style={{ padding: 12 }}>
          <label className="check-row">
            <input
              type="checkbox"
              checked={allowCloud}
              onChange={(e) => onAiConfigChange(selectedModel, e.target.checked)}
            />
            <span>Enable opt-in Cloud Ollama models (chat &amp; explanations only; local host mutations stay blocked)</span>
          </label>
          {allowCloud ? (
            <div className="row-actions" style={{ marginTop: 10 }}>
              <button
                type="button"
                className="btn btn-compact"
                onClick={async () => {
                  const target =
                    ollama?.cloudModels[0]?.name ?? selectedModel ?? 'gemma4:latest';
                  const [state, detail] = await ollamaProbeCloud(target, true);
                  setCloudProbe({ state, detail });
                }}
              >
                Verify Cloud Sign-In
              </button>
              {cloudProbe ? <span className="muted-note">{cloudProbe.state}: {cloudProbe.detail}</span> : null}
            </div>
          ) : null}
        </div>
      </section>
    </div>
  );
}
