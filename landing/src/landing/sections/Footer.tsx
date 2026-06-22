/**
 * Site footer with FrameHUD logo, GitHub link, MIT license info, and copyright.
 */
export function Footer() {
  return (
    <footer style={{ borderTop: '1px solid rgba(148,163,184,0.10)', background: 'rgba(6,12,22,0.5)' }}>
      <div style={{
        maxWidth: '1180px', margin: '0 auto', padding: '36px 28px',
        display: 'flex', alignItems: 'center', justifyContent: 'space-between',
        flexWrap: 'wrap', gap: '18px',
      }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '9px' }}>
          <div style={{
            width: '24px', height: '24px', borderRadius: '7px',
            background: 'linear-gradient(145deg,#0d1c2d,#122131)',
            border: '1px solid rgba(74,222,128,0.4)',
            display: 'flex', alignItems: 'center', justifyContent: 'center',
          }}>
            <div style={{ width: '8px', height: '8px', borderRadius: '2px', background: '#4ade80', boxShadow: '0 0 8px rgba(74,222,128,0.8)' }} />
          </div>
          <span style={{ fontSize: '15px', fontWeight: 700 }}>Frame<span style={{ color: '#4ade80' }}>HUD</span></span>
        </div>
        <div style={{ display: 'flex', alignItems: 'center', gap: '26px', fontSize: '13.5px', color: '#94a3b8' }}>
          <a href="https://github.com/CamiloMH/framehud" target="_blank" rel="noopener noreferrer" style={{ color: '#94a3b8', textDecoration: 'none' }}>GitHub</a>
          <span>Licencia MIT</span>
          <span>Hecho con Rust <span style={{ color: '#f87171' }}>❤</span></span>
        </div>
        <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '11.5px', color: '#5d6f86' }}>© 2026 FrameHUD</span>
      </div>
    </footer>
  );
}
