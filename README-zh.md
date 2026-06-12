# MiMo Token Monitor

[English](README.md) | 简体中文

一款毛玻璃风格的桌面悬浮窗工具，用于实时监控 MiMo Token Plan 额度使用情况。基于 Tauri 2 + Vue 3 构建。本项目由 MiMo v2.5 Pro 辅助开发。

## 功能特性

- **实时额度监控** — 实时追踪 Token Plan 余额与消耗
- **Token 消耗趋势图** — 基于 ECharts 的交互式历史用量图表
- **毛玻璃悬浮窗** — 精美半透明悬浮窗口，自然融入桌面
- **点击穿透** — 需要时将鼠标事件传递至下层窗口
- **系统托盘集成** — 最小化到托盘，提供快捷菜单操作
- **开机自启** — 系统登录后自动启动
- **窗口位置记忆** — 跨会话记忆窗口位置
- **离线缓存** — 网络不可用时显示缓存数据

## 项目截图

| 主界面 | 设置页面 |
|--------|----------|
| ![Dashboard](docs/images/dashboard.png) | ![Settings](docs/images/settings.png) |

## 技术栈

| 层级 | 技术 |
|------|------|
| 前端 | Vue 3, TypeScript, Vite, Element Plus, ECharts, Pinia |
| 后端 | Tauri 2, Rust |

## 环境要求

- Node.js >= 18
- Rust Stable
- Windows: Visual Studio Build Tools（安装"使用 C++ 的桌面开发"）
- macOS: Xcode Command Line Tools

## 快速开始

### 1. 安装 Rust

**Windows**

```powershell
winget install Rustlang.Rustup
# 重启终端后执行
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

### 2. 配置 Cargo 国内镜像（推荐）

首次启动项目时需要下载大量 Rust 依赖，国内网络环境下速度较慢，建议提前配置镜像加速。

创建或编辑 `~/.cargo/config.toml`（Windows 路径为 `C:\Users\你的用户名\.cargo\config.toml`）：

```toml
[source.crates-io]
replace-with = "ustc"

[source.ustc]
registry = "sparse+https://mirrors.ustc.edu.cn/crates.io-index/"
```

> 也可以使用其他镜像源：清华 `sparse+https://mirrors.tuna.tsinghua.edu.cn/crates.io-index/`、字节 `sparse+https://rsproxy.cn/crates.io-index/`

### 3. 安装依赖并启动

```bash
git clone https://github.com/Chacca/mimo-floating-monitor.git
cd mimo-floating-monitor

# 配置 npm 国内镜像（可选，加速前端依赖安装）
npm config set registry https://registry.npmmirror.com

npm install
npm run tauri dev
```

### 4. 构建发布版本

```bash
npm run tauri build
```

## 配置说明

| 配置项 | 说明 |
|--------|------|
| **Cookie** | 浏览器会话 Cookie，用于 MiMo 平台认证 |
| **刷新间隔** | 数据轮询间隔（秒） |
| **开机启动** | 系统登录后自动启动 |
| **点击穿透** | 鼠标点击穿透悬浮窗 |
| **始终置顶** | 窗口保持在所有窗口之上 |
| **背景透明度** | 调节毛玻璃透明度 |

## 常见问题

**`cargo metadata failed` / `cargo not found`**

Rust 工具链未正确安装或未加入 PATH。安装完成后重启终端，若仍不行则重启电脑，再验证 `cargo --version`。

**`link.exe not found`**

未安装 Visual Studio Build Tools。前往 [下载页面](https://visualstudio.microsoft.com/downloads/) 安装"使用 C++ 的桌面开发"组件。

**Rust 安装中断导致 `error reading rustc version`**

```powershell
rustup toolchain uninstall stable-x86_64-pc-windows-msvc
rustup set profile minimal
rustup toolchain install stable-x86_64-pc-windows-msvc
rustup default stable-x86_64-pc-windows-msvc
```

## 项目结构

```
mimo-floating-monitor/
├── src/                          # Vue 3 前端
│   ├── components/               # 页面组件
│   ├── composables/              # 组合式函数
│   ├── stores/                   # Pinia 状态管理
│   ├── types/                    # TypeScript 类型定义
│   ├── utils/                    # 工具函数
│   ├── App.vue                   # 主窗口入口
│   └── SettingsApp.vue           # 设置窗口入口
├── src-tauri/                    # Rust 后端
│   ├── src/
│   │   ├── config.rs             # 配置管理
│   │   ├── lib.rs                # Tauri 插件配置
│   │   ├── main.rs               # 应用入口
│   │   └── mimo_usage.rs         # MiMo API 客户端
│   └── tauri.conf.json           # Tauri 配置
├── index.html                    # 主窗口 HTML
├── settings.html                 # 设置窗口 HTML
└── package.json                  # Node.js 依赖
```

## 免责声明

本项目与小米（Xiaomi）及 MiMo 官方**无任何关联**。MiMo 及相关商标归其对应权利人所有。本项目仅为独立开发的社区工具，旨在帮助用户查看和管理 Token Plan 使用情况。

## 开源协议

MIT License — Copyright (c) 2026 Chacca
