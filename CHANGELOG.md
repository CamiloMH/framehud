# Changelog

Todos los cambios notables de FrameHUD se documentan en este archivo.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es/1.1.0/) y el
proyecto usa [Versionado Semántico](https://semver.org/lang/es/). Antes de cortar
un release, mueve los cambios de "Sin publicar" a una nueva sección de versión.

## [Sin publicar]

## [0.1.0] - 2026-06-21

### Añadido

- Overlay de FPS transparente, siempre-encima y click-through para Windows y macOS, sin inyección de DLL (seguro con anti-cheat).
- Medición de FPS por cadencia de composición: DWM en Windows; reloj de redibujado sincronizado a vsync del overlay en el resto.
- Gráfica de frame times, percentiles 1% Low / 0.1% Low y estadísticas de sesión (promedio, mínimo, máximo).
- Umbral de alerta de FPS con cambio de color (verde / amarillo / rojo).
- Limitador de la tasa de redibujado del overlay para ahorrar energía.
- Atajo de teclado global (F9 por defecto) para mostrar y ocultar el overlay.
- Posición, tamaño y opacidad configurables vía `config.toml`.
- Instalador para Windows con Inno Setup, además de un binario portátil.
- Landing page (React + Vite + Three.js) con detección de sistema operativo y descargas.

[Sin publicar]: https://github.com/CamiloMH/framehud/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/CamiloMH/framehud/releases/tag/v0.1.0
