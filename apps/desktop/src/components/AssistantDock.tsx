import { useEffect, useRef, useState } from 'react';
import {
  assistantChat,
  assistantExecuteAction,
  ollamaCancelActive,
  ollamaWarmModel,
  readableApiError,
  type AssistantActionResult,
  type AssistantIntentProposal,
  type AssistantStreamEvent,
  type OllamaModelInfo,
} from '../api';
import type { NavId } from '../screens';

type ChatMessage = {
  id: string;
  role: 'user' | 'assistant';
  text: string;
  proposal?: AssistantIntentProposal | null;
  fallbackNotice?: string | null;
  policyBlockedReason?: string | null;
  usedModel?: string | null;
  usedCloud?: boolean;
  latencyMs?: number | null;
  executionResult?: AssistantActionResult | null;
};

const QUICK_CHIPS_EN = [
  { label: 'Quick scan', prompt: 'Run a quick scan' },
  { label: 'Firewall status', prompt: 'Check firewall status' },
  { label: 'Cleanup preview', prompt: 'Preview cleanup for temporary files' },
  { label: 'Hardware health', prompt: 'Check hardware CPU, RAM, and GPU status' },
];

const QUICK_CHIPS_ID = [
  { label: 'Pindai cepat', prompt: 'Jalankan pindai cepat sekarang' },
  { label: 'Status firewall', prompt: 'Periksa status firewall' },
  { label: 'Pratinjau bersih', prompt: 'Periksa pembersihan file sementara' },
  { label: 'Kesehatan hardware', prompt: 'Periksa status perangkat keras CPU, RAM, dan GPU' },
];

function routeForAction(kind: AssistantIntentProposal['kind']): { nav: NavId; tab?: string } | null {
  switch (kind) {
    case 'startQuickScan':
    case 'startFullScan':
    case 'startCustomScan':
    case 'cancelActiveScan':
    case 'getLastScan':
      return { nav: 'scan', tab: 'run' };
    case 'runFreshclamUpdate':
    case 'getUpdateStatus':
      return { nav: 'scan', tab: 'updates' };
    case 'getNetworkOverview':
      return { nav: 'firewall', tab: 'rules' };
    case 'previewCleanup':
    case 'executeCleanup':
    case 'emptyRecycleBin':
      return { nav: 'utilities', tab: 'cleanup' };
    case 'getStorageAnalysis':
      return { nav: 'utilities', tab: 'storage' };
    case 'getStartupItems':
    case 'setStartupItemEnabled':
      return { nav: 'utilities', tab: 'startup' };
    case 'getHardwareMetrics':
    case 'getInstalledSoftware':
      return { nav: 'utilities', tab: 'hardware' };
    case 'checkWindowsUpdates':
      return { nav: 'utilities', tab: 'updates' };
    case 'approveIntegrityBaseline':
    case 'checkIntegrityBaselines':
    case 'getAdvancedSecurityOverview':
      return { nav: 'protection', tab: 'advanced' };
    case 'getProtectionOverview':
      return { nav: 'protection', tab: 'monitoring' };
    default:
      return null;
  }
}

export function AssistantDock({
  language,
  selectedModel,
  availableModels = [],
  allowCloud,
  ollamaHealthy,
  onSelectModel,
  onRefreshOllama,
  onNavigate,
  onRefreshStatus,
}: {
  language: 'en' | 'id';
  selectedModel: string | null;
  availableModels?: OllamaModelInfo[];
  allowCloud: boolean;
  ollamaHealthy: boolean;
  onSelectModel?: (model: string) => void;
  onRefreshOllama?: () => void;
  onNavigate: (nav: NavId, tab?: string) => void;
  onRefreshStatus: () => void;
}) {
  const [open, setOpen] = useState(false);
  const [input, setInput] = useState('');
  const [streaming, setStreaming] = useState(false);
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [error, setError] = useState<string | null>(null);
  const launcherRef = useRef<HTMLButtonElement | null>(null);
  const inputRef = useRef<HTMLInputElement | null>(null);
  const logRef = useRef<HTMLDivElement | null>(null);
  const msgCounterRef = useRef(0);
  const lastWarmedRef = useRef<string | null>(null);

  const chips = language === 'id' ? QUICK_CHIPS_ID : QUICK_CHIPS_EN;

  useEffect(() => {
    if (logRef.current) {
      logRef.current.scrollTop = logRef.current.scrollHeight;
    }
  }, [messages, streaming]);

  useEffect(() => {
    if (!open || !ollamaHealthy || !selectedModel) return;
    if (lastWarmedRef.current === selectedModel) return;
    lastWarmedRef.current = selectedModel;
    void ollamaWarmModel(selectedModel).catch(() => {
      if (lastWarmedRef.current === selectedModel) {
        lastWarmedRef.current = null;
      }
    });
  }, [open, ollamaHealthy, selectedModel]);

  useEffect(() => {
    if (!open) return;
    if (onRefreshOllama) onRefreshOllama();
    inputRef.current?.focus();
    const onKey = (ev: KeyboardEvent) => {
      if (ev.key === 'Escape') {
        setOpen(false);
        launcherRef.current?.focus();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open, onRefreshOllama]);

  const sendPrompt = async (promptText: string) => {
    const trimmed = promptText.trim();
    if (!trimmed || streaming) return;
    setError(null);
    setInput('');
    msgCounterRef.current += 1;
    const userMsg: ChatMessage = { id: `u-${msgCounterRef.current}`, role: 'user', text: trimmed };
    msgCounterRef.current += 1;
    const assistantId = `a-${msgCounterRef.current}`;
    const recentTurns = messages.slice(-6).map((m) => ({ role: m.role, content: m.text }));
    setMessages((prev) => [...prev, userMsg, { id: assistantId, role: 'assistant', text: '' }]);
    setStreaming(true);

    let receivedDelta = false;
    const handleStream = (ev: AssistantStreamEvent) => {
      if (ev.tokenDelta) receivedDelta = true;
      setMessages((prev) =>
        prev.map((item) =>
          item.id === assistantId
            ? {
                ...item,
                text: ev.tokenDelta ? item.text + ev.tokenDelta : item.text,
                proposal: ev.proposedAction ?? item.proposal,
                fallbackNotice: ev.fallbackNotice ?? item.fallbackNotice,
                policyBlockedReason: ev.policyBlockedReason ?? item.policyBlockedReason,
                usedModel: ev.usedModel ?? item.usedModel,
                usedCloud: ev.usedCloud,
                latencyMs: ev.latencyMs ?? item.latencyMs,
              }
            : item,
        ),
      );
    };

    try {
      const doneEvent = await assistantChat(
        {
          message: trimmed,
          language,
          model: selectedModel,
          allowCloud,
          maxContextTokens: 3072,
          recentTurns,
        },
        handleStream,
      );
      setMessages((prev) =>
        prev.map((item) =>
          item.id === assistantId
            ? {
                ...item,
                text: item.text || (!receivedDelta && doneEvent.tokenDelta ? doneEvent.tokenDelta : item.text),
                proposal: doneEvent.proposedAction ?? item.proposal,
                fallbackNotice: doneEvent.fallbackNotice ?? item.fallbackNotice,
                policyBlockedReason: doneEvent.policyBlockedReason ?? item.policyBlockedReason,
                usedModel: doneEvent.usedModel ?? item.usedModel,
                usedCloud: doneEvent.usedCloud,
                latencyMs: doneEvent.latencyMs ?? item.latencyMs,
              }
            : item,
        ),
      );
      if (
        doneEvent.proposedAction &&
        !doneEvent.proposedAction.requiresConfirmation &&
        !(doneEvent.usedCloud && doneEvent.proposedAction.blockedInCloudMode)
      ) {
        const execRes = await assistantExecuteAction(
          { action: doneEvent.proposedAction, userConfirmed: false },
          doneEvent.usedCloud,
        );
        setMessages((prev) =>
          prev.map((item) =>
            item.id === assistantId
              ? { ...item, text: item.text || execRes.summary, executionResult: execRes }
              : item,
          ),
        );
        onRefreshStatus();
      }
    } catch (reason) {
      if (!receivedDelta) {
        setMessages((prev) => prev.filter((item) => item.id !== assistantId));
      }
      setError(readableApiError(reason, language === 'id' ? 'Asisten AI gagal merespons.' : 'Assistant failed to respond.'));
    } finally {
      setStreaming(false);
    }
  };

  const confirmAndExecute = async (msgId: string, proposal: AssistantIntentProposal, usedCloud: boolean) => {
    setError(null);
    try {
      const res = await assistantExecuteAction(
        { action: proposal, userConfirmed: true },
        usedCloud || allowCloud,
      );
      setMessages((prev) =>
        prev.map((m) => (m.id === msgId ? { ...m, executionResult: res } : m)),
      );
      onRefreshStatus();
      const target = routeForAction(proposal.kind);
      if (target) onNavigate(target.nav, target.tab);
    } catch (reason) {
      setError(readableApiError(reason, 'Action execution failed.'));
    }
  };

  return (
    <>
      <button
        ref={launcherRef}
        type="button"
        className="assistant-fab"
        aria-expanded={open}
        aria-controls="shieldplus-assistant-drawer"
        aria-label={language === 'id' ? 'Buka Asisten ShieldPlus' : 'Open ShieldPlus Assistant'}
        onClick={() => setOpen((v) => !v)}
      >
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
          <path d="M12 3l1.9 4.6L18.5 9.5l-4.6 1.9L12 16l-1.9-4.6L5.5 9.5l4.6-1.9L12 3z" />
          <path d="M19 16l.8 2 2 .8-2 .8-.8 2-.8-2-2-.8 2-.8.8-2z" />
        </svg>
        <span>{language === 'id' ? 'Asisten' : 'Assistant'}</span>
        <span className={`assistant-status-dot ${ollamaHealthy ? 'ready' : 'fallback'}`} aria-hidden="true" />
      </button>

      {open ? (
        <aside
          id="shieldplus-assistant-drawer"
          className="assistant-drawer"
          role="dialog"
          aria-modal="false"
          aria-label={language === 'id' ? 'Asisten ShieldPlus' : 'ShieldPlus Assistant'}
        >
          <div className="assistant-drawer-header">
            <div style={{ minWidth: 0, flex: 1 }}>
              <strong>{language === 'id' ? 'Asisten ShieldPlus' : 'ShieldPlus Assistant'}</strong>
              <p className="assistant-subtitle">
                {ollamaHealthy
                  ? `${selectedModel ?? 'gemma4:e2b'}${allowCloud ? ' · Cloud enabled (chat-only)' : ' · Local'}`
                  : language === 'id'
                    ? 'Mode aman offline (Ollama tidak aktif)'
                    : 'Safe local intent matching (Ollama off)'}
              </p>
              {ollamaHealthy && availableModels.length > 0 && onSelectModel ? (
                <select
                  aria-label={language === 'id' ? 'Pilih model AI' : 'Select AI model'}
                  className="select"
                  style={{ marginTop: 6, padding: '4px 8px', fontSize: 12 }}
                  value={selectedModel ?? availableModels[0].name}
                  disabled={streaming}
                  onChange={(e) => onSelectModel(e.target.value)}
                >
                  {availableModels.map((m) => (
                    <option key={m.name} value={m.name}>
                      {m.name}{m.isCloud ? ' (cloud)' : ''}
                    </option>
                  ))}
                </select>
              ) : null}
            </div>
            <div className="row-actions">
              {onRefreshOllama ? (
                <button
                  type="button"
                  className="btn btn-compact"
                  title={language === 'id' ? 'Deteksi ulang Ollama' : 'Refresh Ollama status'}
                  onClick={() => onRefreshOllama()}
                >
                  ↻
                </button>
              ) : null}
              <button
                type="button"
                className="btn btn-compact"
                onClick={() => {
                  setOpen(false);
                  onNavigate('settings');
                }}
              >
                {language === 'id' ? 'Model' : 'Setup'}
              </button>
              <button
                type="button"
                className="btn btn-compact"
                aria-label="Close Assistant"
                onClick={() => {
                  setOpen(false);
                  launcherRef.current?.focus();
                }}
              >
                ×
              </button>
            </div>
          </div>

          <div ref={logRef} className="assistant-messages" role="log" aria-live="polite">
            {messages.length === 0 ? (
              <div className="assistant-empty">
                <p>
                  {language === 'id'
                    ? 'Tanyakan status keamanan atau minta tindakan seperti pindai cepat, pratinjau bersih, atau cek hardware.'
                    : 'Ask about Windows security or request safe actions like Quick Scan, cleanup preview, or hardware status.'}
                </p>
                <div className="chip-row">
                  {chips.map((c) => (
                    <button
                      key={c.label}
                      type="button"
                      className="btn btn-compact"
                      onClick={() => void sendPrompt(c.prompt)}
                    >
                      {c.label}
                    </button>
                  ))}
                </div>
              </div>
            ) : (
              messages.map((m) => (
                <div key={m.id} className={`assistant-msg ${m.role}`}>
                  <div className="assistant-msg-bubble">
                    {m.text ||
                      (m.role === 'assistant' && streaming
                        ? language === 'id'
                          ? 'Menyiapkan respons AI lokal...'
                          : 'Preparing local AI response...'
                        : '')}
                  </div>
                  {m.fallbackNotice ? (
                    <div className="inline-alert info">{m.fallbackNotice}</div>
                  ) : null}
                  {m.policyBlockedReason ? (
                    <div className="inline-alert error" role="alert">{m.policyBlockedReason}</div>
                  ) : null}
                  {m.proposal ? (
                    <div className="assistant-proposal-card">
                      <div className="kv-key">{m.proposal.kind}</div>
                      <p style={{ margin: '4px 0 8px' }}>{m.proposal.summary}</p>
                      {m.proposal.targetPaths.length > 0 ? (
                        <p className="muted-note" style={{ marginBottom: 8 }}>
                          <code>{m.proposal.targetPaths.join(', ')}</code>
                        </p>
                      ) : null}
                      {m.executionResult ? (
                        <div className="inline-alert info">
                          {m.executionResult.summary}
                        </div>
                      ) : m.proposal.requiresConfirmation ? (
                        <div className="row-actions">
                          <button
                            type="button"
                            className="btn btn-compact btn-primary"
                            disabled={allowCloud && m.proposal.blockedInCloudMode}
                            onClick={() => void confirmAndExecute(m.id, m.proposal!, Boolean(m.usedCloud))}
                          >
                            {language === 'id' ? 'Konfirmasi & Jalankan' : 'Confirm & Run'}
                          </button>
                          <button
                            type="button"
                            className="btn btn-compact"
                            onClick={() =>
                              setMessages((prev) =>
                                prev.map((x) => (x.id === m.id ? { ...x, proposal: null } : x)),
                              )
                            }
                          >
                            {language === 'id' ? 'Batal' : 'Dismiss'}
                          </button>
                        </div>
                      ) : null}
                    </div>
                  ) : null}
                  {m.role === 'assistant' && (m.usedModel || m.latencyMs != null) ? (
                    <span className="assistant-meta">
                      {m.usedModel ?? 'local-rules'} {m.latencyMs != null ? `· ${m.latencyMs} ms` : ''}
                    </span>
                  ) : null}
                </div>
              ))
            )}
          </div>

          {error ? <div className="inline-alert error" role="alert" style={{ margin: '0 12px 8px' }}>{error}</div> : null}

          <form
            className="assistant-input-bar"
            onSubmit={(e) => {
              e.preventDefault();
              void sendPrompt(input);
            }}
          >
            <input
              ref={inputRef}
              className="input"
              value={input}
              onChange={(e) => setInput(e.target.value)}
              placeholder={language === 'id' ? 'Tulis perintah atau pertanyaan...' : 'Ask ShieldPlus or type an action...'}
              aria-label={language === 'id' ? 'Pesan asisten' : 'Assistant message'}
            />
            {streaming ? (
              <button type="button" className="btn btn-compact btn-danger" onClick={() => void ollamaCancelActive()}>
                {language === 'id' ? 'Henti' : 'Stop'}
              </button>
            ) : (
              <button type="submit" className="btn btn-compact btn-primary" disabled={!input.trim()}>
                {language === 'id' ? 'Kirim' : 'Send'}
              </button>
            )}
          </form>
        </aside>
      ) : null}
    </>
  );
}
