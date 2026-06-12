# MiMo Token Monitor

A lightweight cross-platform desktop floating monitor for tracking MiMo Token Plan usage in real time.

English | [简体中文](README-zh.md)

---

## Features

### Real-time Usage Monitoring

Monitor your MiMo Token Plan usage directly from your desktop:

* Used Credits
* Remaining Credits
* Total Credits
* Usage Percentage

Supports both compact and detailed number formats:

```text
9.20B
9,200,000,000
```

---

### Usage Trend Charts

Built with ECharts.

Supports:

* Daily Usage Statistics
* Monthly Usage Statistics
* Smooth Animations
* Interactive Tooltips
* Full Date Display
* M / B Unit Formatting

Example:

```text
2026-06-11

Token Consumption

1,142,820,082

1,142.82M

1.14B
```

---

### Glassmorphism Floating Window

Features:

* Dark Theme
* Blur Effects
* Adjustable Transparency
* Always On Top

Designed for long-term desktop usage.

---

### Click Through Mode

When enabled:

* Window remains visible
* Mouse events pass through the window
* Does not interfere with other applications

Can be toggled from the tray menu.

---

### System Tray Integration

Quick access to:

* Show / Hide Window
* Open Settings
* Refresh Now
* Snap to Top Right
* Auto Start
* Click Through
* Always On Top
* Exit

---

### Auto Start

Supports:

* macOS
* Windows

Launch automatically when the system starts.

---

### Window Position Memory

Automatically restores the previous position after restarting the application.

---

### Offline Cache

When the network is unavailable:

* Displays the last successful usage data
* Automatically refreshes when the network is restored

---

## Screenshots

### Dashboard

![Dashboard](docs/images/dashboard.png)

### Settings

![Settings](docs/images/settings.png)

### Tray Menu

![Tray Menu](docs/images/tray.png)

---

## Tech Stack

| Layer             | Technology                |
| ----------------- | ------------------------- |
| Frontend          | Vue 3 + TypeScript + Vite |
| UI                | Element Plus              |
| Charts            | ECharts + vue-echarts     |
| State Management  | Pinia                     |
| Desktop Framework | Tauri 2                   |
| Backend           | Rust                      |

---

## Requirements

* Node.js >= 18
* Rust (Stable)
* Tauri 2 Prerequisites

macOS:

```bash
xcode-select --install
```

For more information:

https://v2.tauri.app/start/prerequisites/

---

## Quick Start

### Clone Repository

```bash
git clone https://github.com/YOUR_USERNAME/mimo-floating-monitor.git

cd mimo-floating-monitor
```

### Install Dependencies

```bash
npm install
```

### Run in Development Mode

```bash
npm run tauri dev
```

### Build

```bash
npm run tauri build
```

Build output:

```text
src-tauri/target/release/bundle/
```

Generated packages:

```text
macOS:
.app
.dmg

Windows:
.exe
.msi
```

---

## Configuration

Open:

```text
Tray Menu
→ Open Settings
```

Available settings:

| Option             | Description                |
| ------------------ | -------------------------- |
| Cookie             | MiMo authentication cookie |
| Refresh Interval   | Auto refresh interval      |
| Auto Start         | Launch on system startup   |
| Click Through      | Allow mouse click-through  |
| Always On Top      | Keep window above others   |
| Background Opacity | Adjust transparency        |

---

## Authentication

The current version accesses MiMo platform APIs using browser authentication.

You need to obtain authentication information from a logged-in browser session.

Future versions may support:

* Automatic browser session detection
* One-click authentication import
* Automatic authentication refresh

---

## Roadmap

### v1.x

* [x] MiMo Usage Monitor
* [x] Usage Trend Charts
* [x] Auto Start
* [x] Click Through
* [x] System Tray
* [x] Window Position Memory
* [x] Top Right Snap

### v2.x

* [ ] Claude Code Usage
* [ ] Codex Usage
* [ ] Multi-Account Support
* [ ] Data Export
* [ ] Automatic Browser Authentication

### v3.x

* [ ] macOS Widgets
* [ ] Windows Widgets
* [ ] Desktop Pet Mode
* [ ] Live2D
* [ ] Unified AI Usage Dashboard

---

## Project Structure

```text
mimo-floating-monitor
├── src
│   ├── components
│   ├── composables
│   ├── stores
│   ├── utils
│   ├── types
│   ├── App.vue
│   └── SettingsApp.vue
│
├── src-tauri
│   ├── src
│   │   ├── lib.rs
│   │   ├── config.rs
│   │   └── mimo_usage.rs
│   │
│   ├── icons
│   └── tauri.conf.json
│
├── index.html
├── settings.html
├── package.json
└── README.md
```

---

## Disclaimer

This project is NOT affiliated with Xiaomi or MiMo.

MiMo and all related trademarks belong to their respective owners.

This project is an independent community tool designed to help users monitor their Token Plan usage more conveniently.

---

## License

MIT License

Copyright (c) 2026 Chacca
