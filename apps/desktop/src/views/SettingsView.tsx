import { useCallback, useEffect, useState } from 'react';
import {
  getDiagnostics,
  getSettings,
  readableApiError,
  updateSettings,
  type AppSettings,
  type DiagnosticsSnapshot,
} from '../api';

export type ThemeChoice = 'system' | 'light' | 'dark';

export function SettingsView({
  connected,
  theme,
  language,
  onThemeChange,
  onLanguageChange,
}: {
  connected: boolean;
  theme: ThemeChoice;
  language: 'en' | 'id';
  onThemeChange: (next: ThemeChoice) => void;
  onLanguageChange: (next: 'en' | 'id') => void;
}) {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [diagnostics, setDiagnostics] = useState<DiagnosticsSnapshot | null>(null);
  const [error, setError] = useState<string | null>(null);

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
    </div>
  );
}
