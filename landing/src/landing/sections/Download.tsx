/** Direct download URL for the latest Windows release (installer). */
const WINDOWS_DOWNLOAD_URL =
  'https://github.com/CamiloMH/framehud/releases/latest/download/framehud-setup-windows.exe';

/**
 * Download section — Windows only.
 *
 * FrameHUD reads the game's real FPS through Windows ETW, which has no
 * equivalent on other platforms, so the app targets Windows exclusively.
 */
export function Download() {
  return (
    <section id="descargar" style={{ maxWidth: '1180px', margin: '0 auto', padding: '64px 28px 80px' }}>
      <div style={{ textAlign: 'center', maxWidth: '620px', margin: '0 auto 48px' }}>
        <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '11px', letterSpacing: '0.18em', color: '#4ade80', textTransform: 'uppercase' }}>Descargar</span>
        <h2 style={{ fontSize: '38px', lineHeight: 1.12, fontWeight: 700, letterSpacing: '-0.02em', margin: '14px 0 0', color: '#eaf2ff' }}>Descarga FrameHUD</h2>
      </div>

      <div style={{ maxWidth: '380px', margin: '0 auto' }}>
        <div style={{
          padding: '40px 34px', borderRadius: '22px',
          background: 'linear-gradient(160deg, rgba(13,28,45,0.9), rgba(8,18,30,0.7))',
          border: '1px solid rgba(74,222,128,0.55)', textAlign: 'center',
          boxShadow: '0 0 36px rgba(74,222,128,0.20)',
        }}>
          <div style={{ width: '52px', height: '52px', margin: '0 auto 22px', display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
            <svg width="44" height="44" viewBox="0 0 24 24" fill="#4ade80"><path d="M3 5.7L10.2 4.7V11.4H3V5.7M3 18.3L10.2 19.3V12.7H3V18.3M11 4.55L21 3.2V11.4H11V4.55M11 19.45L21 20.8V12.7H11V19.45Z" /></svg>
          </div>
          <h3 style={{ fontSize: '21px', fontWeight: 700, margin: '0 0 6px', color: '#eaf2ff' }}>Windows</h3>
          <p style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '11px', letterSpacing: '0.12em', color: '#5d6f86', textTransform: 'uppercase', margin: '0 0 24px' }}>FrameHUD.exe · 10/11</p>
          <a
            href={WINDOWS_DOWNLOAD_URL}
            style={{ display: 'block', background: '#4ade80', color: '#04140a', fontSize: '15px', fontWeight: 600, padding: '13px', borderRadius: '12px', textDecoration: 'none', boxShadow: '0 0 26px rgba(74,222,128,0.28)' }}
          >Descargar para Windows</a>
        </div>
      </div>

      <p style={{ textAlign: 'center', fontFamily: "'JetBrains Mono',monospace", fontSize: '12px', letterSpacing: '0.1em', color: '#5d6f86', margin: '28px 0 0' }}>Gratis y open source · Sin telemetría · Solo Windows</p>
      <p style={{ textAlign: 'center', fontSize: '13px', lineHeight: 1.6, color: '#94a3b8', maxWidth: '560px', margin: '16px auto 0' }}>
        Al abrirlo, Windows SmartScreen puede avisar que el editor es desconocido (normal en apps nuevas sin firmar):
        clic en <span style={{ color: '#4ade80' }}>Más información</span> → <span style={{ color: '#4ade80' }}>Ejecutar de todas formas</span>.
        Luego acepta el <span style={{ color: '#d4e4fa' }}>UAC</span> — FrameHUD necesita permisos de administrador para leer el FPS real del juego.
      </p>
    </section>
  );
}
