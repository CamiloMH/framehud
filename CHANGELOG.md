# Changelog

Todos los cambios notables de FrameHUD se documentan en este archivo.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es/1.1.0/) y el
proyecto usa [Versionado Semántico](https://semver.org/lang/es/). Antes de cortar
un release, mueve los cambios de "Sin publicar" a una nueva sección de versión.

## [Sin publicar]

### Añadido

- **FPS real del juego** vía Event Tracing for Windows (proveedor `Microsoft-Windows-DXGI`): lee la tasa de *Present* del proceso en foco, sin inyección (seguro con anti-cheat). Requiere administrador; el binario lo solicita con UAC automático.
- Warm-up de 2 s al detectar un juego en foco para que el burst de carga no ensucie las estadísticas.
- **Modo edición** (F8): mover arrastrando, redimensionar por bordes/esquinas o rueda, y botón ✕ para cerrar; persiste posición y tamaño.

### Cambiado

- En Windows release, la consola (cmd) ya no aparece (`windows_subsystem`).
- El overlay aplica el click-through en runtime (antes la ventana quedaba invisible).
- Fallback al reloj del overlay cuando ETW no está disponible (sin admin).

### Eliminado

- Soporte de macOS: el proyecto es ahora exclusivamente Windows (ETW no tiene equivalente en macOS).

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
