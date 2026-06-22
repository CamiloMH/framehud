import type { CSSProperties } from 'react';

/**
 * Returns the CSS style object for a carousel card at index `i` when `active` is active.
 * Ported exactly from renderVals() in the DC component source.
 *
 * @param i - The card index (0..5)
 * @param active - The currently active card index (0..5)
 * @returns React CSSProperties object for the card wrapper
 */
export function cardStyle(i: number, active: number): CSSProperties {
  const n = 6;
  let o = i - active;
  if (o > n / 2) o -= n;
  if (o < -n / 2) o += n;
  const abs = Math.abs(o);
  const show = abs <= 2;
  return {
    position: 'absolute',
    top: '50%',
    left: '50%',
    width: '300px',
    transformStyle: 'preserve-3d',
    transform: `translate(-50%,-50%) translateX(${o * 248}px) translateZ(${-abs * 290}px) rotateY(${o * -38}deg) scale(${o === 0 ? 1 : 0.88})`,
    transition: 'transform .6s cubic-bezier(.22,.61,.36,1), opacity .55s ease',
    opacity: show ? (o === 0 ? 1 : 0.45) : 0,
    zIndex: 20 - abs,
    cursor: o === 0 ? 'default' : 'pointer',
    pointerEvents: show ? 'auto' : 'none',
    filter: o === 0 ? 'none' : 'saturate(0.85) brightness(0.85)',
  };
}

/**
 * Returns the CSS style object for a carousel dot at index `i` when `active` is active.
 * Ported exactly from renderVals() in the DC component source.
 *
 * @param i - The dot index (0..5)
 * @param active - The currently active card index (0..5)
 * @returns React CSSProperties object for the dot element
 */
export function dotStyle(i: number, active: number): CSSProperties {
  return {
    width: i === active ? '26px' : '8px',
    height: '8px',
    borderRadius: '99px',
    background: i === active ? '#4ade80' : 'rgba(148,163,184,0.28)',
    boxShadow: i === active ? '0 0 10px rgba(74,222,128,0.6)' : 'none',
    cursor: 'pointer',
    transition: 'all .35s ease',
    display: 'inline-block',
  };
}
