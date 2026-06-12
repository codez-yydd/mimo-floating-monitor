# MiMo Token Monitor

English | [简体中文](README-zh.md)

A glassmorphism floating widget for monitoring your MiMo Token Plan usage in real time. Built with Tauri 2 + Vue 3. Developed with the assistance of MiMo v2.5 Pro.

## Features

- **Real-time Usage Monitoring** — Track your Token Plan balance and consumption as it happens
- **Usage Trend Charts** — Visualize historical usage with interactive ECharts graphs
- **Glassmorphism Floating Window** — A beautiful translucent overlay that blends into your desktop
- **Click Through Mode** — Pass mouse events to underlying windows when needed
- **System Tray Integration** — Minimize to tray with quick-access context menu
- **Auto Start** — Launch automatically when your system boots
- **Window Position Memory** — Remembers where you left the widget across sessions
- **Offline Cache** — Displays cached data when the network is unavailable

## Screenshots

| Dashboard | Settings |
|-----------|----------|
| ![Dashboard](docs/images/dashboard.png) | ![Settings](docs/images/settings.png) |

## Tech Stack

| Layer | Technology |
|-------|------------|
| Frontend | Vue 3, TypeScript, Vite, Element Plus, ECharts, Pinia |
| Backend | Tauri 2, Rust |

## Requirements

- Node.js >= 18
- Rust Stable
- Windows: Visual Studio Build Tools (install "Desktop development with C++")
- macOS: Xcode Command Line Tools

## Quick Start

### 1. Install Rust

**Windows**

```powershell
winget install Rustlang.Rustup
# Restart terminal, then run:
rustup set profile minimal
rustup toolchain install stable-x86_64-pc-windows-msvc
rustup default stable-x86_64-pc-windows-msvc
```

**macOS**

```bash
brew install rustup-init
rustup-init
source "$HOME/.cargo/env"
```

### 2. Install dependencies and run

```bash
git clone https://github.com/Chacca/mimo-floating-monitor.git
cd mimo-floating-monitor
npm install
npm run tauri dev
```

### 3. Build for production

```bash
npm run tauri build
```

## Configuration

| Option | Description |
|--------|-------------|
| **Cookie** | Browser session cookie for MiMo platform authentication |
| **Refresh Interval** | Data polling interval (seconds) |
| **Auto Start** | Launch on system boot |
| **Click Through** | Pass clicks to windows below |
| **Always On Top** | Keep the widget above all windows |
| **Background Opacity** | Adjust glassmorphism transparency level |

## Troubleshooting

**`cargo metadata failed` / `cargo not found`**

Rust toolchain is not installed or not in PATH. Restart your terminal after installation, or restart your computer. Verify with `cargo --version`.

**`link.exe not found`**

Visual Studio Build Tools is missing. Download from [here](https://visualstudio.microsoft.com/downloads/) and install "Desktop development with C++".

**`error reading rustc version` after interrupted install**

```powershell
rustup toolchain uninstall stable-x86_64-pc-windows-msvc
rustup set profile minimal
rustup toolchain install stable-x86_64-pc-windows-msvc
rustup default stable-x86_64-pc-windows-msvc
```

## Project Structure

```
mimo-floating-monitor/
├── src/                          # Vue 3 frontend
│   ├── components/               # UI components
│   ├── composables/              # Composable functions
│   ├── stores/                   # Pinia state management
│   ├── types/                    # TypeScript type definitions
│   ├── utils/                    # Utility functions
│   ├── App.vue                   # Main window entry
│   └── SettingsApp.vue           # Settings window entry
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── config.rs             # Configuration management
│   │   ├── lib.rs                # Tauri plugin setup
│   │   ├── main.rs               # Application entry point
│   │   └── mimo_usage.rs         # MiMo API client
│   └── tauri.conf.json           # Tauri configuration
├── index.html                    # Main window HTML
├── settings.html                 # Settings window HTML
└── package.json                  # Node.js dependencies
```

## Disclaimer

This project is **NOT** affiliated with Xiaomi or MiMo. MiMo and related trademarks belong to their respective owners. This project is an independent community tool designed to help users monitor their Token Plan usage.

## License

MIT License — Copyright (c) 2026 Chacca
