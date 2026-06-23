import type { CSSProperties, ReactNode } from 'react';

/** Keyboard-key cap styled in JetBrains Mono, used for the shortcut chips. */
function Kbd({ children }: { children: ReactNode }) {
  return (
    <kbd style={{
      fontFamily: "'JetBrains Mono',monospace", fontSize: '15px', fontWeight: 700,
      color: '#4ade80', background: 'rgba(74,222,128,0.08)',
      border: '1px solid rgba(74,222,128,0.4)', borderRadius: '8px',
      padding: '6px 12px', boxShadow: '0 2px 0 rgba(74,222,128,0.25)',
      display: 'inline-block', lineHeight: 1,
    }}>{children}</kbd>
  );
}

const cardStyle: CSSProperties = {
  padding: '28px 26px', borderRadius: '18px',
  background: 'linear-gradient(160deg, rgba(13,28,45,0.9), rgba(8,18,30,0.7))',
  border: '1px solid rgba(148,163,184,0.12)',
};

const bullet: CSSProperties = {
  fontSize: '14.5px', lineHeight: 1.7, color: '#94a3b8', margin: 0,
};

/**
 * "Cómo se usa" section — explains the keyboard shortcuts (F9 / F8) and the
 * first-run flow so users know how to show/hide, move, resize and close the
 * overlay.
 */
export function HowToUse() {
  return (
    <section id="uso" style={{ maxWidth: '1180px', margin: '0 auto', padding: '64px 28px' }}>
      <div style={{ textAlign: 'center', maxWidth: '620px', margin: '0 auto 52px' }}>
        <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '11px', letterSpacing: '0.18em', color: '#4ade80', textTransform: 'uppercase' }}>Cómo se usa</span>
        <h2 style={{ fontSize: '38px', lineHeight: 1.12, fontWeight: 700, letterSpacing: '-0.02em', margin: '14px 0 0', color: '#eaf2ff' }}>Atajos de teclado, simple</h2>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '22px', maxWidth: '880px', margin: '0 auto' }} className="fh-feat-grid">
        {/* F9 */}
        <div style={cardStyle}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '14px', marginBottom: '16px' }}>
            <Kbd>F9</Kbd>
            <h3 style={{ fontSize: '19px', fontWeight: 600, margin: 0, color: '#eaf2ff' }}>Mostrar / ocultar</h3>
          </div>
          <p style={bullet}>Muestra u oculta el overlay al instante, sin salir del juego.</p>
        </div>

        {/* F8 */}
        <div style={cardStyle}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '14px', marginBottom: '16px' }}>
            <Kbd>F8</Kbd>
            <h3 style={{ fontSize: '19px', fontWeight: 600, margin: 0, color: '#eaf2ff' }}>Modo edición</h3>
          </div>
          <p style={{ ...bullet, marginBottom: '6px' }}>● <strong style={{ color: '#d4e4fa', fontWeight: 600 }}>Arrastra</strong> el overlay para moverlo.</p>
          <p style={{ ...bullet, marginBottom: '6px' }}>● <strong style={{ color: '#d4e4fa', fontWeight: 600 }}>Bordes o rueda</strong> del mouse para redimensionar.</p>
          <p style={{ ...bullet, marginBottom: '6px' }}>● <strong style={{ color: '#d4e4fa', fontWeight: 600 }}>Panel de ajustes</strong>: opacidad, alerta de FPS y limitador de refresco.</p>
          <p style={bullet}>● Botón <strong style={{ color: '#f87171', fontWeight: 600 }}>✕</strong> para cerrar la app. Vuelve a pulsar F8 para fijar.</p>
        </div>
      </div>

      {/* first-run note */}
      <p style={{ textAlign: 'center', fontSize: '13.5px', lineHeight: 1.6, color: '#94a3b8', maxWidth: '600px', margin: '32px auto 0' }}>
        La primera vez, acepta el <span style={{ color: '#d4e4fa' }}>UAC</span>: FrameHUD necesita permisos de administrador para leer el FPS real del juego. Tu posición y tamaño se guardan solos al salir del modo edición.
      </p>
    </section>
  );
}
