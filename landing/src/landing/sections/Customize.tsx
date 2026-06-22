/**
 * "Personalízalo a tu gusto" section showing overlay position, size, and opacity controls.
 * Static visual demo of the customization options.
 */
export function Customize() {
  return (
    <section style={{ maxWidth: '1180px', margin: '0 auto', padding: '64px 28px' }}>
      <div style={{
        borderRadius: '24px',
        background: 'linear-gradient(150deg, rgba(13,28,45,0.85), rgba(6,14,26,0.6))',
        border: '1px solid rgba(148,163,184,0.10)', padding: '52px',
        display: 'grid', gridTemplateColumns: '0.85fr 1.15fr', gap: '56px', alignItems: 'center',
      }} className="fh-custom">
        <div>
          <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '11px', letterSpacing: '0.18em', color: '#4ade80', textTransform: 'uppercase' }}>Personalización</span>
          <h2 style={{ fontSize: '34px', lineHeight: 1.14, fontWeight: 700, letterSpacing: '-0.02em', margin: '14px 0 14px', color: '#eaf2ff' }}>Personalízalo a tu gusto</h2>
          <p style={{ fontSize: '16px', lineHeight: 1.6, color: '#94a3b8', margin: 0 }}>Coloca el overlay donde quieras, ajusta su tamaño y mézclalo con tu juego con el control de opacidad.</p>
        </div>
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3,1fr)', gap: '16px' }} className="fh-custom-controls">
          {/* position */}
          <div style={{ padding: '22px', borderRadius: '16px', background: 'rgba(6,14,26,0.55)', border: '1px solid rgba(148,163,184,0.10)' }}>
            <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '10px', letterSpacing: '0.16em', color: '#94a3b8', textTransform: 'uppercase' }}>Posición</span>
            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '8px', marginTop: '18px' }}>
              <div style={{ height: '34px', borderRadius: '8px', background: '#4ade80', boxShadow: '0 0 16px rgba(74,222,128,0.4)' }} />
              <div style={{ height: '34px', borderRadius: '8px', background: 'rgba(148,163,184,0.10)', border: '1px solid rgba(148,163,184,0.12)' }} />
              <div style={{ height: '34px', borderRadius: '8px', background: 'rgba(148,163,184,0.10)', border: '1px solid rgba(148,163,184,0.12)' }} />
              <div style={{ height: '34px', borderRadius: '8px', background: 'rgba(148,163,184,0.10)', border: '1px solid rgba(148,163,184,0.12)' }} />
            </div>
          </div>
          {/* size */}
          <div style={{ padding: '22px', borderRadius: '16px', background: 'rgba(6,14,26,0.55)', border: '1px solid rgba(148,163,184,0.10)' }}>
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
              <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '10px', letterSpacing: '0.16em', color: '#94a3b8', textTransform: 'uppercase' }}>Tamaño</span>
              <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '11px', color: '#4ade80' }}>120%</span>
            </div>
            <div style={{ marginTop: '40px', height: '5px', borderRadius: '99px', background: 'rgba(148,163,184,0.14)', position: 'relative' }}>
              <div style={{ position: 'absolute', left: 0, top: 0, height: '5px', width: '64%', borderRadius: '99px', background: '#4ade80' }} />
              <div style={{ position: 'absolute', left: '64%', top: '50%', transform: 'translate(-50%,-50%)', width: '16px', height: '16px', borderRadius: '50%', background: '#4ade80', boxShadow: '0 0 14px rgba(74,222,128,0.6)' }} />
            </div>
          </div>
          {/* opacity */}
          <div style={{ padding: '22px', borderRadius: '16px', background: 'rgba(6,14,26,0.55)', border: '1px solid rgba(148,163,184,0.10)' }}>
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
              <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '10px', letterSpacing: '0.16em', color: '#94a3b8', textTransform: 'uppercase' }}>Opacidad</span>
              <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '11px', color: '#4ade80' }}>80%</span>
            </div>
            <div style={{ marginTop: '40px', height: '5px', borderRadius: '99px', background: 'rgba(148,163,184,0.14)', position: 'relative' }}>
              <div style={{ position: 'absolute', left: 0, top: 0, height: '5px', width: '80%', borderRadius: '99px', background: '#4ade80' }} />
              <div style={{ position: 'absolute', left: '80%', top: '50%', transform: 'translate(-50%,-50%)', width: '16px', height: '16px', borderRadius: '50%', background: '#4ade80', boxShadow: '0 0 14px rgba(74,222,128,0.6)' }} />
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
