import { useEffect, useRef, useState, type FormEvent } from 'react';
import { readableApiError } from '../api';
import {
  assistantShortcut,
  cancelOllamaChat,
  chatWithOllama,
  getOllamaInventory,
  type AssistantAction,
  type ChatMessage,
  type OllamaInventory,
} from '../assistantApi';
import { formatBytes } from '../views/format';
import './assistant.css';

const labels: Record<AssistantAction, [string, string]> = {
  quickScan: ['Quick scan', 'Pindai cepat'],
  fullScan: ['Full scan', 'Pindai penuh'],
  smartScan: ['Smart scan', 'Pindai cerdas'],
  customScan: ['Choose scan targets', 'Pilih target pemindaian'],
  scanStatus: ['Review scan and controls', 'Lihat status dan kontrol pemindaian'],
  lastReport: ['Latest scan report', 'Laporan pemindaian terakhir'],
  cleanup: ['Review cleanup', 'Tinjau pembersihan'],
  storage: ['Storage analysis', 'Analisis penyimpanan'],
  definitions: ['Antivirus definition updates', 'Pembaruan definisi antivirus'],
  windowsUpdates: ['Windows Update', 'Pembaruan Windows'],
  drivers: ['Driver inventory', 'Daftar driver'],
  deviceHealth: ['Protection status', 'Status perlindungan'],
};

const scanActions: ReadonlySet<AssistantAction> = new Set(['quickScan', 'fullScan', 'smartScan']);
const scanScope: Partial<Record<AssistantAction, [string, string]>> = {
  quickScan: ['Check the usual high-risk locations.', 'Periksa lokasi yang biasanya berisiko tinggi.'],
  fullScan: ['Check accessible files on local fixed drives.', 'Periksa file yang dapat diakses di drive lokal tetap.'],
  smartScan: ['Check accessible files using the scan cache.', 'Periksa file yang dapat diakses menggunakan cache pemindaian.'],
};
const encoder = new TextEncoder();

function localHistory(history: ChatMessage[], next: ChatMessage): ChatMessage[] {
  const result = [next];
  let bytes = encoder.encode(next.content).length;
  for (let i = history.length - 2; i >= 0 && result.length < 9; i -= 2) {
    const user = history[i];
    const assistant = history[i + 1];
    if (user.role !== 'user' || assistant.role !== 'assistant') break;
    bytes += encoder.encode(user.content).length + encoder.encode(assistant.content).length;
    if (bytes > 4096) break;
    result.unshift(user, assistant);
  }
  return result;
}

type Props = {
  desktop: boolean;
  language: 'en' | 'id';
  scanAvailable: boolean;
  onAction: (action: AssistantAction) => void;
};

export function AssistantPanel({ desktop, language, scanAvailable, onAction }: Props) {
  const id = language === 'id';
  const localize = (en: string, indo: string) => id ? indo : en;
  const name = localize('Assistant', 'Asisten');
  const launcher = useRef<HTMLButtonElement>(null);
  const closeButton = useRef<HTMLButtonElement>(null);
  const log = useRef<HTMLDivElement>(null);
  const activeRequest = useRef<string | null>(null);
  const [open, setOpen] = useState(false);
  const [loading, setLoading] = useState(false);
  const [inventory, setInventory] = useState<OllamaInventory | null>(null);
  const [model, setModel] = useState('');
  const [input, setInput] = useState('');
  const [history, setHistory] = useState<ChatMessage[]>([]);
  const [stream, setStream] = useState('');
  const [pending, setPending] = useState(false);
  const [allowCloud, setAllowCloud] = useState(false);
  const [proposal, setProposal] = useState<AssistantAction | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const selected = inventory?.models.find((item) => item.name === model);

  useEffect(() => {
    if (open) closeButton.current?.focus();
  }, [open]);

  useEffect(() => {
    const viewport = log.current;
    if (viewport) viewport.scrollTop = viewport.scrollHeight;
  }, [history, stream, open]);

  async function refresh() {
    setLoading(true);
    setProblem(null);
    try {
      const result = await getOllamaInventory();
      setInventory(result);
      const preferred = result.models.filter((item) => !item.cloud).sort((left, right) => left.size - right.size)[0];
      setModel((current) => result.models.some((item) => item.name === current)
        ? current : (preferred?.name ?? ''));
    } catch (reason) {
      setInventory(null);
      setProblem(readableApiError(reason, 'Unable to read the Ollama model inventory.'));
    } finally {
      setLoading(false);
    }
  }

  function dismiss() {
    setOpen(false);
    launcher.current?.focus();
  }

  function choose(action: AssistantAction) {
    setNotice(null);
    setProposal(action);
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const content = input.trim();
    if (!content || activeRequest.current) return;
    if (encoder.encode(content).length > 4096) {
      setProblem(localize('Shorten your message and try again.', 'Persingkat pesan lalu coba lagi.'));
      return;
    }
    const requestId = crypto.randomUUID();
    activeRequest.current = requestId;
    setPending(true);
    setProblem(null);
    setNotice(null);
    setProposal(null);
    setStream('');
    try {
      const shortcut = await assistantShortcut(content);
      if (shortcut) {
        setProposal(shortcut);
        setInput('');
        return;
      }
      if (!selected || (selected.cloud && !allowCloud)) {
        setProblem(localize('Choose a model and approve cloud use if needed.', 'Pilih model dan setujui penggunaan cloud bila diperlukan.'));
        return;
      }
      const entry: ChatMessage = { role: 'user', content };
      const messages = selected.cloud ? [entry] : localHistory(history, entry);
      setInput('');
      setAllowCloud(false);
      let answer = '';
      let action: AssistantAction | null = null;
      const done = await chatWithOllama(
        { id: requestId, model: selected.name, cloudConsent: selected.cloud, messages },
        (chunk) => {
          if (activeRequest.current !== requestId) return;
          if (chunk.type === 'proposal') {
            action = chunk.value;
          } else {
            answer += chunk.value;
            setStream(answer);
          }
        },
      );
      if (!done) {
        setNotice(localize('Reply stopped.', 'Balasan dihentikan.'));
        setInput(content);
        return;
      }
      setProposal(action);
      if (answer.trim()) {
        const reply: ChatMessage = { role: 'assistant', content: answer };
        setHistory((previous) => [...previous, entry, reply].slice(-24));
      }
    } catch (reason) {
      setInput(content);
      setProblem(readableApiError(reason, 'Unable to complete the assistant request.'));
    } finally {
      activeRequest.current = null;
      setStream('');
      setPending(false);
    }
  }

  async function stop() {
    if (!activeRequest.current) return;
    try {
      await cancelOllamaChat(activeRequest.current);
    } catch (reason) {
      setProblem(readableApiError(reason, 'Unable to stop the reply.'));
    }
  }

  if (!desktop) return null;

  return (
    <div className="assistant-dock">
      <button
        type="button"
        className="btn assistant-launcher"
        ref={launcher}
        aria-expanded={open}
        aria-controls="local-assistant"
        onClick={() => {
          if (open) {
            dismiss();
          } else {
            setOpen(true);
            if (!inventory && !loading) void refresh();
          }
        }}
      >{name}</button>
      <aside
        id="local-assistant"
        className="assistant-panel"
        aria-labelledby="assistant-heading"
        hidden={!open}
        onKeyDown={(event) => {
          if (event.key === 'Escape') {
            event.stopPropagation();
            dismiss();
          }
        }}
      >
        <header className="assistant-row">
          <h2 id="assistant-heading">{name}</h2>
          <button type="button" className="btn" ref={closeButton} onClick={dismiss}>
            {localize('Close', 'Tutup')}
          </button>
        </header>
        <div className="assistant-model">
          <label htmlFor="ollama-model">{localize('Ollama model', 'Model Ollama')}</label>
          <div className="assistant-row">
            <select
              id="ollama-model"
              value={model}
              disabled={loading || pending || !inventory?.models.length}
              onChange={(event) => {
                setModel(event.target.value);
                setAllowCloud(false);
                setHistory([]);
                setProposal(null);
              }}
            >
              <option value="">{localize('Choose a model', 'Pilih model')}</option>
              {inventory?.models.map((item) => (
                <option key={item.name} value={item.name}>
                  {item.name} · {item.cloud ? 'Cloud' : 'Local'}
                </option>
              ))}
            </select>
            <button type="button" className="btn" disabled={loading || pending} onClick={() => void refresh()}>
              {localize('Refresh', 'Muat ulang')}
            </button>
          </div>
          {loading ? <p className="assistant-meta" role="status">{localize('Finding Ollama…', 'Mencari Ollama…')}</p> : null}
          {inventory && !inventory.version && !loading ? (
            <p className="assistant-meta">
              {inventory.installationDetected
                ? localize('Open Ollama, then refresh.', 'Buka Ollama, lalu muat ulang.')
                : localize('Ollama was not found in the usual install locations.', 'Ollama tidak ditemukan di lokasi instalasi standar.')}{' '}
              <a href="https://ollama.com/download/windows" target="_blank" rel="noreferrer">Ollama for Windows</a>
            </p>
          ) : null}
          {inventory?.version && !inventory.models.length ? (
            <p className="assistant-meta">{localize('Add a supported model in Ollama, then refresh.', 'Tambahkan model yang didukung di Ollama, lalu muat ulang.')}</p>
          ) : null}
          {selected && !selected.cloud ? (
            <p className="assistant-meta">
              {formatBytes(selected.size)}{selected.quantization ? ` · ${selected.quantization}` : ''}
              {selected.supportsTools ? '' : localize(' · Chat and shortcuts', ' · Percakapan dan pintasan')}
            </p>
          ) : null}
          {selected?.cloud ? (
            <label className="assistant-consent">
              <input type="checkbox" checked={allowCloud} disabled={pending} onChange={(event) => setAllowCloud(event.target.checked)} />
              {localize('Send the next message to Ollama Cloud. Keep private details out.', 'Kirim pesan berikutnya ke Ollama Cloud. Hindari informasi pribadi.')}
            </label>
          ) : null}
        </div>
        <div ref={log} className="assistant-log" role="log" aria-label={localize('Conversation', 'Percakapan')} tabIndex={0} aria-busy={pending}>
          {!history.length && !stream ? <p>{localize('Ask a question or choose an action.', 'Ajukan pertanyaan atau pilih tindakan.')}</p> : null}
          {history.map((message, index) => (
            <p key={index}><strong>{message.role === 'user' ? localize('You', 'Anda') : name}</strong>{message.content}</p>
          ))}
          {stream ? <p><strong>{name}</strong>{stream}</p> : null}
        </div>
        {problem ? <p className="assistant-error" role="alert">{problem}</p> : null}
        {notice || pending ? <p className="assistant-meta" role="status">{notice ?? localize('Waiting for reply…', 'Menunggu balasan…')}</p> : null}
        {proposal ? (
          <div className="assistant-review">
            <p>{labels[proposal][id ? 1 : 0]}</p>
            {scanScope[proposal] ? <p className="assistant-meta">{scanScope[proposal]?.[id ? 1 : 0]}</p> : null}
            {scanActions.has(proposal) && !scanAvailable ? (
              <p className="assistant-meta">{localize('Connect the service and finish any active scan first.', 'Hubungkan layanan dan selesaikan pemindaian aktif terlebih dahulu.')}</p>
            ) : null}
            <div className="assistant-actions">
              <button
                type="button" className="btn btn-primary" disabled={scanActions.has(proposal) && !scanAvailable}
                onClick={() => {
                  onAction(proposal);
                  setProposal(null);
                  dismiss();
                }}
              >
                {scanActions.has(proposal) ? localize('Start scan', 'Mulai pindai') : localize('Open in ShieldPlus', 'Buka di ShieldPlus')}
              </button>
              <button type="button" className="btn" onClick={() => setProposal(null)}>{localize('Cancel', 'Batal')}</button>
            </div>
          </div>
        ) : (
          <div className="assistant-actions">
            <button type="button" className="btn" disabled={pending} onClick={() => choose('quickScan')}>{labels.quickScan[id ? 1 : 0]}</button>
            <button type="button" className="btn" disabled={pending} onClick={() => choose('lastReport')}>{labels.lastReport[id ? 1 : 0]}</button>
            {history.length ? (
              <button type="button" className="btn" disabled={pending} onClick={() => setHistory([])}>{localize('Clear chat', 'Hapus percakapan')}</button>
            ) : null}
          </div>
        )}
        <form className="assistant-row" onSubmit={(event) => void submit(event)}>
          <input
            aria-label={localize('Ask ShieldPlus', 'Tanya ShieldPlus')}
            placeholder={localize('Ask ShieldPlus', 'Tanya ShieldPlus')}
            value={input} maxLength={4096} disabled={pending} onChange={(event) => setInput(event.target.value)}
          />
          {pending
            ? <button type="button" className="btn" onClick={() => void stop()}>{localize('Stop', 'Hentikan')}</button>
            : <button type="submit" className="btn btn-primary" disabled={!input.trim()}>{localize('Send', 'Kirim')}</button>}
        </form>
      </aside>
    </div>
  );
}
