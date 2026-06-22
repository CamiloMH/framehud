import { useRef, useCallback } from 'react';
import type { Dispatch, SetStateAction, PointerEvent } from 'react';
import { FEATURES } from '../../data/features';
import { cardStyle, dotStyle } from '../carousel';

interface FeaturesCarouselProps {
  /** Index of the currently active/center card */
  active: number;
  /** Setter to update the active index */
  setActive: Dispatch<SetStateAction<number>>;
}

/**
 * 3D coverflow carousel section showing all 6 FrameHUD features.
 * Supports drag (swipe >50px changes active card), dot navigation, and prev/next buttons.
 * Driven by the FEATURES array from data/features.ts (DRY).
 *
 * @param active - Currently active card index (0..5)
 * @param setActive - Setter to change the active card
 */
export function FeaturesCarousel({ active, setActive }: FeaturesCarouselProps) {
  const dragStartX = useRef<number | null>(null);
  const n = FEATURES.length; // 6

  const onPointerDown = useCallback((e: PointerEvent) => {
    dragStartX.current = e.clientX;
  }, []);

  const onPointerUp = useCallback((e: PointerEvent) => {
    if (dragStartX.current === null) return;
    const dx = e.clientX - dragStartX.current;
    dragStartX.current = null;
    if (dx > 50) setActive((a) => (a - 1 + n) % n);
    else if (dx < -50) setActive((a) => (a + 1) % n);
  }, [n, setActive]);

  return (
    <section id="caracteristicas" style={{ maxWidth: '1180px', margin: '0 auto', padding: '64px 28px' }}>
      <div style={{ textAlign: 'center', maxWidth: '620px', margin: '0 auto 52px' }}>
        <span style={{ fontFamily: "'JetBrains Mono',monospace", fontSize: '11px', letterSpacing: '0.18em', color: '#4ade80', textTransform: 'uppercase' }}>Características</span>
        <h2 style={{ fontSize: '38px', lineHeight: 1.12, fontWeight: 700, letterSpacing: '-0.02em', margin: '14px 0 0', color: '#eaf2ff' }}>Todo lo que necesitas para vigilar tus FPS</h2>
      </div>
      <div style={{ position: 'relative', maxWidth: '1000px', margin: '0 auto' }}>
        {/* 3D CAROUSEL STAGE */}
        <div
          id="fh-carousel"
          style={{ position: 'relative', height: '300px', perspective: '1600px', touchAction: 'pan-y' }}
          onPointerDown={onPointerDown}
          onPointerUp={onPointerUp}
        >
          {FEATURES.map((feature, i) => (
            <div
              key={i}
              style={cardStyle(i, active)}
              onClick={() => { if (i !== active) setActive(i); }}
            >
              <div style={{
                height: '248px', padding: '32px 30px', borderRadius: '20px',
                background: 'linear-gradient(160deg, rgba(13,28,45,0.96), rgba(8,18,30,0.82))',
                border: '1px solid rgba(74,222,128,0.2)',
                boxShadow: '0 24px 60px rgba(0,0,0,0.5), 0 0 32px rgba(74,222,128,0.10)',
                backdropFilter: 'blur(8px)',
                display: 'flex', flexDirection: 'column', justifyContent: 'center',
              }}>
                <h3 style={{ fontSize: '21px', fontWeight: 600, margin: '0 0 9px', color: '#eaf2ff' }}>{feature.title}</h3>
                <p style={{ fontSize: '15px', lineHeight: 1.6, color: '#94a3b8', margin: 0 }}>{feature.description}</p>
              </div>
            </div>
          ))}
        </div>

        {/* CONTROLS */}
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', gap: '22px', marginTop: '40px' }}>
          <button
            onClick={() => setActive((a) => (a - 1 + n) % n)}
            aria-label="Anterior"
            style={{
              width: '46px', height: '46px', borderRadius: '50%',
              background: 'rgba(13,28,45,0.8)', border: '1px solid rgba(74,222,128,0.32)',
              color: '#4ade80', fontSize: '22px', lineHeight: 1, cursor: 'pointer',
              display: 'flex', alignItems: 'center', justifyContent: 'center',
              backdropFilter: 'blur(8px)',
            }}
          >‹</button>
          <div style={{ display: 'flex', alignItems: 'center', gap: '11px' }}>
            {FEATURES.map((_, i) => (
              <span
                key={i}
                style={dotStyle(i, active)}
                onClick={() => setActive(i)}
              />
            ))}
          </div>
          <button
            onClick={() => setActive((a) => (a + 1) % n)}
            aria-label="Siguiente"
            style={{
              width: '46px', height: '46px', borderRadius: '50%',
              background: 'rgba(13,28,45,0.8)', border: '1px solid rgba(74,222,128,0.32)',
              color: '#4ade80', fontSize: '22px', lineHeight: 1, cursor: 'pointer',
              display: 'flex', alignItems: 'center', justifyContent: 'center',
              backdropFilter: 'blur(8px)',
            }}
          >›</button>
        </div>
      </div>
    </section>
  );
}
