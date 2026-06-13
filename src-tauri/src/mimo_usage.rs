/**
 * mimo_usage.rs
 * MiMo API 请求与解析模块
 * 支持 MiMo 专用解析 + 通用字段猜测回退
 */

use crate::config::AppConfig;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/**
 * API 类型枚举
 * 根据 URL 域名自动识别
 */
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ApiType {
    MiMo,
    Generic,
}

/**
 * 使用情况快照
 * 与前端 UsageSnapshot 类型对应
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageSnapshot {
    pub total_credits: Option<f64>,
    pub used_credits: Option<f64>,
    pub balance_credits: Option<f64>,
    pub used_percent: Option<f64>,
    pub today_used_credits: Option<f64>,
    pub last_refresh_time: Option<String>,
    pub error_message: Option<String>,
    pub debug_raw_json: Option<String>,
    pub api_type: Option<ApiType>,
}

// ==================== API 类型检测 ====================

/// 根据 URL 域名自动检测 API 类型
pub fn detect_api_type(url: &str) -> ApiType {
    let lower = url.to_lowercase();
    if lower.contains("xiaomimimo.com") {
        ApiType::MiMo
    } else {
        ApiType::Generic
    }
}

// ==================== MiMo 专用解析器 ====================

/// 从 JSON 对象中提取 f64 数值，支持字符串和数字类型
fn get_number(obj: &Value, key: &str) -> Option<f64> {
    match obj.get(key) {
        Some(Value::Number(n)) => n.as_f64(),
        Some(Value::String(s)) => s.parse::<f64>().ok(),
        _ => None,
    }
}

/// 在 items 数组中查找指定 name 的条目
fn find_item_by_name<'a>(items: &'a [Value], name: &str) -> Option<&'a Value> {
    items.iter().find(|item| {
        item.get("name")
            .and_then(|v| v.as_str())
            .map(|s| s == name)
            .unwrap_or(false)
    })
}

/// MiMo 专用解析器
/// 严格按照真实 API 响应结构解析
///
/// 真实响应结构：
/// {
///   "code": 0,
///   "data": {
///     "usage":      { "items": [{ "name": "plan_total_token", "used": ..., "limit": ..., "percent": 0.24 }] },
///     "monthUsage": { "items": [{ "name": "month_total_token", "used": ..., "limit": ..., "percent": 0.37 }] }
///   }
/// }
pub fn parse_mimo_usage(json: &Value) -> Option<UsageSnapshot> {
    let data = json.get("data")?;

    // 从 data.usage.items 查找 plan_total_token（主计划额度）
    let usage_items = data
        .get("usage")
        .and_then(|u| u.get("items"))
        .and_then(|i| i.as_array());

    let month_items = data
        .get("monthUsage")
        .and_then(|u| u.get("items"))
        .and_then(|i| i.as_array());

    // 主计划额度
    let plan_item = usage_items.and_then(|items| find_item_by_name(items, "plan_total_token"));

    let (total, used, balance, percent) = if let Some(item) = plan_item {
        let t = get_number(item, "limit");
        let u = get_number(item, "used");
        let p = get_number(item, "percent").map(|v| v * 100.0); // 0.24 → 24.0
        let b = match (t, u) {
            (Some(limit), Some(used_val)) => Some(limit - used_val),
            _ => None,
        };
        (t, u, b, p)
    } else {
        // 回退：尝试 usage 顶层 percent
        let fallback_percent = data
            .get("usage")
            .and_then(|u| get_number(u, "percent"))
            .map(|v| v * 100.0);
        (None, None, None, fallback_percent)
    };

    // 本月已用：month_total_token
    let today_used = month_items
        .and_then(|items| find_item_by_name(items, "month_total_token"))
        .and_then(|item| get_number(item, "used"));

    // 百分比：优先接口返回，否则自动计算
    let used_percent = percent.or_else(|| {
        if let (Some(u), Some(t)) = (used, total) {
            if t > 0.0 {
                Some((u / t) * 100.0)
            } else {
                None
            }
        } else {
            None
        }
    });

    let has_any = total.is_some() || used.is_some() || balance.is_some();

    if has_any {
        Some(UsageSnapshot {
            total_credits: total,
            used_credits: used,
            balance_credits: balance,
            used_percent,
            today_used_credits: today_used,
            last_refresh_time: Some(chrono::Local::now().to_rfc3339()),
            error_message: None,
            debug_raw_json: None,
            api_type: Some(ApiType::MiMo),
        })
    } else {
        let raw_str = serde_json::to_string(json).unwrap_or_default();
        let truncated = if raw_str.len() > 500 {
            format!("{}...(truncated)", &raw_str[..500])
        } else {
            raw_str
        };
        Some(UsageSnapshot {
            error_message: Some("MiMo API 返回格式未识别，请检查接口地址".to_string()),
            debug_raw_json: Some(truncated),
            api_type: Some(ApiType::MiMo),
            ..Default::default()
        })
    }
}

// ==================== 通用解析器 ====================

/// 字段别名映射表
fn field_aliases() -> HashMap<&'static str, Vec<&'static str>> {
    let mut m = HashMap::new();

    m.insert(
        "balance",
        vec![
            "balance", "remain", "remaining", "available", "left",
            "quotaRemain", "creditBalance", "balanceCredits",
        ],
    );

    m.insert(
        "used",
        vec![
            "used", "consumed", "usedCredit", "creditUsed",
            "usedCredits", "todayUsedCredits",
        ],
    );

    m.insert(
        "total",
        vec![
            "total", "quota", "limit", "planTotal", "totalCredit",
            "credits", "totalCredits",
        ],
    );

    m.insert(
        "percent",
        vec![
            "percent", "usedPercent", "usagePercent", "percentage", "ratio",
        ],
    );

    m
}

/// 从 JSON 对象中尝试提取指定字段名的数值（忽略大小写）
fn extract_number(obj: &Value, aliases: &[&str]) -> Option<f64> {
    if let Some(map) = obj.as_object() {
        for alias in aliases {
            if let Some(val) = map.get(*alias) {
                if let Some(n) = val.as_f64() {
                    return Some(n);
                }
                if let Some(s) = val.as_str() {
                    if let Ok(n) = s.parse::<f64>() {
                        return Some(n);
                    }
                }
            }

            let alias_lower = alias.to_lowercase();
            for (key, val) in map {
                if key.to_lowercase() == alias_lower {
                    if let Some(n) = val.as_f64() {
                        return Some(n);
                    }
                    if let Some(s) = val.as_str() {
                        if let Ok(n) = s.parse::<f64>() {
                            return Some(n);
                        }
                    }
                }
            }
        }
    }
    None
}

/// 尝试从 JSON 中找到最可能是额度数据的对象
fn find_data_object(json: &Value) -> Value {
    if let Some(arr) = json.as_array() {
        if let Some(first) = arr.first() {
            return first.clone();
        }
    }

    if let Some(obj) = json.as_object() {
        if let Some(data) = obj.get("data") {
            if data.is_object() {
                return data.clone();
            }
            if let Some(arr) = data.as_array() {
                if let Some(first) = arr.first() {
                    return first.clone();
                }
            }
        }

        if let Some(result) = obj.get("result") {
            if result.is_object() {
                return result.clone();
            }
            if let Some(arr) = result.as_array() {
                if let Some(first) = arr.first() {
                    return first.clone();
                }
            }
        }
    }

    json.clone()
}

/// 通用解析器：兼容多种字段命名和嵌套结构
pub fn parse_generic_usage(json: &Value) -> UsageSnapshot {
    let aliases = field_aliases();
    let data_obj = find_data_object(json);

    let balance = extract_number(&data_obj, aliases.get("balance").unwrap());
    let used = extract_number(&data_obj, aliases.get("used").unwrap());
    let total = extract_number(&data_obj, aliases.get("total").unwrap());
    let percent = extract_number(&data_obj, aliases.get("percent").unwrap());

    let used_percent = if let Some(p) = percent {
        Some(p)
    } else if let (Some(u), Some(t)) = (used, total) {
        if t > 0.0 {
            Some((u / t) * 100.0)
        } else {
            None
        }
    } else {
        None
    };

    let has_any_field = balance.is_some() || used.is_some() || total.is_some();

    if has_any_field {
        UsageSnapshot {
            total_credits: total,
            used_credits: used,
            balance_credits: balance,
            used_percent,
            today_used_credits: None,
            last_refresh_time: Some(chrono::Local::now().to_rfc3339()),
            error_message: None,
            debug_raw_json: None,
            api_type: Some(ApiType::Generic),
        }
    } else {
        let raw_str = serde_json::to_string(json).unwrap_or_default();
        let truncated = if raw_str.len() > 500 {
            format!("{}...(truncated)", &raw_str[..500])
        } else {
            raw_str
        };

        UsageSnapshot {
            total_credits: None,
            used_credits: None,
            balance_credits: None,
            used_percent: None,
            today_used_credits: None,
            last_refresh_time: Some(chrono::Local::now().to_rfc3339()),
            error_message: Some("无法自动识别字段，请检查 API 返回格式".to_string()),
            debug_raw_json: Some(truncated),
            api_type: Some(ApiType::Generic),
        }
    }
}

// ==================== 统一解析入口 ====================

/// 根据 API 类型选择解析策略
/// MiMo API 优先使用专用解析器，失败时回退到通用解析器
pub fn parse_usage_json(json: &Value, api_type: &ApiType) -> UsageSnapshot {
    match api_type {
        ApiType::MiMo => {
            if let Some(snapshot) = parse_mimo_usage(json) {
                snapshot
            } else {
                log::warn!("MiMo 专用解析失败，回退到通用解析器");
                parse_generic_usage(json)
            }
        }
        ApiType::Generic => parse_generic_usage(json),
    }
}

// ==================== HTTP 请求 ====================

/// 请求 API 并解析返回
pub async fn fetch_mimo_usage(config: &AppConfig) -> UsageSnapshot {
    if config.api_url.is_empty() {
        return UsageSnapshot {
            error_message: Some("API URL 未配置".to_string()),
            ..Default::default()
        };
    }

    let api_type = detect_api_type(&config.api_url);

    let client = reqwest::Client::new();
    let mut request = client
        .get(&config.api_url)
        .header("Accept", "application/json")
        .header(
            "User-Agent",
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36",
        );

    if !config.cookie.is_empty() {
        request = request.header("Cookie", &config.cookie);
    }
    if !config.authorization.is_empty() {
        request = request.header("Authorization", &config.authorization);
    }

    log::info!("正在请求 API (类型: {:?})...", api_type);

    match request.send().await {
        Ok(response) => {
            let status = response.status();

            if !status.is_success() {
                let error_msg = format!("HTTP 请求失败: {}", status);
                log::error!("{}", error_msg);
                return UsageSnapshot {
                    error_message: Some(error_msg),
                    last_refresh_time: Some(chrono::Local::now().to_rfc3339()),
                    api_type: Some(api_type),
                    ..Default::default()
                };
            }

            match response.json::<Value>().await {
                Ok(json) => {
                    log::info!("API 响应解析成功");
                    parse_usage_json(&json, &api_type)
                }
                Err(e) => {
                    let error_msg = format!("JSON 解析失败: {}", e);
                    log::error!("{}", error_msg);
                    UsageSnapshot {
                        error_message: Some(error_msg),
                        last_refresh_time: Some(chrono::Local::now().to_rfc3339()),
                        api_type: Some(api_type),
                        ..Default::default()
                    }
                }
            }
        }
        Err(e) => {
            let error_msg = format!("网络请求失败: {}", e);
            log::error!("{}", error_msg);
            UsageSnapshot {
                error_message: Some(error_msg),
                last_refresh_time: Some(chrono::Local::now().to_rfc3339()),
                api_type: Some(api_type),
                ..Default::default()
            }
        }
    }
}

impl Default for UsageSnapshot {
    fn default() -> Self {
        Self {
            total_credits: None,
            used_credits: None,
            balance_credits: None,
            used_percent: None,
            today_used_credits: None,
            last_refresh_time: None,
            error_message: None,
            debug_raw_json: None,
            api_type: None,
        }
    }
}

// ==================== Token 消耗明细 API ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenUsageEntry {
    pub date: String,
    pub model: String,
    pub total_token: u64,
    pub request_count: u64,
    #[serde(default)]
    pub input_hit_token: u64,
    #[serde(default)]
    pub input_miss_token: u64,
    #[serde(default)]
    pub output_token: u64,
    #[serde(default)]
    pub input_audio_duration: u64,
}

/// POST 请求 token-plan/list 获取消耗明细
pub async fn fetch_token_usage(
    config: &AppConfig,
    year: i32,
    month: Option<u32>,
) -> Result<Vec<TokenUsageEntry>, String> {
    if config.cookie.is_empty() {
        return Err("Cookie 未配置".to_string());
    }

    let ph = if config.api_platform_ph.is_empty() {
        // 从 Cookie 中提取 api-platform_ph
        extract_ph_from_cookie(&config.cookie).unwrap_or_default()
    } else {
        config.api_platform_ph.clone()
    };

    let url = if ph.is_empty() {
        "https://platform.xiaomimimo.com/api/v1/usage/token-plan/list".to_string()
    } else {
        format!(
            "https://platform.xiaomimimo.com/api/v1/usage/token-plan/list?api-platform_ph={}",
            ph
        )
    };

    let client = reqwest::Client::new();

    let mut body = serde_json::json!({ "year": year });
    if let Some(m) = month {
        body["month"] = serde_json::json!(m);
    }

    let request = client
        .post(&url)
        .header("Cookie", config.cookie.as_str())
        .header(
            "User-Agent",
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36",
        )
        .json(&body);

    let cookie_preview = &config.cookie[..config.cookie.len().min(30)];
    log::info!("POST {} body={}", url, body);
    log::info!("Cookie 前30字符: [{}], 总长度: {}", cookie_preview, config.cookie.len());

    let response = request
        .send()
        .await
        .map_err(|e| format!("网络请求失败: {}", e))?;

    if !response.status().is_success() {
        let status = response.status();
        let body_text = response.text().await.unwrap_or_default();
        log::error!("HTTP {} 响应: {}", status, &body_text[..body_text.len().min(200)]);
        return Err(format!("HTTP {} - {}", status, &body_text[..body_text.len().min(100)]));
    }

    let json: Value = response
        .json()
        .await
        .map_err(|e| format!("JSON 解析失败: {}", e))?;

    let data = json
        .get("data")
        .and_then(|d| d.as_array())
        .ok_or("响应格式错误：data 不是数组")?;

    let entries: Vec<TokenUsageEntry> = data
        .iter()
        .filter_map(|item| {
            Some(TokenUsageEntry {
                date: item.get("date")?.as_str()?.to_string(),
                model: item.get("model")?.as_str()?.to_string(),
                total_token: item.get("totalToken")?.as_u64()?,
                request_count: item.get("requestCount")?.as_u64().unwrap_or(0),
                input_hit_token: item.get("inputHitToken").and_then(|v| v.as_u64()).unwrap_or(0),
                input_miss_token: item.get("inputMissToken").and_then(|v| v.as_u64()).unwrap_or(0),
                output_token: item.get("outputToken").and_then(|v| v.as_u64()).unwrap_or(0),
                input_audio_duration: item.get("inputAudioDuration").and_then(|v| v.as_u64()).unwrap_or(0),
            })
        })
        .collect();

    Ok(entries)
}

/// 从 Cookie 字符串中提取 api-platform_ph 值，去除引号
fn extract_ph_from_cookie(cookie: &str) -> Option<String> {
    for part in cookie.split(';') {
        let part = part.trim();
        if let Some(val) = part.strip_prefix("api-platform_ph=") {
            let trimmed = val.trim().trim_matches('"');
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}
