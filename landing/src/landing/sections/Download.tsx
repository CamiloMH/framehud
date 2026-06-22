import { useDetectedOS, OperatingSystem } from '../../hooks/useDetectedOS';

/**
 * Download URLs for each supported OS. Keyed by OperatingSystem constant values.
 * Using as-const to avoid string literal domain values.
 */
const DOWNLOAD_URLS = {
  [OperatingSystem.Windows]: 'https://github.com/CamiloMH/framehud/releases/latest/download/framehud-setup-windows.exe',
  [OperatingSystem.MacOS]: 'https://github.com/CamiloMH/framehud/releases/latest/download/framehud-macos.dmg',
} as const;

/**
 * Download section with Windows and macOS cards.
 * The card for the detected OS gets a highlighted green border/glow.
 * OS detection via useDetectedOS hook. If OS is Unknown, both cards are neutral.
 */
export function Download() {
  const os = useDetectedOS();

  const cardStyle = (cardOs: typeof OperatingSystem[keyof typeof OperatingSystem]) => ({
    padding: '40px 34px', borderRadius: '22px',
    background: 'linear-gradient(160deg, rgba(13,28,45,0.9), rgba(8,18,30,0.7))',
    border: os === cardOs
      ? '1px solid rgba(74,222,128,0.55)'
      : '1px solid rgba(148,163,184,0.12)',
    textAlign: 'center' as const,
    transition: 'border-color .2s, box-shadow .2s',
    boxShadow: os === cardOs ? '0 0 36px rgba(74,222,128,0.20)' : 'none',
  });

  return (
    <section id="descargar" style={{ maxWidth: '1180px', margin: '0 auto', padding: '64px 28px 80px' }}>
      <div style={{ textAlign: 'center', maxWidth: '620px', margin: '0 auto 48px' }}>
        <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '11px', letterSpacing: '0.18em', color: '#4ade80', textTransform: 'uppercase' }}>Descargar</span>
        <h2 style={{ fontSize: '38px', lineHeight: 1.12, fontWeight: 700, letterSpacing: '-0.02em', margin: '14px 0 0', color: '#eaf2ff' }}>Descarga FrameHUD</h2>
      </div>
      <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '22px', maxWidth: '780px', margin: '0 auto' }} className="fh-dl-grid">
        {/* windows */}
        <div style={cardStyle(OperatingSystem.Windows)}>
          <div style={{ width: '52px', height: '52px', margin: '0 auto 22px', display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
            <svg width="44" height="44" viewBox="0 0 24 24" fill="#4ade80"><path d="M3 5.7L10.2 4.7V11.4H3V5.7M3 18.3L10.2 19.3V12.7H3V18.3M11 4.55L21 3.2V11.4H11V4.55M11 19.45L21 20.8V12.7H11V19.45Z" /></svg>
          </div>
          <h3 style={{ fontSize: '21px', fontWeight: 700, margin: '0 0 6px', color: '#eaf2ff' }}>Windows</h3>
          <p style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '11px', letterSpacing: '0.12em', color: '#5d6f86', textTransform: 'uppercase', margin: '0 0 24px' }}>FrameHUD.exe · 10/11</p>
          <a
            href={DOWNLOAD_URLS[OperatingSystem.Windows]}
            style={{ display: 'block', background: '#4ade80', color: '#04140a', fontSize: '15px', fontWeight: 600, padding: '13px', borderRadius: '12px', textDecoration: 'none', boxShadow: '0 0 26px rgba(74,222,128,0.28)' }}
          >Descargar para Windows</a>
        </div>
        {/* macos */}
        <div style={cardStyle(OperatingSystem.MacOS)}>
          <div style={{ width: '52px', height: '52px', margin: '0 auto 22px', display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
            <svg width="40" height="40" viewBox="0 0 24 24" fill="#4ade80"><path d="M18.71 19.5C17.88 20.74 17 21.95 15.66 21.97C14.32 22 13.89 21.18 12.37 21.18C10.84 21.18 10.37 21.95 9.1 22C7.79 22.05 6.8 20.68 5.96 19.47C4.25 17 2.94 12.45 4.7 9.39C5.57 7.87 7.13 6.91 8.82 6.88C10.1 6.86 11.32 7.75 12.11 7.75C12.89 7.75 14.37 6.68 15.92 6.84C16.57 6.87 18.39 7.1 19.56 8.82C19.47 8.88 17.39 10.1 17.41 12.63C17.44 15.65 20.06 16.66 20.09 16.67C20.06 16.74 19.67 18.11 18.71 19.5M13 3.5C13.73 2.67 14.94 2.04 15.94 2C16.07 3.17 15.6 4.35 14.9 5.19C14.21 6.04 13.07 6.7 11.95 6.61C11.8 5.46 12.36 4.26 13 3.5Z" /></svg>
          </div>
          <h3 style={{ fontSize: '21px', fontWeight: 700, margin: '0 0 6px', color: '#eaf2ff' }}>macOS</h3>
          <p style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '11px', letterSpacing: '0.12em', color: '#5d6f86', textTransform: 'uppercase', margin: '0 0 24px' }}>FrameHUD.dmg · Apple Silicon</p>
          <a
            href={DOWNLOAD_URLS[OperatingSystem.MacOS]}
            style={{ display: 'block', background: '#4ade80', color: '#04140a', fontSize: '15px', fontWeight: 600, padding: '13px', borderRadius: '12px', textDecoration: 'none', boxShadow: '0 0 26px rgba(74,222,128,0.28)' }}
          >Descargar para macOS</a>
        </div>
      </div>
      <p style={{ textAlign: 'center', fontFamily: "'JetBrains Mono',monospace", fontSize: '12px', letterSpacing: '0.1em', color: '#5d6f86', margin: '28px 0 0' }}>Gratis y open source · Sin telemetría</p>
    </section>
  );
}
