/**
 * Sticky navigation bar with FrameHUD logo, nav links, and download CTA.
 * Matches the sticky navbar from the design template exactly.
 */
export function Navbar() {
  return (
    <nav style={{
      position: 'sticky', top: 0, zIndex: 50,
      backdropFilter: 'blur(16px)',
      background: 'rgba(3,7,18,0.72)',
      borderBottom: '1px solid rgba(148,163,184,0.10)',
    }}>
      <div style={{
        maxWidth: '1180px', margin: '0 auto', padding: '16px 28px',
        display: 'flex', alignItems: 'center', justifyContent: 'space-between',
      }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
          <div style={{
            width: '30px', height: '30px', borderRadius: '9px',
            background: 'linear-gradient(145deg,#0d1c2d,#122131)',
            border: '1px solid rgba(74,222,128,0.45)',
            display: 'flex', alignItems: 'center', justifyContent: 'center',
            boxShadow: '0 0 18px rgba(74,222,128,0.22)',
          }}>
            <div style={{ width: '11px', height: '11px', borderRadius: '3px', background: '#4ade80', boxShadow: '0 0 10px rgba(74,222,128,0.8)' }} />
          </div>
          <span style={{ fontSize: '19px', fontWeight: 700, letterSpacing: '-0.01em' }}>
            Frame<span style={{ color: '#4ade80' }}>HUD</span>
          </span>
        </div>
        <div style={{ display: 'flex', alignItems: 'center', gap: '34px' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '30px' }} className="fh-navlinks">
            <a href="#caracteristicas" style={{ color: '#94a3b8', textDecoration: 'none', fontSize: '14.5px', fontWeight: 500 }}>Características</a>
            <a href="#uso" style={{ color: '#94a3b8', textDecoration: 'none', fontSize: '14.5px', fontWeight: 500 }}>Uso</a>
            <a href="#descargar" style={{ color: '#94a3b8', textDecoration: 'none', fontSize: '14.5px', fontWeight: 500 }}>Descargar</a>
            <a href="https://github.com/CamiloMH/framehud" target="_blank" rel="noopener noreferrer" style={{ color: '#94a3b8', textDecoration: 'none', fontSize: '14.5px', fontWeight: 500 }}>GitHub</a>
          </div>
          <a href="#descargar" style={{
            display: 'inline-flex', alignItems: 'center', gap: '7px',
            background: '#4ade80', color: '#04140a', fontSize: '14px', fontWeight: 600,
            padding: '9px 18px', borderRadius: '11px', textDecoration: 'none',
            boxShadow: '0 0 22px rgba(74,222,128,0.28)',
          }}>Descargar</a>
        </div>
      </div>
    </nav>
  );
}
