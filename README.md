# FrameHUD

> Overlay de FPS ligero para gamers — Windows y macOS

FrameHUD es un contador de FPS transparente y siempre-encima que muestra los fotogramas por segundo en tiempo real sobre cualquier juego. No requiere inyección de DLL — seguro con sistemas anti-cheat.

> **Cómo mide:** FrameHUD lee la cadencia de fotogramas compuestos en pantalla (DWM en Windows; en el resto, el reloj de redibujado sincronizado a vsync del overlay). Funciona mejor en modo ventana y pantalla completa sin exclusividad; los juegos en pantalla completa exclusiva pueden reportar la tasa de refresco del monitor en lugar del FPS interno del juego.

## Características

- FPS en tiempo real
- Gráfica de frame times (últimos 120 fotogramas)
- Percentiles 1% Low / 0.1% Low
- Umbral de alerta de FPS (cambia de color cuando baja del objetivo)
- Limitador de refresco (capa la tasa de redibujado del propio overlay para ahorrar energía)
- Estadísticas de sesión (promedio, mínimo, máximo)
- Atajo de teclado global para mostrar/ocultar (por defecto: F9)
- Posición, tamaño y opacidad configurables

## Descarga

Visita [framehud.camilomunoz.dev](https://framehud.camilomunoz.dev) — la landing detecta tu sistema operativo automáticamente.

## Compilar desde el código fuente

**Requisitos:** Rust 1.77+

```bash
cd app
cargo build --release
```

**Notas por plataforma:** En macOS, el FPS se deriva de la cadencia de redibujado del propio overlay sincronizada a vsync (una fuente nativa con CVDisplayLink es una mejora futura planeada). En Windows, FrameHUD usa la API de timestamps de composición de DWM para medir los frames.

## Lanzar un release

1. Mueve los cambios de "Sin publicar" a una sección nueva en [`CHANGELOG.md`](CHANGELOG.md) (ej. `## [0.2.0] - 2026-07-01`) y sube la versión en `app/Cargo.toml`.
2. Corta el release:

```bash
pnpm release v0.2.0          # crea y empuja el tag anotado
pnpm release v0.2.0 --force  # re-cortar un release existente
```

`pnpm release` crea un **tag anotado** cuyo mensaje es la sección de `CHANGELOG.md` y lo empuja. El push dispara el workflow **Build & Release**, que publica el GitHub Release **con ese mismo changelog** y adjunta los binarios de Windows (instalador `.exe` + portátil) y macOS (`.dmg`).

## Configuración

Ubicación del archivo de configuración:
- **Windows:** `%APPDATA%\framehud\config.toml`
- **macOS:** `~/Library/Application Support/framehud/config.toml`

## Licencia

MIT
