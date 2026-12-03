import {
  type RuntimeStatus,
  type ScanMode,
  type ScanReport,
} from '../api';
import {
  ChevronRight,
  CrayonShieldIllustration,
  type CrayonShieldTone,
  CustomFolderIcon,
  NavIcon,
  QuickScanIcon,
  UpdatesIcon,
  UsbIcon,
} from '../components/Icons';
import type { NavId } from '../screens';

export function DashboardView({
  status,
  lastScan,
  connected,
  isDesktopRuntime,
  startingService,
  activeScanCount,
  language,
  onStartService,
  onLaunchScan,
  onNavigate,
}: {
  status: RuntimeStatus | null;
  lastScan: ScanReport | null;
  connected: boolean;
  isDesktopRuntime: boolean;
  startingService: boolean;
  activeScanCount: number;
  language: 'en' | 'id';
  onStartService: () => void;
  onLaunchScan: (mode: ScanMode) => void;
  onNavigate: (nav: NavId, tab?: string) => void;
}) {
  const idLang = language === 'id';
  const hasThreat = lastScan?.verdict === 'detected' && lastScan.detectedFiles > 0;

  let tone: CrayonShieldTone;
  let bannerTitle = idLang ? 'Status perlindungan' : 'Protection status';
  let bannerDetail: string;

  if (!isDesktopRuntime) {
    tone = 'unknown';
    bannerDetail = idLang ? 'Pratinjau peramban — fitur desktop tidak aktif' : 'Browser preview';
  } else if (!connected || !status) {
    tone = 'unknown';
    bannerDetail = idLang
      ? 'Layanan belum terhubung — jalankan layanan lokal untuk memindai'
      : 'Service not connected';
  } else if (hasThreat) {
    tone = 'danger';
    bannerTitle = idLang ? 'Tinjau ancaman terdeteksi' : 'Threat detected';
    bannerDetail = idLang
      ? `${lastScan?.detectedFiles ?? 0} file perlu tindakan di Karantina atau Pemindaian`
      : `${lastScan?.detectedFiles ?? 0} file(s) need attention`;
  } else if (status.protection.state === 'healthy') {
    tone = 'healthy';
    bannerDetail = idLang
      ? 'Pemantauan latar dan definisi aktif'
      : 'Monitoring and definitions active';
  } else {
    tone = 'degraded';
    bannerDetail = status.monitoringActive
      ? (idLang ? 'Pemantauan aktif — definisi memerlukan pembaruan' : 'Definitions need an update')
      : (idLang ? 'Pemantauan waktu nyata belum aktif' : 'Real-time protection is off');
  }

  const realtimeState = !connected || !status
    ? (idLang ? 'Tidak terhubung' : 'Not connected')
    : status.monitoringActive
      ? (idLang ? 'Aktif' : 'Active')
      : (idLang ? 'Mati' : 'Off');

  const usbState = !connected || !status
    ? (idLang ? 'Tidak terhubung' : 'Not connected')
    : status.usbProtectionReady
      ? (idLang ? 'Siap' : 'Ready')
      : (idLang ? 'Mati' : 'Off');

  const firewallState = !connected || !status
    ? (idLang ? 'Tidak terhubung' : 'Not connected')
    : status.firewallActive === true
      ? (idLang ? 'Aktif' : 'Active')
      : status.firewallActive === false
        ? (idLang ? 'Mati' : 'Off')
        : (idLang ? 'Tidak diketahui' : 'Unknown');

  const updatesState = !connected || !status
    ? (idLang ? 'Tidak terhubung' : 'Not connected')
    : status.clamav.state === 'available'
      ? (idLang ? 'Terkini' : 'Up to date')
      : status.clamav.state === 'stale'
        ? (idLang ? 'Perlu pembaruan' : 'Update needed')
        : (idLang ? 'Tidak terpasang' : 'Unavailable');

  return (
    <div>
      <section className={`status-banner tone-${tone}`} aria-label="Protection status">
        <div className="banner-lead">
          <CrayonShieldIllustration tone={tone} size={82} />
          <div>
            <h2 className="banner-title">{bannerTitle}</h2>
            <p className="banner-subtitle">{bannerDetail}</p>
          </div>
        </div>
        {isDesktopRuntime && !connected ? (
          <button
            type="button"
            className="btn btn-primary"
            disabled={startingService}
            onClick={onStartService}
          >
            {startingService
              ? (idLang ? 'Memulai layanan...' : 'Starting service...')
              : (idLang ? 'Mulai layanan perlindungan' : 'Start protection service')}
          </button>
        ) : hasThreat ? (
          <button
            type="button"
            className="btn btn-primary"
            onClick={() => onNavigate('scan', 'run')}
          >
            {idLang ? 'Tinjau hasil' : 'Review threat'}
          </button>
        ) : null}
      </section>

      <h2 className="section-heading">
        {idLang ? 'Pindai komputer Anda' : 'Scan your computer'}
        {activeScanCount > 0 ? (
          <button
            type="button"
            className="btn btn-compact"
            style={{ marginLeft: 10 }}
            onClick={() => onNavigate('scan', 'run')}
          >
            {idLang ? `${activeScanCount} pemindaian aktif` : `${activeScanCount} active scan(s)`}
          </button>
        ) : null}
      </h2>
      <div className="scan-tiles">
        <button
          type="button"
          className="scan-tile"
          disabled={!connected || activeScanCount >= 3}
          onClick={() => onLaunchScan('quick')}
        >
          <QuickScanIcon size={22} />
          <span>{idLang ? 'Pemindaian cepat' : 'Quick scan'}</span>
        </button>
        <button
          type="button"
          className="scan-tile"
          disabled={!connected || activeScanCount >= 3}
          onClick={() => onLaunchScan('full')}
        >
          <NavIcon id="scan" size={22} />
          <span>{idLang ? 'Pemindaian penuh' : 'Full scan'}</span>
        </button>
        <button
          type="button"
          className="scan-tile"
          onClick={() => onNavigate('scan', 'run')}
        >
          <CustomFolderIcon size={22} />
          <span>{idLang ? 'Pemindaian khusus' : 'Custom scan'}</span>
        </button>
      </div>

      <div className="summary-list" role="list">
        <button
          type="button"
          role="listitem"
          className="summary-row"
          onClick={() => onNavigate('protection', 'monitoring')}
        >
          <span className="summary-row-left">
            <NavIcon id="protection" size={17} />
            <span>{idLang ? 'Perlindungan waktu nyata' : 'Real-time protection'}</span>
          </span>
          <span className="summary-row-right">
            <span>{realtimeState}</span>
            <ChevronRight />
          </span>
        </button>

        <button
          type="button"
          role="listitem"
          className="summary-row"
          onClick={() => onNavigate('protection', 'usb')}
        >
          <span className="summary-row-left">
            <UsbIcon size={17} />
            <span>{idLang ? 'Perlindungan USB' : 'USB protection'}</span>
          </span>
          <span className="summary-row-right">
            <span>{usbState}</span>
            <ChevronRight />
          </span>
        </button>

        <button
          type="button"
          role="listitem"
          className="summary-row"
          onClick={() => onNavigate('firewall', 'rules')}
        >
          <span className="summary-row-left">
            <NavIcon id="firewall" size={17} />
            <span>Firewall</span>
          </span>
          <span className="summary-row-right">
            <span>{firewallState}</span>
            <ChevronRight />
          </span>
        </button>

        <button
          type="button"
          role="listitem"
          className="summary-row"
          onClick={() => onNavigate('scan', 'updates')}
        >
          <span className="summary-row-left">
            <UpdatesIcon size={17} />
            <span>{idLang ? 'Pembaruan definisi virus' : 'Virus updates'}</span>
          </span>
          <span className="summary-row-right">
            <span>{updatesState}</span>
            <ChevronRight />
          </span>
        </button>
      </div>
    </div>
  );
}
