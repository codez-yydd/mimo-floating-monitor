/**
 * lib.rs
 * Tauri 2 库入口
 * 导出 run 函数供 main.rs 调用
 */

mod config;
mod mimo_usage;

use config::AppConfig;
use mimo_usage::{TokenUsageEntry, UsageSnapshot};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    window::Color,
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_autostart::ManagerExt;
use tokio::sync::Mutex;

pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub click_through: AtomicBool,
    pub always_on_top: AtomicBool,
}

// ==================== Tauri Commands ====================

#[tauri::command]
async fn get_config(state: tauri::State<'_, AppState>) -> Result<AppConfig, String> {
    let config = state.config.lock().await;
    Ok(config.clone())
}

#[tauri::command]
async fn save_config_cmd(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    config: AppConfig,
) -> Result<(), String> {
    config::save_config(&config)?;
    let transparency = config.transparency;
    let mut cached = state.config.lock().await;
    *cached = config;
    drop(cached);
    apply_transparency(&app, transparency)?;
    refresh_tray_menu(&app);
    let _ = app.emit("config-changed", ());
    Ok(())
}

#[tauri::command]
async fn fetch_usage(state: tauri::State<'_, AppState>) -> Result<UsageSnapshot, String> {
    let config = state.config.lock().await;
    let snapshot = mimo_usage::fetch_mimo_usage(&config).await;
    if snapshot.error_message.is_none()
        && (snapshot.total_credits.is_some()
            || snapshot.used_credits.is_some()
            || snapshot.balance_credits.is_some())
    {
        config::save_snapshot_cache(&snapshot);
    }
    Ok(snapshot)
}

#[tauri::command]
async fn fetch_token_usage(
    state: tauri::State<'_, AppState>,
    year: i32,
    month: Option<u32>,
) -> Result<Vec<TokenUsageEntry>, String> {
    let config = state.config.lock().await;
    mimo_usage::fetch_token_usage(&config, year, month).await
}

#[tauri::command]
async fn load_cached_snapshot() -> Result<Option<UsageSnapshot>, String> {
    Ok(config::load_snapshot_cache())
}

#[tauri::command]
async fn save_window_pos(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let config = state.config.lock().await;
    config::save_config(&config)?;
    Ok(())
}

#[tauri::command]
async fn set_click_through(
    app: AppHandle, enabled: bool, state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    apply_click_through(&app, enabled, &state)
}

#[tauri::command]
async fn set_transparency(
    app: AppHandle,
    level: u8,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let level = level.min(100);
    {
        let mut config = state.config.lock().await;
        config.transparency = level;
        config::save_config(&config)?;
    }
    apply_transparency(&app, level)?;
    refresh_tray_menu(&app);
    Ok(())
}

#[tauri::command]
async fn set_always_on_top(
    app: AppHandle, enabled: bool, state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    { let mut config = state.config.lock().await; config.always_on_top = enabled; config::save_config(&config)?; }
    state.always_on_top.store(enabled, Ordering::SeqCst);
    if let Some(window) = app.get_webview_window("main") {
        window.set_always_on_top(enabled).map_err(|e| format!("设置置顶失败: {}", e))?;
    }
    app.emit("config-changed", ()).map_err(|e| format!("发送事件失败: {}", e))?;
    Ok(())
}

#[tauri::command]
async fn show_window(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.show().map_err(|e| format!("显示窗口失败: {}", e))?;
        window.set_focus().map_err(|e| format!("设置焦点失败: {}", e))?;
    }
    Ok(())
}

#[tauri::command]
async fn hide_window(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.hide().map_err(|e| format!("隐藏窗口失败: {}", e))?;
    }
    Ok(())
}

fn open_settings_window_internal(app: &AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("settings") {
        window
            .show()
            .map_err(|e| format!("显示设置窗口失败: {}", e))?;
        let _ = window.unminimize();
        window
            .set_focus()
            .map_err(|e| format!("聚焦设置窗口失败: {}", e))?;
        return Ok(());
    }

    WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings.html".into()))
        .title("MiMo Token Monitor 设置")
        .inner_size(440.0, 640.0)
        .min_inner_size(400.0, 520.0)
        .decorations(true)
        .resizable(true)
        .center()
        .build()
        .map_err(|e| format!("创建设置窗口失败: {}", e))?;

    if let Some(window) = app.get_webview_window("settings") {
        disable_webview_context_menu(&window);
    }

    Ok(())
}

#[tauri::command]
async fn open_settings_window(app: AppHandle) -> Result<(), String> {
    open_settings_window_internal(&app)
}

#[tauri::command]
async fn snap_to_corner(app: AppHandle, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let window = app.get_webview_window("main").ok_or("窗口不存在")?;
    let monitor = window.current_monitor().map_err(|e| format!("获取显示器失败: {}", e))?.ok_or("无法获取显示器")?;
    let win_size = window.outer_size().map_err(|e| format!("获取窗口大小失败: {}", e))?;
    let m_pos = monitor.position();
    let m_size = monitor.size();
    let x = m_pos.x + m_size.width as i32 - win_size.width as i32 - 24;
    let y = m_pos.y + 24;
    window.set_position(tauri::Position::Physical(tauri::PhysicalPosition { x, y }))
        .map_err(|e| format!("设置窗口位置失败: {}", e))?;
    { let mut config = state.config.lock().await; config.window_x = Some(x as f64); config.window_y = Some(y as f64); let _ = config::save_config(&config); }
    Ok(())
}

#[tauri::command]
async fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let auto = app.autolaunch();
    if enabled { auto.enable().map_err(|e| format!("启用开机启动失败: {}", e))?; }
    else { auto.disable().map_err(|e| format!("禁用开机启动失败: {}", e))?; }
    Ok(())
}

#[tauri::command]
async fn get_autostart(app: AppHandle) -> Result<bool, String> {
    Ok(app.autolaunch().is_enabled().unwrap_or(false))
}

// ==================== 禁用 WebView 默认右键菜单 ====================

/// 关闭 WebView2 内置右键菜单（刷新、另存为、打印等）
fn disable_webview_context_menu(window: &tauri::WebviewWindow) {
    let _ = window.with_webview(|webview| {
        #[cfg(windows)]
        unsafe {
            use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings;
            if let Ok(core) = webview.controller().CoreWebView2() {
                if let Ok(settings) = core.Settings() {
                    let _ = settings.SetAreDefaultContextMenusEnabled(false);
                }
            }
        }
    });
}

// ==================== 窗口透明 ====================

fn apply_transparency(app: &AppHandle, transparency: u8) -> Result<(), String> {
    let transparency = transparency.min(100);
    if let Some(window) = app.get_webview_window("main") {
        // Windows WebView2 下窗口背景 alpha 非 0 时几乎不透底，1~100% 保持全透明，
        // 视觉遮罩完全由前端 CSS 卡片透明度控制
        let color = if transparency == 0 {
            Some(Color(0, 0, 0, 255))
        } else {
            Some(Color(0, 0, 0, 0))
        };
        window
            .set_background_color(color)
            .map_err(|e| format!("设置窗口背景失败: {}", e))?;
        apply_native_vibrancy(&window, transparency)?;
    }
    app.emit("transparency-changed", transparency)
        .map_err(|e| format!("发送事件失败: {}", e))?;
    Ok(())
}

/// macOS 原生 NSVisualEffectView，比 CSS backdrop-filter 更流畅、实时同步桌面变化
#[cfg(target_os = "macos")]
fn apply_native_vibrancy(
    window: &tauri::WebviewWindow,
    transparency: u8,
) -> Result<(), String> {
    use window_vibrancy::{
        apply_vibrancy, clear_vibrancy, NSVisualEffectMaterial, NSVisualEffectState,
    };

    let _ = clear_vibrancy(window);

    // 完全不透明或完全透明时不叠加原生模糊
    if transparency == 0 || transparency >= 100 {
        return Ok(());
    }

    let material = if transparency >= 60 {
        NSVisualEffectMaterial::HudWindow
    } else if transparency >= 30 {
        NSVisualEffectMaterial::UnderWindowBackground
    } else {
        NSVisualEffectMaterial::WindowBackground
    };

    apply_vibrancy(
        window,
        material,
        Some(NSVisualEffectState::Active),
        Some(18.0),
    )
    .map_err(|e| format!("设置原生透明效果失败: {}", e))
}

#[cfg(not(target_os = "macos"))]
fn apply_native_vibrancy(
    _window: &tauri::WebviewWindow,
    _transparency: u8,
) -> Result<(), String> {
    Ok(())
}

// ==================== 托盘菜单 ====================

fn apply_click_through(
    app: &AppHandle,
    enabled: bool,
    state: &AppState,
) -> Result<(), String> {
    {
        let mut config = state.config.blocking_lock();
        config.click_through = enabled;
        config::save_config(&config)?;
    }
    state.click_through.store(enabled, Ordering::SeqCst);
    if let Some(window) = app.get_webview_window("main") {
        window
            .set_ignore_cursor_events(enabled)
            .map_err(|e| format!("设置点击穿透失败: {}", e))?;
    }
    app.emit("toggle-click-through", enabled)
        .map_err(|e| format!("发送事件失败: {}", e))?;
    refresh_tray_menu(app);
    Ok(())
}

fn refresh_tray_menu(app: &AppHandle) {
    let click_through = app
        .try_state::<AppState>()
        .and_then(|state| state.config.try_lock().ok().map(|c| c.click_through))
        .unwrap_or(false);
    if let Ok(menu) = build_tray_menu(app, click_through) {
        if let Some(tray) = app.tray_by_id("main") {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

fn build_tray_menu(
    app: &AppHandle,
    click_through: bool,
) -> Result<Menu<tauri::Wry>, Box<dyn std::error::Error>> {
    let click_through_item = CheckMenuItem::with_id(
        app,
        "click_through",
        "点击穿透",
        true,
        click_through,
        None::<&str>,
    )?;

    Ok(Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "toggle_show", "显示/隐藏悬浮窗", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &click_through_item,
            &MenuItem::with_id(app, "settings", "打开配置", true, None::<&str>)?,
            &MenuItem::with_id(app, "refresh", "立即刷新", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?,
        ],
    )?)
}

fn handle_tray_menu_event(app: &AppHandle, event: &MenuEvent) {
    match event.id().as_ref() {
        "toggle_show" => {
            if let Some(w) = app.get_webview_window("main") {
                if w.is_visible().unwrap_or(false) {
                    let _ = w.eval(
                        "if (window.__mimoAnimateHide) { \
                           window.__mimoAnimateHide(); \
                         } else { \
                           window.__TAURI__.core.invoke('hide_window'); \
                         }",
                    );
                } else {
                    let _ = w.show();
                    let _ = w.set_focus();
                    let _ = w.eval(
                        "requestAnimationFrame(function(){ \
                           if (window.__mimoAnimateShow) { \
                             window.__mimoAnimateShow(); \
                           } else { \
                             var s = document.querySelector('.card-shell'); \
                             if (s) { s.style.transform = ''; s.style.opacity = ''; } \
                           } \
                         })",
                    );
                }
            }
        }
        "click_through" => {
            let enabled = app
                .try_state::<AppState>()
                .and_then(|state| state.config.try_lock().ok().map(|c| !c.click_through))
                .unwrap_or(false);
            if let Some(state) = app.try_state::<AppState>() {
                let _ = apply_click_through(app, enabled, &state);
            }
        }
        "settings" => {
            let _ = open_settings_window_internal(app);
        }
        "refresh" => {
            let _ = app.emit("refresh-usage", ());
        }
        "quit" => {
            app.exit(0);
        }
        _ => {}
    }
}

fn setup_tray(app: &AppHandle, click_through: bool) -> Result<(), Box<dyn std::error::Error>> {
    let menu = build_tray_menu(app, click_through)?;

    // tauri.conf.json 已创建 id 为 main 的托盘图标，直接挂载菜单，避免重复创建
    if let Some(tray) = app.tray_by_id("main") {
        tray.set_menu(Some(menu))?;
        tray.set_show_menu_on_left_click(true)?;
        tray.on_menu_event(|app, event| handle_tray_menu_event(app, &event));
    } else {
        let _tray = TrayIconBuilder::with_id("main")
            .menu(&menu)
            .tooltip("MiMo Token Monitor")
            .show_menu_on_left_click(true)
            .on_menu_event(|app, event| handle_tray_menu_event(app, &event))
            .build(app)?;
    }

    Ok(())
}

// ==================== 应用启动 ====================

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .setup(|app| {
            let initial_config = config::load_config();
            let initial_ct = initial_config.click_through;
            let initial_aot = initial_config.always_on_top;
            let initial_transparency = initial_config.transparency;
            let saved_x = initial_config.window_x;
            let saved_y = initial_config.window_y;

            app.manage(AppState {
                config: Mutex::new(initial_config.clone()),
                click_through: AtomicBool::new(initial_ct),
                always_on_top: AtomicBool::new(initial_aot),
            });

            let handle = app.handle().clone();
            setup_tray(&handle, initial_ct).expect("托盘菜单创建失败");

            // 恢复窗口位置
            if let (Some(x), Some(y)) = (saved_x, saved_y) {
                if let Some(window) = handle.get_webview_window("main") {
                    let _ = window.set_position(tauri::Position::Physical(tauri::PhysicalPosition { x: x as i32, y: y as i32 }));
                }
            }

            // 恢复始终置顶
            if initial_aot {
                if let Some(window) = handle.get_webview_window("main") { let _ = window.set_always_on_top(true); }
            }

            // 恢复点击穿透
            if initial_ct {
                if let Some(window) = handle.get_webview_window("main") { let _ = window.set_ignore_cursor_events(true); }
            }

            // 恢复透明背景
            apply_transparency(&handle, initial_transparency).expect("设置透明背景失败");

            // 禁用默认右键菜单
            if let Some(window) = handle.get_webview_window("main") {
                disable_webview_context_menu(&window);
            }

            // 监听窗口移动
            if let Some(window) = handle.get_webview_window("main") {
                let app_handle = handle.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::Moved(position) = event {
                        if let Some(state) = app_handle.try_state::<AppState>() {
                            if let Ok(mut config) = state.config.try_lock() {
                                config.window_x = Some(position.x as f64);
                                config.window_y = Some(position.y as f64);
                            }
                        }
                    }
                });
            }

            log::info!("MiMo Token Monitor 启动完成");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config, save_config_cmd, fetch_usage, fetch_token_usage,
            load_cached_snapshot, save_window_pos,
            set_click_through, set_always_on_top, set_transparency, show_window, hide_window,
            open_settings_window, snap_to_corner, set_autostart, get_autostart,
        ])
        .run(tauri::generate_context!())
        .expect("启动 MiMo Token Monitor 失败");
}
