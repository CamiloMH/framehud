# FrameHUD

> Overlay de FPS para gamers — Windows

FrameHUD es un contador de FPS transparente y siempre-encima que muestra el **FPS real de tu juego** en tiempo real, sobre cualquier juego en ventana o pantalla completa sin exclusividad. **No inyecta ninguna DLL** en el juego — es seguro con sistemas anti-cheat.

> **Cómo mide:** FrameHUD lee la tasa real de *Present* del juego en foco a través de **Event Tracing for Windows (ETW)**, el proveedor `Microsoft-Windows-DXGI` — el mismo mecanismo que usa Intel PresentMon. Es observación pasiva del sistema operativo, sin inyección. **Requiere ejecutarse como administrador** (los proveedores ETW de gráficos necesitan elevación); el instalador pide la elevación automáticamente con una sola ventana de UAC. Sin admin, FrameHUD igual abre pero muestra la cadencia de redibujado del propio overlay en vez del FPS del juego.

## Características

- **FPS real del juego en foco** (vía ETW, sin inyección)
- Gráfica de frame times (últimos 120 fotogramas)
- Percentiles 1% Low / 0.1% Low y estadísticas de sesión (promedio, mínimo, máximo)
- Umbral de alerta de FPS (cambia de color cuando baja del objetivo)
- Limitador de la tasa de redibujado del overlay para ahorrar energía
- Overlay transparente, siempre-encima y click-through
- **Modo edición** para mover y redimensionar el overlay; persiste posición y tamaño
- Atajos de teclado globales y configuración por `config.toml`

## Atajos de teclado

| Tecla | Acción |
|-------|--------|
| **F9** | Mostrar / ocultar el overlay |
| **F8** | Modo edición: arrastrar para mover, bordes/rueda para redimensionar, **✕** para cerrar |

## Descarga

Visita [framehud.camilomunoz.dev](https://framehud.camilomunoz.dev) para descargar la última versión.

> **Primera ejecución:** los binarios aún no están firmados, así que Windows SmartScreen avisa que el editor es desconocido. Es normal y seguro: clic en _Más información_ → _Ejecutar de todas formas_. Luego aparece el UAC para conceder los permisos de administrador que necesita la lectura de FPS por ETW.

## Compilar desde el código fuente

**Requisitos:** Rust 1.77+ y Windows.

```bash
cd app
cargo build --release
```

Para ver el FPS real del juego en desarrollo, ejecuta desde una **terminal de administrador** (los builds de debug no fuerzan la elevación):

```bash
cargo run --release
```

## Lanzar un release

1. Mueve los cambios de "Sin publicar" a una sección nueva en [`CHANGELOG.md`](CHANGELOG.md) (ej. `## [0.2.0] - 2026-07-01`) y sube la versión en `app/Cargo.toml`.
2. Corta el release:

```bash
pnpm release v0.2.0          # crea y empuja el tag anotado
pnpm release v0.2.0 --force  # re-cortar un release existente
```

`pnpm release` crea un **tag anotado** cuyo mensaje es la sección de `CHANGELOG.md` y lo empuja. El push dispara el workflow **Build & Release**, que publica el GitHub Release **con ese mismo changelog** y adjunta los binarios de Windows (instalador `.exe` + portátil).

## Configuración

Archivo de configuración: `%APPDATA%\framehud\config.toml`

## Licencia

MIT
