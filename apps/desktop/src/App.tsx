import { useCallback, useEffect, useState } from 'react';
import { isTauri } from '@tauri-apps/api/core';
import {
  getActiveScans,
  getLastScan,
  getRuntimeStatus,
  getScanReport,
  listNotifications,
  ollamaDiscover,
  readableApiError,
  startLocalSession,
  startScanJob,
  takePendingScanTarget,
  type NotificationItem,
  type OllamaModelInfo,
  type RuntimeStatus,
  type ScanMode,
  type ScanProgress,
  type ScanReport,
} from './api';
import { AssistantDock } from './components/AssistantDock';
import { BellIcon, BrandCrayonMark, NavIcon } from './components/Icons';
import { PRIMARY_NAV, resolveRouteFromHash, routeToHash, type NavId } from './screens';
import { ActivityView } from './views/ActivityView';
import { DashboardView } from './views/DashboardView';
import { FirewallView } from './views/FirewallView';
import { PrivacyView } from './views/PrivacyView';
import { ProtectionView } from './views/ProtectionView';
import { ScanView } from './views/ScanView';
import { SettingsView, type ThemeChoice } from './views/SettingsView';
import { UtilitiesView } from './views/UtilitiesView';

const THEME_STORAGE_KEY = 'shieldplus-theme';
const LANG_STORAGE_KEY = 'shieldplus-language';

function readTheme(): ThemeChoice {
  try {
    const saved = localStorage.getItem(THEME_STORAGE_KEY);
    return saved === 'light' || saved === 'dark' ? saved : 'system';
  } catch {
    return 'system';
  }
}

function readLanguage(): 'en' | 'id' {
  try {
    return localStorage.getItem(LANG_STORAGE_KEY) === 'id' ? 'id' : 'en';
  } catch {
    return 'en';
  }
}

function resolvedTheme(choice: ThemeChoice): 'light' | 'dark' {
  return choice === 'system'
    ? (window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light')
    : choice;
}

export function App() {
  const [route, setRoute] = useState(() => resolveRouteFromHash(window.location.hash));
  const [theme, setTheme] = useState<ThemeChoice>(readTheme);
  const [language, setLanguage] = useState<'en' | 'id'>(readLanguage);

  const isDesktopRuntime = isTauri();
  const [runtimeStatus, setRuntimeStatus] = useState<RuntimeStatus | null>(null);
  const [lastScan, setLastScan] = useState<ScanReport | null>(null);
  const [activeReport, setActiveReport] = useState<ScanReport | null>(null);
  const [activeScans, setActiveScans] = useState<ScanProgress[]>([]);
  const [scanHistoryRev, setScanHistoryRev] = useState(0);
  const [startingService, setStartingService] = useState(false);
  const [globalError, setGlobalError] = useState<string | null>(null);
  const [pendingTarget, setPendingTarget] = useState<string | null>(null);
  const [notifications, setNotifications] = useState<NotificationItem[]>([]);
  const [aiModel, setAiModel] = useState<string | null>(() => {
    try {
      return localStorage.getItem('shieldplus-ai-model');
    } catch {
      return null;
    }
  });
  const [allowCloud, setAllowCloud] = useState<boolean>(() => {
    try {
      return localStorage.getItem('shieldplus-ai-cloud') === 'true';
    } catch {
      return false;
    }
  });
  const [ollamaHealthy, setOllamaHealthy] = useState(false);
  const [ollamaModels, setOllamaModels] = useState<OllamaModelInfo[]>([]);

  const handleAiConfigChange = useCallback((model: string | null, nextCloud: boolean) => {
    setAiModel(model);
    setAllowCloud(nextCloud);
    try {
      if (model) localStorage.setItem('shieldplus-ai-model', model);
      localStorage.setItem('shieldplus-ai-cloud', String(nextCloud));
    } catch {
      /* ignore storage errors */
    }
  }, []);

  const refreshOllamaState = useCallback(async () => {
    if (!isDesktopRuntime) return;
    try {
      const ol = await ollamaDiscover(allowCloud);
      setOllamaHealthy(ol.installState === 'healthy');
      const allModels = allowCloud ? [...ol.localModels, ...ol.cloudModels] : ol.localModels;
      setOllamaModels(allModels);
      const savedStillValid = aiModel && allModels.some((m) => m.name === aiModel);
      if (!savedStillValid) {
        const nextModel = ol.activeModel ?? ol.recommendedDefaultModel;
        if (nextModel) setAiModel(nextModel);
      }
    } catch {
      setOllamaHealthy(false);
      setOllamaModels([]);
    }
  }, [isDesktopRuntime, allowCloud, aiModel]);

  const connected =
    isDesktopRuntime &&
    runtimeStatus !== null &&
    (runtimeStatus.serviceConnection === 'scmRunning' ||
      runtimeStatus.serviceConnection === 'localSession');

  const navigate = useCallback((nav: NavId, tab?: string) => {
    window.location.hash = routeToHash(nav, tab);
    setRoute({ nav, tab });
  }, []);

  const refreshBackend = useCallback(async () => {
    if (!isDesktopRuntime) return;
    try {
      const status = await getRuntimeStatus();
      setRuntimeStatus(status);
      void refreshOllamaState();
      if (
        status.serviceConnection === 'scmRunning' ||
        status.serviceConnection === 'localSession'
      ) {
        const [last, activeList, ntfs] = await Promise.all([
          getLastScan().catch(() => null),
          getActiveScans().catch(() => []),
          listNotifications().catch(() => []),
        ]);
        setLastScan(last);
        setActiveScans(activeList);
        setNotifications(ntfs);
      }
    } catch (reason) {
      setGlobalError(readableApiError(reason, 'Unable to reach desktop service status.'));
    }
  }, [isDesktopRuntime, refreshOllamaState]);

  useEffect(() => {
    const sync = () => setRoute(resolveRouteFromHash(window.location.hash));
    if (!window.location.hash) window.location.hash = '#/dashboard';
    window.addEventListener('hashchange', sync);
    sync();
    return () => window.removeEventListener('hashchange', sync);
  }, []);

  useEffect(() => {
    document.documentElement.dataset.theme = resolvedTheme(theme);
    try {
      localStorage.setItem(THEME_STORAGE_KEY, theme);
    } catch {
      // Safe fallback when storage is disabled.
    }
  }, [theme]);

  useEffect(() => {
    try {
      localStorage.setItem(LANG_STORAGE_KEY, language);
    } catch {
      // Safe fallback when storage is disabled.
    }
  }, [language]);

  useEffect(() => {
    if (!isDesktopRuntime) return;
    let cancelled = false;
    void ollamaDiscover(allowCloud)
      .then((ol) => {
        if (cancelled) return;
        setOllamaHealthy(ol.installState === 'healthy');
        const allModels = allowCloud ? [...ol.localModels, ...ol.cloudModels] : ol.localModels;
        setOllamaModels(allModels);
        setAiModel((prev) => {
          if (prev && allModels.some((m) => m.name === prev)) return prev;
          return ol.activeModel ?? ol.recommendedDefaultModel ?? prev;
        });
      })
      .catch(() => {
        if (!cancelled) {
          setOllamaHealthy(false);
          setOllamaModels([]);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [isDesktopRuntime, allowCloud]);

  useEffect(() => {
    if (!isDesktopRuntime) return;
    let cancelled = false;
    const hydrateConnected = (status: RuntimeStatus) => {
      if (cancelled) return;
      setRuntimeStatus(status);
      if (
        status.serviceConnection === 'scmRunning' ||
        status.serviceConnection === 'localSession'
      ) {
        void getLastScan().then((last) => { if (!cancelled) setLastScan(last); }).catch(() => {});
        void getActiveScans().then((list) => { if (!cancelled) setActiveScans(list); }).catch(() => {});
        void listNotifications().then((ntfs) => { if (!cancelled) setNotifications(ntfs); }).catch(() => {});
      }
    };
    void getRuntimeStatus()
      .then(async (status) => {
        if (cancelled) return;
        if (
          status.serviceConnection === 'scmRunning' ||
          status.serviceConnection === 'localSession'
        ) {
          hydrateConnected(status);
          return;
        }
        setRuntimeStatus(status);
        try {
          const started = await startLocalSession();
          hydrateConnected(started);
        } catch {
          /* user can retry manually from Dashboard */
        }
      })
      .catch((reason: unknown) => {
        if (!cancelled) setGlobalError(readableApiError(reason, 'Unable to reach desktop service status.'));
      });
    void takePendingScanTarget().then((target) => {
      if (!cancelled && target) {
        setPendingTarget(target);
        navigate('scan', 'run');
      }
    });
    let unlistenNav: (() => void) | undefined;
    let unlistenScanDone: (() => void) | undefined;
    void import('@tauri-apps/api/event').then(({ listen }) => {
      void listen<string>('shieldplus://navigate', (event) => {
        const target = event.payload.replace(/^\//, '');
        if (target === 'scan') navigate('scan', 'run');
        else navigate('dashboard');
      }).then((fn) => {
        if (cancelled) fn();
        else unlistenNav = fn;
      });
      void listen<string>('shieldplus://scan-finished', (event) => {
        if (cancelled) return;
        const jobId = event.payload;
        setActiveScans((prev) => prev.filter((item) => item.jobId !== jobId));
        setScanHistoryRev((r) => r + 1);
        void getScanReport(jobId)
          .then((rep) => {
            if (cancelled || !rep) return;
            setActiveReport(rep);
            setLastScan(rep);
          })
          .catch(() => {});
        void refreshBackend();
      }).then((fn) => {
        if (cancelled) fn();
        else unlistenScanDone = fn;
      });
    });
    return () => {
      cancelled = true;
      if (unlistenNav) unlistenNav();
      if (unlistenScanDone) unlistenScanDone();
    };
  }, [isDesktopRuntime, navigate, refreshBackend]);

  useEffect(() => {
    if (!isDesktopRuntime || !connected || activeScans.length === 0) return;
    const timer = window.setInterval(() => {
      void getActiveScans()
        .then((list) => {
          setActiveScans((prev) => {
            if (prev.length > list.length) {
              const activeIds = new Set(list.map((p) => p.jobId));
              for (const old of prev) {
                if (!activeIds.has(old.jobId)) {
                  setScanHistoryRev((r) => r + 1);
                  void getScanReport(old.jobId)
                    .then((rep) => {
                      if (rep) {
                        setActiveReport(rep);
                        setLastScan(rep);
                      }
                    })
                    .catch(() => {});
                }
              }
            }
            return list;
          });
        })
        .catch(() => {});
    }, 450);
    return () => window.clearInterval(timer);
  }, [isDesktopRuntime, connected, activeScans.length]);

  const handleStartLocalService = async () => {
    setStartingService(true);
    setGlobalError(null);
    try {
      const status = await startLocalSession();
      setRuntimeStatus(status);
      await refreshBackend();
    } catch (reason) {
      setGlobalError(readableApiError(reason, 'Unable to start local protection service.'));
    } finally {
      setStartingService(false);
    }
  };

  const upsertProgress = useCallback((progress: ScanProgress) => {
    const isTerminal =
      progress.status === 'completed' ||
      progress.status === 'partial' ||
      progress.status === 'cancelled' ||
      progress.status === 'failed';
    setActiveScans((prev) => {
      if (isTerminal) {
        return prev.filter((item) => item.jobId !== progress.jobId);
      }
      const idx = prev.findIndex((item) => item.jobId === progress.jobId);
      if (idx === -1) return [progress, ...prev];
      const next = [...prev];
      next[idx] = progress;
      return next;
    });
  }, []);

  const handleRunScan = async (mode: ScanMode, targets: string[], useSmartCache: boolean) => {
    setGlobalError(null);
    navigate('scan', 'run');
    try {
      const initial = await startScanJob({ mode, targets, useSmartCache }, upsertProgress);
      upsertProgress(initial);
    } catch (reason) {
      setGlobalError(readableApiError(reason, 'Unable to start scan job.'));
    }
  };

  const activeNavItem = PRIMARY_NAV.find((item) => item.id === route.nav) ?? PRIMARY_NAV[0];
  const pageTitle = language === 'id' ? activeNavItem.labelId : activeNavItem.label;
  const unreadCount = notifications.filter((n) => !n.read).length;

  const elevSuffix = runtimeStatus?.serviceElevated ? ' · Administrator' : '';
  const footerRight = !isDesktopRuntime
    ? (language === 'id' ? 'Pratinjau peramban' : 'Browser preview')
    : connected
      ? `${language === 'id' ? 'Layanan lokal terhubung' : 'Protection service connected'}${elevSuffix}`
      : (language === 'id' ? 'Layanan belum terhubung' : 'Service not connected');

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="brand-lockup">
          <BrandCrayonMark size={22} />
          <span>ShieldPlus</span>
        </div>
      </header>

      <div className="workspace">
        <nav className="sidebar" aria-label="Primary navigation">
          {PRIMARY_NAV.map((item) => {
            const isActive = item.id === route.nav;
            return (
              <button
                key={item.id}
                type="button"
                className={`nav-item${isActive ? ' active' : ''}`}
                aria-current={isActive ? 'page' : undefined}
                onClick={() => navigate(item.id)}
              >
                <NavIcon id={item.id} size={17} />
                <span>{language === 'id' ? item.labelId : item.label}</span>
              </button>
            );
          })}
        </nav>

        <main className="main-surface">
          <div className="page-header">
            <h1 className="page-title">{pageTitle}</h1>
            <button
              type="button"
              className="icon-btn"
              aria-label="Notifications"
              title="Notifications"
              onClick={() => navigate('activity', 'notifications')}
            >
              <BellIcon size={18} />
              {unreadCount > 0 ? <span className="bell-dot" aria-hidden="true" /> : null}
            </button>
          </div>

          {globalError ? (
            <div className="inline-alert error" role="alert">
              {globalError}
            </div>
          ) : null}

          {route.nav === 'dashboard' ? (
            <DashboardView
              status={runtimeStatus}
              lastScan={lastScan}
              connected={connected}
              isDesktopRuntime={isDesktopRuntime}
              startingService={startingService}
              activeScanCount={activeScans.length}
              language={language}
              onStartService={() => void handleStartLocalService()}
              onLaunchScan={(m) => void handleRunScan(m, [], false)}
              onNavigate={navigate}
            />
          ) : null}

          {route.nav === 'protection' ? (
            <ProtectionView
              connected={connected}
              activeTab={route.tab}
              onTabChange={(t) => navigate('protection', t)}
              onStatusChanged={() => void refreshBackend()}
            />
          ) : null}

          {route.nav === 'scan' ? (
            <ScanView
              key={pendingTarget ?? 'scan-view'}
              connected={connected}
              activeTab={route.tab}
              onTabChange={(t) => navigate('scan', t)}
              initialCustomTarget={pendingTarget}
              activeScans={activeScans}
              activeReport={activeReport}
              lastSavedScan={lastScan}
              scanHistoryRevision={scanHistoryRev}
              language={language}
              onSelectReport={(rep) => setActiveReport(rep)}
              onRunScan={(m, targets, smart) => void handleRunScan(m, targets, smart)}
              onRefreshScans={() => void refreshBackend()}
            />
          ) : null}

          {route.nav === 'firewall' ? (
            <FirewallView
              connected={connected}
              activeTab={route.tab}
              onTabChange={(t) => navigate('firewall', t)}
            />
          ) : null}

          {route.nav === 'privacy' ? (
            <PrivacyView
              connected={connected}
              activeTab={route.tab}
              onTabChange={(t) => navigate('privacy', t)}
            />
          ) : null}

          {route.nav === 'utilities' ? (
            <UtilitiesView
              connected={connected}
              activeTab={route.tab}
              language={language}
              onTabChange={(t) => navigate('utilities', t)}
            />
          ) : null}

          {route.nav === 'activity' ? (
            <ActivityView
              connected={connected}
              activeTab={route.tab}
              onTabChange={(t) => navigate('activity', t)}
              onNavigate={navigate}
              onRefreshNotifications={() => void refreshBackend()}
            />
          ) : null}

          {route.nav === 'settings' ? (
            <SettingsView
              connected={connected}
              theme={theme}
              language={language}
              selectedModel={aiModel}
              allowCloud={allowCloud}
              onThemeChange={setTheme}
              onLanguageChange={setLanguage}
              onAiConfigChange={handleAiConfigChange}
            />
          ) : null}
        </main>
      </div>

      <AssistantDock
        language={language}
        selectedModel={aiModel}
        availableModels={ollamaModels}
        allowCloud={allowCloud}
        ollamaHealthy={ollamaHealthy}
        onSelectModel={(model) => handleAiConfigChange(model, allowCloud)}
        onRefreshOllama={() => void refreshOllamaState()}
        onNavigate={navigate}
        onRefreshStatus={() => void refreshBackend()}
      />

      <footer className="app-footer">
        <span>ShieldPlus</span>
        <span>{footerRight}</span>
      </footer>
    </div>
  );
}
export default App;
