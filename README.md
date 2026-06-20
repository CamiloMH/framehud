# FrameHUD

> Lightweight FPS overlay for gamers — Windows & macOS

FrameHUD is an always-on-top, transparent FPS counter that displays real-time frame rate over any game. No DLL injection required — safe with anti-cheat systems.

## Features

- Real-time FPS display
- Frame time graph (last 120 frames)
- 1% Low / 0.1% Low percentiles
- FPS alert threshold (color changes when below target)
- FPS limiter (cap framerate to save power/heat)
- Session statistics (avg, min, max)
- Global hotkey toggle (default: F9)
- Configurable position, size, and opacity

## Download

Visit [framehud.app](https://framehud.app) — the landing page auto-detects your OS.

## Build from source

**Requirements:** Rust 1.77+

```bash
cd app
cargo build --release
```

## Configuration

Config file location:
- **Windows:** `%APPDATA%\framehud\config.toml`
- **macOS:** `~/.config/framehud/config.toml`

## License

MIT
