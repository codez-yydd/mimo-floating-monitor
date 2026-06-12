# MiMo Token Monitor

一个轻量级、跨平台的桌面悬浮窗工具，用于实时监控 MiMo Token Plan 额度使用情况。

[English](README.md) | 简体中文

---

## 功能特性

### 实时额度监控

在桌面实时查看 MiMo Token Plan 使用情况：

* 已使用额度
* 剩余额度
* 总额度
* 使用百分比

支持：

```text
9.20B
9,200,000,000
```

双格式显示。

---

### Token 消耗趋势图

基于 ECharts 构建。

支持：

* 按日统计
* 按月统计
* 平滑动画
* 交互式 Tooltip
* 完整日期显示
* M / B 单位换算

示例：

```text
2026-06-11

消耗 Token

1,142,820,082

1,142.82M

1.14B
```

---

### 毛玻璃悬浮窗

支持：

* 深色主题
* 毛玻璃模糊效果
* 背景透明度调节
* 始终置顶

适合作为长期桌面常驻监控工具。

---

### 点击穿透

开启后：

* 窗口保持可见
* 鼠标操作直接穿透悬浮窗
* 不影响背后应用正常使用

可通过托盘菜单快速开启或关闭。

---

### 系统托盘常驻

支持：

* 显示 / 隐藏悬浮窗
* 打开配置
* 立即刷新
* 吸附到右上角
* 开机自启
* 点击穿透
* 始终置顶
* 退出应用

---

### 开机启动

支持：

* macOS
* Windows

系统登录后自动启动。

---

### 窗口位置记忆

自动保存窗口位置。

支持：

```text
拖动窗口
关闭应用
重新启动
恢复上次位置
```

---

### 离线缓存

网络异常时：

* 显示最近一次成功获取的数据
* 恢复网络后自动刷新

避免因网络波动导致监控失效。

---

## 项目截图

### 主界面

![Dashboard](docs/images/dashboard.png)

### 设置页面

![Settings](docs/images/settings.png)

### 托盘菜单

![Tray Menu](docs/images/tray.png)

---

## 技术栈

| 层级   | 技术                        |
| ---- | ------------------------- |
| 前端   | Vue 3 + TypeScript + Vite |
| UI   | Element Plus              |
| 图表   | ECharts + vue-echarts     |
| 状态管理 | Pinia                     |
| 桌面框架 | Tauri 2                   |
| 后端   | Rust                      |

---

## 环境要求

* Node.js >= 18
* Rust Stable
* Tauri 2 运行环境

macOS：

```bash
xcode-select --install
```

更多说明：

https://v2.tauri.app/start/prerequisites/

---

## 快速开始

### 克隆项目

```bash
git clone https://github.com/YOUR_USERNAME/mimo-floating-monitor.git

cd mimo-floating-monitor
```

### 安装依赖

```bash
npm install
```

### 开发模式运行

```bash
npm run tauri dev
```

### 构建发布版本

```bash
npm run tauri build
```

构建产物位于：

```text
src-tauri/target/release/bundle/
```

生成：

```text
macOS:
.app
.dmg

Windows:
.exe
.msi
```

---

## 配置说明

打开：

```text
托盘菜单
→ 打开配置
```

可配置项：

| 配置项    | 说明          |
| ------ | ----------- |
| Cookie | MiMo 登录认证信息 |
| 刷新间隔   | 自动刷新周期      |
| 开机启动   | 系统登录自动启动    |
| 点击穿透   | 鼠标穿透悬浮窗     |
| 始终置顶   | 保持窗口最前      |
| 背景透明度  | 调节窗口透明度     |

---

## 认证说明

当前版本通过浏览器登录态访问 MiMo 平台接口。

首次使用需要从已登录浏览器获取认证信息。

未来版本计划支持：

* 自动读取浏览器登录态
* 一键导入认证信息
* 自动刷新认证状态

---

## 路线图

### v1.x

* [x] MiMo额度监控
* [x] Token消耗趋势图
* [x] 开机启动
* [x] 点击穿透
* [x] 系统托盘
* [x] 窗口位置记忆
* [x] 右上角吸附

### v2.x

* [ ] Claude Code 使用量统计
* [ ] Codex 使用量统计
* [ ] 多账号支持
* [ ] 数据导出
* [ ] 自动浏览器认证

### v3.x

* [ ] macOS 小组件
* [ ] Windows 小组件
* [ ] 桌宠模式
* [ ] Live2D
* [ ] AI 使用量统一监控中心

---

## 项目结构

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
├── README.md
└── README-zh.md
```

---

## 免责声明

本项目与小米（Xiaomi）及 MiMo 官方无任何关联。

MiMo 及相关名称、商标归其对应权利人所有。

本项目仅为独立开发的社区工具，旨在帮助用户更方便地查看和管理 MiMo Token Plan 使用情况。

---

## 开源协议

MIT License

Copyright (c) 2026 Chacca
