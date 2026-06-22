import { useRef } from 'react';
import { useGearScene } from '../useGearScene';

interface HeroProps {
  /** Current FPS value to display in the live mockup overlay */
  fps: number;
}

/**
 * Hero section: headline + CTAs + FPS mockup panel + Three.js gear canvas.
 * The gear is mounted in the #fh-gear-canvas div via useGearScene hook.
 *
 * @param fps - The live FPS value shown in the overlay panel
 */
export function Hero({ fps }: HeroProps) {
  const gearRef = useRef<HTMLDivElement>(null);
  useGearScene(gearRef);

  return (
    <section style={{
      maxWidth: '1180px', margin: '0 auto', padding: '96px 28px 80px',
      display: 'grid', gridTemplateColumns: '1.05fr 0.95fr', gap: '64px',
      alignItems: 'center', position: 'relative',
    }} className="fh-hero">
      <div
        ref={gearRef}
        id="fh-gear-canvas"
        style={{
          position: 'absolute', top: 0, right: '-60px',
          width: '620px', height: '560px', zIndex: 0,
          pointerEvents: 'none', opacity: 0.95,
        }}
      />
      <div style={{ position: 'relative', zIndex: 2 }}>
        <div style={{
          display: 'inline-flex', alignItems: 'center', gap: '9px',
          padding: '6px 13px', borderRadius: '999px',
          border: '1px solid rgba(74,222,128,0.28)',
          background: 'rgba(74,222,128,0.06)', marginBottom: '26px',
        }}>
          <span style={{
            width: '7px', height: '7px', borderRadius: '50%',
            background: '#4ade80', boxShadow: '0 0 9px rgba(74,222,128,0.9)',
            animation: 'fh-pulse 1.6s ease-in-out infinite',
          }} />
          <span style={{
            fontFamily: "'JetBrains Mono',monospace", fontSize: '11px',
            letterSpacing: '0.14em', color: '#4ade80', textTransform: 'uppercase', fontWeight: 500,
          }}>Open Source · Gratis</span>
        </div>
        <h1 style={{
          fontSize: '60px', lineHeight: 1.04, fontWeight: 800,
          letterSpacing: '-0.03em', margin: '0 0 22px', color: '#eaf2ff',
        }}>El overlay de FPS más ligero para gamers</h1>
        <p style={{
          fontSize: '19px', lineHeight: 1.6, color: '#94a3b8',
          margin: '0 0 36px', maxWidth: '520px',
        }}>
          Mira tus fotogramas por segundo en tiempo real, encima de cualquier juego. Gratis, open source y sin inyección — seguro con anti-cheat.
        </p>
        <div style={{ display: 'flex', alignItems: 'center', gap: '14px', flexWrap: 'wrap' }}>
          <a href="#descargar" style={{
            display: 'inline-flex', alignItems: 'center', gap: '9px',
            background: '#4ade80', color: '#04140a', fontSize: '16px', fontWeight: 600,
            padding: '14px 26px', borderRadius: '13px', textDecoration: 'none',
            boxShadow: '0 0 30px rgba(74,222,128,0.30)',
          }}>Descargar gratis</a>
          <a href="https://github.com/CamiloMH/framehud" target="_blank" rel="noopener noreferrer" style={{
            display: 'inline-flex', alignItems: 'center', gap: '9px',
            background: 'transparent', color: '#4ade80', fontSize: '16px', fontWeight: 600,
            padding: '13px 24px', borderRadius: '13px', textDecoration: 'none',
            border: '1px solid rgba(74,222,128,0.45)',
          }}>Ver en GitHub</a>
        </div>
        <p style={{
          fontFamily: "'JetBrains Mono',monospace", fontSize: '11.5px',
          lineHeight: 1.7, color: '#5d6f86', margin: '30px 0 0', maxWidth: '480px',
        }}>
          Mide la cadencia de fotogramas compuestos en pantalla (DWM en Windows). No usa inyección de DLL — por eso es seguro con anti-cheat.
        </p>
      </div>

      {/* MOCKUP */}
      <div style={{ position: 'relative', zIndex: 2 }}>
        <div style={{
          position: 'relative', borderRadius: '20px', overflow: 'hidden',
          border: '1px solid rgba(148,163,184,0.12)', height: '420px',
          background: 'repeating-linear-gradient(125deg,#0a1422 0px,#0a1422 22px,#0c1828 22px,#0c1828 44px)',
          boxShadow: '0 40px 90px rgba(0,0,0,0.6)',
        }}>
          <div style={{ position: 'absolute', inset: 0, background: 'radial-gradient(120% 90% at 70% 20%, rgba(40,90,150,0.30), transparent 60%)', filter: 'blur(6px)' }} />
          <div style={{ position: 'absolute', inset: 0, background: 'linear-gradient(180deg, rgba(3,7,18,0.10), rgba(3,7,18,0.55))' }} />
          <span style={{
            position: 'absolute', bottom: '14px', left: '16px',
            fontFamily: "'JetBrains Mono',monospace", fontSize: '10.5px',
            letterSpacing: '0.12em', color: 'rgba(148,163,184,0.5)', textTransform: 'uppercase',
          }}>screenshot del juego</span>

          {/* floating overlay panel */}
          <div style={{
            position: 'absolute', top: '26px', right: '26px', width: '208px',
            padding: '16px 18px 18px', borderRadius: '16px',
            background: 'rgba(6,14,26,0.72)', backdropFilter: 'blur(14px)',
            border: '1px solid rgba(74,222,128,0.22)', boxShadow: '0 18px 50px rgba(0,0,0,0.5)',
            animation: 'fh-float 5s ease-in-out infinite',
          }}>
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: '10px' }}>
              <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '9.5px', letterSpacing: '0.18em', color: '#94a3b8', textTransform: 'uppercase' }}>FPS</span>
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: '5px' }}>
                <span style={{ width: '6px', height: '6px', borderRadius: '50%', background: '#4ade80', boxShadow: '0 0 8px rgba(74,222,128,0.9)', animation: 'fh-pulse 1.4s ease-in-out infinite' }} />
                <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '9px', letterSpacing: '0.14em', color: '#4ade80', textTransform: 'uppercase' }}>En vivo</span>
              </span>
            </div>
            <div style={{
              fontFamily: "'JetBrains Mono',monospace", fontSize: '52px', lineHeight: 1,
              fontWeight: 700, color: '#4ade80', textShadow: '0 0 22px rgba(74,222,128,0.45)',
              fontVariantNumeric: 'tabular-nums',
            }}>{fps}</div>
            {/* sparkline */}
            <div style={{ display: 'flex', alignItems: 'flex-end', gap: '3px', height: '36px', margin: '14px 0 12px' }}>
              {[
                { h: '38%', op: 0.55, delay: '0s' },
                { h: '60%', op: 0.6, delay: '0.1s' },
                { h: '46%', op: 0.55, delay: '0.2s' },
                { h: '74%', op: 0.7, delay: '0.3s' },
                { h: '58%', op: 0.6, delay: '0.4s' },
                { h: '88%', op: 0.85, delay: '0.5s' },
                { h: '66%', op: 0.65, delay: '0.6s' },
                { h: '100%', op: 1, delay: '0.7s' },
                { h: '72%', op: 0.7, delay: '0.8s' },
                { h: '54%', op: 0.6, delay: '0.9s' },
                { h: '80%', op: 0.75, delay: '1.0s' },
                { h: '64%', op: 0.65, delay: '1.1s' },
              ].map((bar, idx) => (
                <div key={idx} style={{
                  flex: 1, height: bar.h, background: '#4ade80', opacity: bar.op,
                  borderRadius: '2px', transformOrigin: 'bottom',
                  animation: `fh-spark 1.3s ease-in-out ${bar.delay} infinite`,
                }} />
              ))}
            </div>
            <div style={{ borderTop: '1px solid rgba(148,163,184,0.12)', paddingTop: '11px', display: 'flex', flexDirection: 'column', gap: '6px' }}>
              <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '9px', letterSpacing: '0.16em', color: '#94a3b8', textTransform: 'uppercase' }}>1% Low</span>
                <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '13px', color: '#d4e4fa', fontVariantNumeric: 'tabular-nums' }}>98</span>
              </div>
              <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '9px', letterSpacing: '0.16em', color: '#94a3b8', textTransform: 'uppercase' }}>Avg</span>
                <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '13px', color: '#d4e4fa', fontVariantNumeric: 'tabular-nums' }}>120 <span style={{ color: '#5d6f86' }}>·</span> Min <span style={{ color: '#94a3b8' }}>45</span></span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
