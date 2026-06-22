/**
 * Tier de rendimiento según FPS.
 * Centraliza los umbrales para que fpsColorClass y fpsBgColorClass
 * no dupliquen la lógica de decisión.
 */
const FpsTier = {
  Green: 'green',
  Yellow: 'yellow',
  Red: 'red',
} as const;
type FpsTier = (typeof FpsTier)[keyof typeof FpsTier];

/**
 * Clasifica un valor de FPS en un tier de rendimiento.
 * - Verde  (≥ 60): rendimiento óptimo.
 * - Amarillo (≥ 48): rendimiento aceptable.
 * - Rojo   (< 48): rendimiento bajo, alerta activa.
 *
 * @param fps - Valor de FPS a clasificar.
 * @returns El tier de rendimiento correspondiente.
 */
function fpsTier(fps: number): FpsTier {
  if (fps >= 60) return FpsTier.Green;
  if (fps >= 48) return FpsTier.Yellow;
  return FpsTier.Red;
}

const TEXT_CLASS: Record<FpsTier, string> = {
  [FpsTier.Green]: 'text-green-400',
  [FpsTier.Yellow]: 'text-yellow-400',
  [FpsTier.Red]: 'text-red-400',
};

const BG_CLASS: Record<FpsTier, string> = {
  [FpsTier.Green]: 'bg-green-400',
  [FpsTier.Yellow]: 'bg-yellow-400',
  [FpsTier.Red]: 'bg-red-400',
};

/**
 * Devuelve la clase de color de texto Tailwind según los FPS actuales.
 * Replica la lógica de umbral de la app real:
 * - Verde  (≥ 60): rendimiento óptimo.
 * - Amarillo (≥ 48): rendimiento aceptable.
 * - Rojo   (< 48): rendimiento bajo, alerta activa.
 *
 * @param fps - Valor de FPS a clasificar.
 * @returns Clase Tailwind de color de texto (`text-*`).
 */
export function fpsColorClass(fps: number): string {
  return TEXT_CLASS[fpsTier(fps)];
}

/**
 * Devuelve la clase de color de fondo Tailwind según los FPS actuales.
 * Usa los mismos umbrales que {@link fpsColorClass}, pensada para colorear
 * las barras de la sparkline del overlay.
 * - Verde  (≥ 60): `bg-green-400`
 * - Amarillo (≥ 48): `bg-yellow-400`
 * - Rojo   (< 48): `bg-red-400`
 *
 * @param fps - Valor de FPS a clasificar.
 * @returns Clase Tailwind de color de fondo (`bg-*`).
 */
export function fpsBgColorClass(fps: number): string {
  return BG_CLASS[fpsTier(fps)];
}
