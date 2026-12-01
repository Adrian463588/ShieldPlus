import type { NavId } from '../screens';

type IconProps = {
  size?: number;
  className?: string;
};

export function NavIcon({ id, size = 17 }: { id: NavId; size?: number }) {
  const common = {
    width: size,
    height: size,
    viewBox: '0 0 24 24',
    fill: 'none',
    stroke: 'currentColor',
    strokeWidth: 1.75,
    strokeLinecap: 'round' as const,
    strokeLinejoin: 'round' as const,
    'aria-hidden': true,
  };

  switch (id) {
    case 'dashboard':
      return (
        <svg {...common}>
          <rect x="4" y="4" width="6.5" height="6.5" rx="1.5" />
          <rect x="13.5" y="4" width="6.5" height="6.5" rx="1.5" />
          <rect x="4" y="13.5" width="6.5" height="6.5" rx="1.5" />
          <rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.5" />
        </svg>
      );
    case 'protection':
      return (
        <svg {...common}>
          <path d="M12 3.5L5.5 6.2v5.4c0 4.4 2.8 7.8 6.5 9.1 3.7-1.3 6.5-4.7 6.5-9.1V6.2L12 3.5z" />
          <path d="M9.5 12l1.8 1.8 3.6-3.6" />
        </svg>
      );
    case 'scan':
      return (
        <svg {...common}>
          <path d="M8 4H5.5A1.5 1.5 0 0 0 4 5.5V8M16 4h2.5A1.5 1.5 0 0 1 20 5.5V8M4 16v2.5A1.5 1.5 0 0 0 5.5 20H8M20 16v2.5a1.5 1.5 0 0 1-1.5 1.5H16" />
          <circle cx="12" cy="12" r="2.75" />
        </svg>
      );
    case 'firewall':
      return (
        <svg {...common}>
          <rect x="4" y="5" width="16" height="14" rx="2" />
          <path d="M4 10h16M4 14.5h16M10 5v5M14.5 10v4.5M9.5 14.5V19" />
        </svg>
      );
    case 'privacy':
      return (
        <svg {...common}>
          <rect x="5" y="11" width="14" height="9" rx="2" />
          <path d="M8.5 11V7.5a3.5 3.5 0 0 1 7 0V11" />
        </svg>
      );
    case 'utilities':
      return (
        <svg {...common}>
          <path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l2.2-2.2a4.5 4.5 0 0 1-6.2 6.2l-6.4 6.4a1.5 1.5 0 0 1-2.1-2.1l6.4-6.4a4.5 4.5 0 0 1 6.2-6.2l-2.1 1.3z" />
        </svg>
      );
    case 'activity':
      return (
        <svg {...common}>
          <rect x="4" y="4.5" width="16" height="15" rx="2" />
          <path d="M7.5 13.5l2.5-3 3 3.5 3.5-4.5" />
        </svg>
      );
    case 'settings':
      return (
        <svg {...common}>
          <circle cx="12" cy="12" r="3" />
          <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09a1.65 1.65 0 0 0-1.08-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09a1.65 1.65 0 0 0 1.51-1.08 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.77 1.02 1.4 1.09H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
        </svg>
      );
  }
}

export function BrandCrayonMark({ size = 24 }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 28 28"
      fill="none"
      aria-hidden="true"
    >
      <rect x="1.5" y="1.5" width="25" height="25" rx="7" fill="#DCE7F7" stroke="#C4D6F0" />
      <path
        d="M14 5.5L8 8.1v4.7c0 4 2.4 7.1 6 8.3 3.6-1.2 6-4.3 6-8.3V8.1L14 5.5z"
        fill="#EEF4FD"
        stroke="#2E5B9E"
        strokeWidth="1.65"
        strokeLinejoin="round"
      />
      <path
        d="M11.6 13.4l1.7 1.7 3.4-3.5"
        stroke="#2E5B9E"
        strokeWidth="1.7"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function BellIcon({ size = 18 }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d="M18 8a6 6 0 0 0-12 0c0 7-3 9-3 9h18s-3-2-3-9" />
      <path d="M13.73 21a2 2 0 0 1-3.46 0" />
    </svg>
  );
}

export function QuickScanIcon({ size = 22 }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <polygon points="13 3 4 14 11.5 14 10.5 21 20 10 12.5 10 13 3" />
    </svg>
  );
}

export function CustomFolderIcon({ size = 22 }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d="M3.5 6.5A1.5 1.5 0 0 1 5 5h4.2l1.8 2h8A1.5 1.5 0 0 1 20.5 8.5V17A1.5 1.5 0 0 1 19 18.5H5A1.5 1.5 0 0 1 3.5 17V6.5z" />
      <circle cx="13.5" cy="12.5" r="2.3" />
      <path d="M15.2 14.2l1.8 1.8" />
    </svg>
  );
}

export function UsbIcon({ size = 16 }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d="M12 3v12M12 3l-2.5 2.5M12 3l2.5 2.5M7 9.5v2.5l5 3M17 9.5V12l-5 3" />
      <circle cx="12" cy="18.5" r="2" />
    </svg>
  );
}

export function UpdatesIcon({ size = 16 }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d="M20 11a8 8 0 0 0-14.5-4.5M4 4v3.5h3.5" />
      <path d="M4 13a8 8 0 0 0 14.5 4.5M20 20v-3.5h-3.5" />
    </svg>
  );
}

export function ChevronRight({ size = 15 }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d="M7.5 4.5l5.5 5.5-5.5 5.5" />
    </svg>
  );
}

export type CrayonShieldTone = 'healthy' | 'degraded' | 'danger' | 'unknown';

export function CrayonShieldIllustration({
  tone,
  size = 84,
}: {
  tone: CrayonShieldTone;
  size?: number;
}) {
  const palette = {
    healthy: {
      left: '#D6E4D8',
      right: '#BDD2C1',
      rim: '#4A6B5C',
      mark: '#2B6E4A',
    },
    degraded: {
      left: '#F2E5C7',
      right: '#E4CE9C',
      rim: '#7E6133',
      mark: '#87530C',
    },
    danger: {
      left: '#F2D4D6',
      right: '#E4B2B7',
      rim: '#823D44',
      mark: '#A62632',
    },
    unknown: {
      left: '#D7E0DF',
      right: '#BFCAC8',
      rim: '#5B6E7D',
      mark: '#4D6A62',
    },
  }[tone];

  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 96 96"
      fill="none"
      className="crayon-shield-art"
      aria-hidden="true"
    >
      <defs>
        <filter id="sp-crayon-edge" x="-8%" y="-8%" width="116%" height="116%">
          <feTurbulence type="fractalNoise" baseFrequency="0.06" numOctaves="2" result="noise" />
          <feDisplacementMap in="SourceGraphic" in2="noise" scale="1.4" />
        </filter>
      </defs>
      {/* Left faceted half */}
      <path
        d="M48 11L18.5 22.8v23.8c0 18.6 12.6 32.8 29.5 38.4V11z"
        fill={palette.left}
        filter="url(#sp-crayon-edge)"
      />
      {/* Right shaded faceted half */}
      <path
        d="M48 11v74c16.9-5.6 29.5-19.8 29.5-38.4V22.8L48 11z"
        fill={palette.right}
        filter="url(#sp-crayon-edge)"
      />
      {/* Soft inner highlight frame */}
      <path
        d="M48 16.5L23.8 26.2v19.8c0 15.6 10.3 27.6 24.2 32.5 13.9-4.9 24.2-16.9 24.2-32.5V26.2L48 16.5z"
        stroke="rgba(255,255,255,0.52)"
        strokeWidth="1.8"
      />
      {/* Hand-drawn double-pass crayon outline */}
      <path
        d="M48 11L18.5 22.8v23.8c0 18.6 12.6 32.8 29.5 38.4 16.9-5.6 29.5-19.8 29.5-38.4V22.8L48 11z"
        stroke={palette.rim}
        strokeWidth="2.8"
        strokeLinejoin="round"
        filter="url(#sp-crayon-edge)"
      />
      <path
        d="M48 11.8L19.4 23.2v23.2c0 18 12.2 31.8 28.6 37.3"
        stroke={palette.rim}
        strokeOpacity="0.45"
        strokeWidth="1.2"
        strokeLinecap="round"
      />
      {/* Center semantic symbol */}
      {tone === 'healthy' || tone === 'unknown' ? (
        <path
          d="M35.5 48.5l8.8 8.8L62 39.2"
          stroke={palette.mark}
          strokeWidth="5.2"
          strokeLinecap="round"
          strokeLinejoin="round"
          filter="url(#sp-crayon-edge)"
        />
      ) : tone === 'degraded' ? (
        <g stroke={palette.mark} strokeWidth="5" strokeLinecap="round" filter="url(#sp-crayon-edge)">
          <path d="M48 34v18" />
          <circle cx="48" cy="60.5" r="2.2" fill={palette.mark} stroke="none" />
        </g>
      ) : (
        <g stroke={palette.mark} strokeWidth="5" strokeLinecap="round" filter="url(#sp-crayon-edge)">
          <path d="M38 38l20 20M58 38L38 58" />
        </g>
      )}
    </svg>
  );
}
