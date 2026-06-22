/**
 * Una feature mostrada en la sección Features de la landing.
 * Fuente única de verdad — los componentes importan desde aquí
 * y nunca redefinen este array (DRY).
 */
export interface Feature {
  /** Emoji o glifo representativo. Sin librerías de iconos externas. */
  readonly icon: string;
  /** Nombre corto de la feature, visible como título de la card. */
  readonly title: string;
  /** Descripción breve de la feature. En español. */
  readonly description: string;
}

/**
 * Lista completa de features de FrameHUD.
 * Importar este array desde cualquier componente que necesite mostrarlo.
 * Readonly en todos los niveles para evitar mutaciones accidentales.
 */
export const FEATURES: readonly Feature[] = [
  {
    icon: '⚡',
    title: 'FPS en tiempo real',
    description: 'El contador de fotogramas por segundo, siempre encima de tu juego.',
  },
  {
    icon: '📈',
    title: 'Frame time graph',
    description: 'Mini-gráfica del historial de frame times para detectar stutters.',
  },
  {
    icon: '📉',
    title: '1% Low / 0.1% Low',
    description: 'Los percentiles peores: la métrica real de fluidez, no solo el promedio.',
  },
  {
    icon: '🚨',
    title: 'Alerta de FPS',
    description: 'El overlay cambia de color cuando los FPS caen bajo tu umbral.',
  },
  {
    icon: '🔋',
    title: 'Limitador de refresco',
    description: 'Capa la tasa de redibujado del overlay para ahorrar energía.',
  },
  {
    icon: '📊',
    title: 'Estadísticas de sesión',
    description: 'Promedio, mínimo y máximo de FPS durante tu sesión de juego.',
  },
];
