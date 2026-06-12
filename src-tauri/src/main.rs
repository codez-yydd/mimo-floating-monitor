#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/**
 * main.rs
 * Tauri 2 可执行文件入口
 * 调用 lib 中的 run 函数启动应用
 */

fn main() {
    mimo_floating_monitor_lib::run()
}
