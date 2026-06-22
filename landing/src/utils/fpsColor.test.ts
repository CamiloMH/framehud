import { describe, it, expect } from 'vitest';
import { fpsColorClass, fpsBgColorClass } from './fpsColor';

describe('fpsColorClass', () => {
  it('returns text-green-400 for fps >= 60', () => {
    expect(fpsColorClass(60)).toBe('text-green-400');
    expect(fpsColorClass(120)).toBe('text-green-400');
    expect(fpsColorClass(165)).toBe('text-green-400');
  });

  it('returns text-yellow-400 for fps >= 48 and < 60', () => {
    expect(fpsColorClass(48)).toBe('text-yellow-400');
    expect(fpsColorClass(59)).toBe('text-yellow-400');
  });

  it('returns text-red-400 for fps < 48', () => {
    expect(fpsColorClass(47)).toBe('text-red-400');
    expect(fpsColorClass(0)).toBe('text-red-400');
    expect(fpsColorClass(30)).toBe('text-red-400');
  });
});

describe('fpsBgColorClass', () => {
  it('returns bg-green-400 for fps >= 60', () => {
    expect(fpsBgColorClass(60)).toBe('bg-green-400');
    expect(fpsBgColorClass(120)).toBe('bg-green-400');
  });

  it('returns bg-yellow-400 for fps >= 48 and < 60', () => {
    expect(fpsBgColorClass(48)).toBe('bg-yellow-400');
    expect(fpsBgColorClass(59)).toBe('bg-yellow-400');
  });

  it('returns bg-red-400 for fps < 48', () => {
    expect(fpsBgColorClass(47)).toBe('bg-red-400');
    expect(fpsBgColorClass(0)).toBe('bg-red-400');
  });

  it('mirrors fpsColorClass thresholds (boundary alignment)', () => {
    // Verifies both functions agree on tier boundaries
    const boundaries = [0, 30, 47, 48, 59, 60, 120];
    const textToBackground: Record<string, string> = {
      'text-green-400': 'bg-green-400',
      'text-yellow-400': 'bg-yellow-400',
      'text-red-400': 'bg-red-400',
    };
    for (const fps of boundaries) {
      const textClass = fpsColorClass(fps);
      const bgClass = fpsBgColorClass(fps);
      expect(bgClass).toBe(textToBackground[textClass]);
    }
  });
});
