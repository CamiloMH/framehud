import { describe, it, expect } from 'vitest';
import { cardStyle, dotStyle } from './carousel';

describe('cardStyle', () => {
  it('active card (i=active) has scale 1 and opacity 1', () => {
    const style = cardStyle(0, 0);
    expect(style.opacity).toBe(1);
    expect(style.transform).toContain('scale(1)');
    expect(style.cursor).toBe('default');
  });

  it('adjacent card has opacity 0.45', () => {
    const style = cardStyle(1, 0);
    expect(style.opacity).toBe(0.45);
  });

  it('card at distance 3 (abs > 2) is hidden (opacity 0)', () => {
    const style = cardStyle(3, 0);
    expect(style.opacity).toBe(0);
  });
});

describe('dotStyle', () => {
  it('active dot is wider (26px) than inactive (8px)', () => {
    const active = dotStyle(0, 0);
    const inactive = dotStyle(1, 0);
    expect(active.width).toBe('26px');
    expect(inactive.width).toBe('8px');
  });

  it('active dot has green background', () => {
    const style = dotStyle(2, 2);
    expect(style.background).toBe('#4ade80');
  });

  it('inactive dot has muted background', () => {
    const style = dotStyle(1, 3);
    expect(style.background).toBe('rgba(148,163,184,0.28)');
  });
});
