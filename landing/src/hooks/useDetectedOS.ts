import { useState } from 'react';

/**
 * Valores posibles del sistema operativo detectado.
 * Se usa un objeto `as const` en lugar de string literals sueltos
 * para garantizar type-safety y evitar typos en los puntos de uso.
 */
export const OperatingSystem = {
  Windows: 'windows',
  MacOS: 'macos',
  Unknown: 'unknown',
} as const;

/** Tipo derivado del objeto OperatingSystem. */
export type OperatingSystem = typeof OperatingSystem[keyof typeof OperatingSystem];

/**
 * Detecta el sistema operativo del visitante a partir de un user-agent string.
 *
 * Función pura y exportada para poder testear sin depender de `navigator`.
 * Devuelve Windows, MacOS o Unknown. iOS/Android se consideran Unknown
 * porque no existe build móvil de FrameHUD.
 *
 * El orden importa: se comprueba "win" antes que "mac" para evitar falsos
 * positivos en agentes que incluyen ambos tokens (edge cases de emulación).
 *
 * @param ua - El user-agent string a analizar (se normaliza a minúsculas).
 * @returns El OperatingSystem detectado.
 */
export function detectOSFromUserAgent(ua: string): OperatingSystem {
  const s = ua.toLowerCase();
  if (s.includes('win')) return OperatingSystem.Windows;
  if (s.includes('mac')) return OperatingSystem.MacOS;
  return OperatingSystem.Unknown;
}

/**
 * Hook que devuelve el sistema operativo detectado del navegador actual.
 *
 * SSR-safe: si `navigator` no existe en el entorno de ejecución (Node/SSR),
 * devuelve `Unknown` sin lanzar excepción.
 *
 * @returns El OperatingSystem del visitante actual.
 */
export function useDetectedOS(): OperatingSystem {
  const [os] = useState<OperatingSystem>(() => {
    if (typeof navigator === 'undefined') return OperatingSystem.Unknown;
    return detectOSFromUserAgent(navigator.userAgent);
  });
  return os;
}
