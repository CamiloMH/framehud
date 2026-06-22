import { describe, it, expect } from 'vitest';
import { detectOSFromUserAgent, OperatingSystem } from './useDetectedOS';

describe('detectOSFromUserAgent', () => {
  it('detects windows', () => {
    const ua = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/124.0.0.0 Safari/537.36';
    expect(detectOSFromUserAgent(ua)).toBe(OperatingSystem.Windows);
  });

  it('detects macos', () => {
    const ua = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 Chrome/124.0.0.0 Safari/537.36';
    expect(detectOSFromUserAgent(ua)).toBe(OperatingSystem.MacOS);
  });

  it('unknown for linux/mobile', () => {
    const androidUa = 'Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 Chrome/124.0.0.0 Mobile Safari/537.36';
    expect(detectOSFromUserAgent(androidUa)).toBe(OperatingSystem.Unknown);

    const linuxUa = 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/124.0.0.0 Safari/537.36';
    expect(detectOSFromUserAgent(linuxUa)).toBe(OperatingSystem.Unknown);
  });

  it('windows takes precedence over mac when both tokens appear', () => {
    // Caso borde: asegura que el orden de comprobación (win antes que mac) se mantiene.
    const ambiguousUa = 'SomeAgent/1.0 (Windows NT 10.0; Mac compatible)';
    expect(detectOSFromUserAgent(ambiguousUa)).toBe(OperatingSystem.Windows);
  });
});
