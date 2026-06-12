/**
 * config.rs
 * 应用配置管理模块
 * 负责配置和额度快照缓存的读写
 */

use crate::mimo_usage::UsageSnapshot;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub api_url: String,
    pub cookie: String,
    pub authorization: String,
    pub refresh_interval_seconds: u64,
    pub click_through: bool,
    #[serde(default = "default_transparency")]
    pub transparency: u8,
    pub window_x: Option<f64>,
    pub window_y: Option<f64>,
    pub api_platform_ph: String,
    pub auto_start: bool,
    #[serde(default = "default_true")]
    pub always_on_top: bool,
}

fn default_true() -> bool { true }

fn default_transparency() -> u8 { 80 }

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            api_url: "https://platform.xiaomimimo.com/api/v1/tokenPlan/usage".to_string(),
            cookie: String::new(),
            authorization: String::new(),
            refresh_interval_seconds: 60,
            click_through: false,
            transparency: default_transparency(),
            window_x: None,
            window_y: None,
            api_platform_ph: String::new(),
            auto_start: false,
            always_on_top: true,
        }
    }
}

/// 获取应用配置目录
fn config_dir() -> PathBuf {
    let dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("com.mimo.monitor");
    fs::create_dir_all(&dir).ok();
    dir
}

/// 配置文件路径
fn config_file_path() -> PathBuf {
    config_dir().join("config.json")
}

/// 额度快照缓存文件路径
fn snapshot_cache_path() -> PathBuf {
    config_dir().join("last_snapshot.json")
}

// ==================== 配置读写 ====================

pub fn load_config() -> AppConfig {
    let path = config_file_path();

    match fs::read_to_string(&path) {
        Ok(content) => match serde_json::from_str::<serde_json::Value>(&content) {
            Ok(value) => {
                let mut config: AppConfig = serde_json::from_value(value.clone())
                    .unwrap_or_else(|e| {
                        log::error!("配置文件解析失败，使用默认配置: {}", e);
                        AppConfig::default()
                    });

                // 兼容旧版 transparent 布尔配置
                if value.get("transparency").is_none() {
                    if let Some(enabled) = value.get("transparent").and_then(|v| v.as_bool()) {
                        config.transparency = if enabled { 100 } else { 0 };
                    }
                }
                config.transparency = config.transparency.min(100);

                log::info!("配置加载成功");
                config
            }
            Err(e) => {
                log::error!("配置文件解析失败，使用默认配置: {}", e);
                AppConfig::default()
            }
        },
        Err(_) => {
            log::info!("配置文件不存在，使用默认配置");
            AppConfig::default()
        }
    }
}

pub fn save_config(config: &AppConfig) -> Result<(), String> {
    let path = config_file_path();
    let json =
        serde_json::to_string_pretty(config).map_err(|e| format!("序列化配置失败: {}", e))?;
    fs::write(&path, json).map_err(|e| format!("写入配置文件失败: {}", e))?;
    log::info!("配置保存成功");
    Ok(())
}

// ==================== 额度快照缓存 ====================

/// 保存最近一次成功获取的额度快照到磁盘
pub fn save_snapshot_cache(snapshot: &UsageSnapshot) {
    let path = snapshot_cache_path();
    match serde_json::to_string_pretty(snapshot) {
        Ok(json) => {
            if let Err(e) = fs::write(&path, json) {
                log::error!("写入额度缓存失败: {}", e);
            }
        }
        Err(e) => {
            log::error!("序列化额度快照失败: {}", e);
        }
    }
}

/// 从磁盘加载上次缓存的额度快照
pub fn load_snapshot_cache() -> Option<UsageSnapshot> {
    let path = snapshot_cache_path();
    match fs::read_to_string(&path) {
        Ok(content) => match serde_json::from_str::<UsageSnapshot>(&content) {
            Ok(snapshot) => {
                log::info!("已加载缓存额度数据");
                Some(snapshot)
            }
            Err(e) => {
                log::warn!("缓存文件解析失败: {}", e);
                None
            }
        },
        Err(_) => None,
    }
}
