import { useEffect, useState } from 'react';
import {
  getDeviceSample, getIntegrityBaseline, getSoftwareInventory, inspectLocalFile, readableApiError,
  removeIntegrityBaseline, saveIntegrityBaseline,
  type DeviceSample, type FileObservation, type InstalledSoftware, type SavedBaseline,
} from '../api';
import { formatBytes, formatUnixTime } from './format';

const signatureLabels: Record<FileObservation['signature'], string> = {
  verifiedOffline: 'Verified using Windows trust cache',
  noEmbeddedSignature: 'No embedded signature found',
  unverified: 'Windows could not verify the signature offline',
  notApplicable: 'Unavailable for this file type',
};

export function DeviceInspection() {
  const [sample, setSample] = useState<DeviceSample | null>(null);
  const [path, setPath] = useState('');
  const [observed, setObserved] = useState<FileObservation | null>(null);
  const [baseline, setBaseline] = useState<SavedBaseline | null>(null);
  const [baselineStatus, setBaselineStatus] = useState<'loading' | 'ready' | 'unreadable'>('loading');
  const [pending, setPending] = useState<'device' | 'file' | 'software' | 'baseline' | null>(null);
  const [software, setSoftware] = useState<InstalledSoftware[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    void getIntegrityBaseline().then(
      (saved) => {
        if (active) {
          setBaseline(saved);
          setBaselineStatus('ready');
        }
      },
      () => { if (active) setBaselineStatus('unreadable'); },
    );
    return () => { active = false; };
  }, []);

  async function measure() {
    setPending('device');
    setError(null);
    try {
      setSample(await getDeviceSample());
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to sample system resources.'));
    } finally {
      setPending(null);
    }
  }

  async function inspect(target: string) {
    setPending('file');
    setError(null);
    setObserved(null);
    try {
      setObserved(await inspectLocalFile(target));
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to inspect this file.'));
    } finally {
      setPending(null);
    }
  }

  async function saveBaseline() {
    if (!observed || baselineStatus !== 'ready') return;
    if (baseline && !window.confirm('Replace the saved baseline with this file and SHA-256?')) return;
    setPending('baseline');
    setError(null);
    try {
      setBaseline(await saveIntegrityBaseline(path.trim(), observed.sha256, baseline?.revision ?? null));
    } catch (reason) {
      setError(readableApiError(reason, 'Could not save this baseline.'));
    } finally {
      setPending(null);
    }
  }

  async function forgetBaseline() {
    if (!window.confirm('Remove the saved baseline and its approval history?')) return;
    setPending('baseline');
    setError(null);
    try {
      await removeIntegrityBaseline(baseline?.revision ?? null);
      setBaseline(null);
      setBaselineStatus('ready');
    } catch (reason) {
      setError(readableApiError(reason, 'Could not remove this baseline.'));
    } finally {
      setPending(null);
    }
  }

  async function readSoftware() {
    setPending('software');
    setError(null);
    try {
      setSoftware(await getSoftwareInventory());
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to read installed apps.'));
    } finally {
      setPending(null);
    }
  }

  return (
    <>
      {error ? <p className="inline-alert error" role="alert">{error}</p> : null}
      <section className="surface-panel" aria-labelledby="device-resource-heading" aria-busy={pending === 'device'}>
        <div className="panel-header">
          <div>
            <h2 id="device-resource-heading" className="panel-title">System resources</h2>
            <p className="muted-note">One sample of CPU, memory and local disk capacity.</p>
          </div>
          <button type="button" className="btn btn-primary" disabled={pending !== null} onClick={() => void measure()}>
            {pending === 'device' ? 'Sampling…' : 'Sample resources'}
          </button>
        </div>
        {sample ? (
          <dl className="kv-list">
            <dt className="kv-key">CPU usage</dt>
            <dd className="kv-val">{sample.cpuPercent === null ? 'Unavailable' : `${sample.cpuPercent}%`}</dd>
            <dt className="kv-key">Memory in use</dt>
            <dd className="kv-val">{sample.memoryTotalBytes === null || sample.memoryAvailableBytes === null
              ? 'Unavailable'
              : `${formatBytes(sample.memoryTotalBytes - sample.memoryAvailableBytes)} of ${formatBytes(sample.memoryTotalBytes)}`}</dd>
            <dt className="kv-key">Disk space</dt>
            <dd className="kv-val">{sample.disks.length
              ? sample.disks.map((disk) => <div key={disk.root}>{disk.root} · {formatBytes(disk.freeBytes)} free of {formatBytes(disk.totalBytes)}</div>)
              : 'Unavailable'}</dd>
            <dt className="kv-key">GPU and temperature</dt>
            <dd className="kv-val">Unavailable</dd>
          </dl>
        ) : null}
      </section>
      <section className="surface-panel" aria-labelledby="file-inspection-heading" aria-busy={pending === 'file' || pending === 'baseline'}>
        <h2 id="file-inspection-heading" className="panel-title">File integrity and signature</h2>
        <p id="file-inspection-hint" className="muted-note">Choose a file on a local fixed drive, up to 64 MiB. An approved baseline is saved to your Windows profile.</p>
        <form className="form-grid" onSubmit={(event) => { event.preventDefault(); void inspect(path.trim()); }}>
          <div className="field">
            <label htmlFor="inspect-path">Local file path</label>
            <input
              id="inspect-path" className="input" aria-describedby="file-inspection-hint" value={path} maxLength={4096}
              disabled={pending !== null}
              onChange={(event) => { setPath(event.target.value); setObserved(null); }}
            />
          </div>
          <div className="assistant-actions">
            <button type="submit" className="btn btn-primary" disabled={!path.trim() || pending !== null}>
              {pending === 'file' ? 'Inspecting…' : 'Inspect file'}
            </button>
            {observed && baselineStatus === 'ready' ? (
              <button type="button" className="btn" disabled={pending !== null}
                onClick={() => void saveBaseline()}>
                {baseline ? 'Replace baseline' : 'Set baseline'}
              </button>
            ) : null}
          </div>
        </form>
        {observed ? (
          <dl className="kv-list">
            <dt className="kv-key">SHA-256</dt>
            <dd className="kv-val inspection-hash"><code>{observed.sha256}</code></dd>
            <dt className="kv-key">File type</dt>
            <dd className="kv-val">{observed.peMachine === null ? 'No supported PE header' : `PE · machine 0x${observed.peMachine.toString(16)} · ${observed.peSectionCount} sections`}</dd>
            <dt className="kv-key">Windows signature</dt>
            <dd className="kv-val">{signatureLabels[observed.signature]}{observed.publisher ? ` · ${observed.publisher}` : ''}</dd>
            <dt className="kv-key">Baseline comparison</dt>
            <dd className="kv-val">{baseline?.path !== path.trim() ? 'No baseline for this path'
              : baseline.observation.sha256 === observed.sha256 ? 'Content matches baseline' : 'Content changed from baseline'}</dd>
          </dl>
        ) : null}
        {baselineStatus === 'loading' ? <p className="muted-note" role="status">Loading saved baseline…</p> : null}
        {baselineStatus === 'unreadable' ? (
          <div className="inline-alert error" role="alert">
            Saved baseline could not be read.{' '}
            <button type="button" className="btn" disabled={pending !== null} onClick={() => void forgetBaseline()}>
              Remove unreadable baseline
            </button>
          </div>
        ) : null}
        {baseline ? (
          <div className="field">
            <p className="muted-note inspection-hash">
              Saved {formatUnixTime(baseline.approvedAt)} · {baseline.path}
            </p>
            <div className="assistant-actions">
              <button type="button" className="btn" disabled={pending !== null} onClick={() => {
                setPath(baseline.path);
                void inspect(baseline.path);
              }}>Check saved file</button>
              <button type="button" className="btn" disabled={pending !== null} onClick={() => void forgetBaseline()}>
                Remove baseline
              </button>
            </div>
          </div>
        ) : null}
      </section>
      <section className="surface-panel" aria-labelledby="device-software-heading" aria-busy={pending === 'software'}>
        <div className="panel-header">
          <div>
            <h2 id="device-software-heading" className="panel-title">Installed desktop apps</h2>
            <p className="muted-note">Up to 512 entries from the Windows uninstall registry.</p>
          </div>
          <button type="button" className="btn btn-primary" disabled={pending !== null} onClick={() => void readSoftware()}>
            {pending === 'software' ? 'Reading…' : 'List installed apps'}
          </button>
        </div>
        {software ? (
          software.length ? (
            <ul className="app-inventory">
              {software.map((item, index) => (
                <li key={index}><strong>{item.name}</strong><span>{item.version ?? 'Version unknown'} · {item.publisher ?? 'Publisher unknown'}</span></li>
              ))}
            </ul>
          ) : <p className="muted-note">Windows returned no uninstall entries.</p>
        ) : null}
      </section>
    </>
  );
}
