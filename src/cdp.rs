use anyhow::{anyhow, Result};
use futures::{SinkExt, StreamExt};
use log::{debug, info};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_tungstenite::{connect_async, tungstenite::Message};

use crate::style::{CascadingStyle, StyleInfo};

#[derive(Debug, Deserialize)]
struct CDPTarget {
    #[allow(dead_code)]
    id: String,
    #[serde(rename = "type")]
    target_type: String,
    #[allow(dead_code)]
    title: String,
    url: String,
    #[serde(rename = "webSocketDebuggerUrl")]
    websocket_debugger_url: Option<String>,
}

type WsStream = tokio_tungstenite::WebSocketStream<
    tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
>;

pub struct CDPClient {
    base_url: String,
    ws: Arc<Mutex<Option<WsStream>>>,
    message_id: AtomicI64,
}

impl CDPClient {
    pub async fn new(base_url: &str) -> Result<Self> {
        info!("连接到 CDP: {}", base_url);

        // 获取可用的调试目标
        let client = reqwest::Client::new();
        let response = client
            .get(&format!("{}/json/list", base_url))
            .send()
            .await
            .map_err(|e| anyhow!(
                "无法连接到 Chrome 调试服务 ({}).\n\n请确保:\n1. Chrome 已启动并开启远程调试\n2. 运行命令: /Applications/Google\\ Chrome.app/Contents/MacOS/Google\\ Chrome --remote-debugging-port=9222\n\n错误详情: {}", 
                base_url, e
            ))?;

        if !response.status().is_success() {
            return Err(anyhow!(
                "Chrome 调试服务返回错误: {}.\n\n请确保 Chrome 已启动并开启远程调试端口 9222",
                response.status()
            ));
        }

        let targets: Vec<CDPTarget> = response
            .json()
            .await
            .map_err(|e| anyhow!(
                "无法连接到 Chrome 调试服务.\n\n请确保:\n1. Chrome 已启动并开启远程调试\n2. 运行命令: /Applications/Google\\ Chrome.app/Contents/MacOS/Google\\ Chrome --remote-debugging-port=9222\n\n错误详情: {}", 
                e
            ))?;

        debug!("找到 {} 个调试目标", targets.len());

        Ok(CDPClient {
            base_url: base_url.to_string(),
            ws: Arc::new(Mutex::new(None)),
            message_id: AtomicI64::new(1),
        })
    }

    async fn get_or_create_page(&self, target_url: &str) -> Result<String> {
        let client = reqwest::Client::new();

        // 先尝试找到已有的页面
        let targets: Vec<CDPTarget> = client
            .get(&format!("{}/json/list", self.base_url))
            .send()
            .await?
            .json()
            .await?;

        // 查找匹配的页面或第一个可用页面
        for target in &targets {
            if target.target_type == "page" {
                if let Some(ws_url) = &target.websocket_debugger_url {
                    debug!("使用页面: {} ({})", target.url, ws_url);
                    return Ok(ws_url.clone());
                }
            }
        }

        // 创建新页面
        debug!("创建新页面: {}", target_url);
        let encoded_url = urlencoding::encode(target_url);
        let new_target: CDPTarget = client
            .put(&format!("{}/json/new?{}", self.base_url, encoded_url))
            .send()
            .await
            .map_err(|e| anyhow!("创建新页面失败: {}", e))?
            .json()
            .await
            .map_err(|e| anyhow!("解析新页面响应失败: {}", e))?;

        new_target
            .websocket_debugger_url
            .ok_or_else(|| anyhow!("新页面没有 WebSocket URL"))
    }

    async fn connect_ws(&self, ws_url: &str) -> Result<()> {
        debug!("连接 WebSocket: {}", ws_url);
        let (ws_stream, _) = connect_async(ws_url)
            .await
            .map_err(|e| anyhow!("WebSocket 连接失败: {}", e))?;

        let mut ws = self.ws.lock().await;
        *ws = Some(ws_stream);
        Ok(())
    }

    async fn send_command(&self, method: &str, params: Value) -> Result<Value> {
        let id = self.message_id.fetch_add(1, Ordering::SeqCst);
        let message = json!({
            "id": id,
            "method": method,
            "params": params
        });

        debug!("发送命令: {} (id={})", method, id);

        let mut ws_guard = self.ws.lock().await;
        let ws = ws_guard
            .as_mut()
            .ok_or_else(|| anyhow!("WebSocket 未连接"))?;

        // 发送消息
        ws.send(Message::Text(message.to_string())).await?;

        // 接收响应
        loop {
            if let Some(msg) = ws.next().await {
                match msg {
                    Ok(Message::Text(text)) => {
                        let response: Value = serde_json::from_str(&text)?;

                        // 检查是否是我们的响应
                        if let Some(resp_id) = response.get("id").and_then(|v| v.as_i64()) {
                            if resp_id == id {
                                if let Some(error) = response.get("error") {
                                    return Err(anyhow!(
                                        "CDP 错误: {}",
                                        error
                                            .get("message")
                                            .and_then(|m| m.as_str())
                                            .unwrap_or("未知错误")
                                    ));
                                }
                                return Ok(response.get("result").cloned().unwrap_or(json!({})));
                            }
                        }

                        // 处理事件（忽略）
                        if response.get("method").is_some() {
                            debug!("收到事件: {}", response.get("method").unwrap());
                            continue;
                        }
                    }
                    Ok(Message::Close(_)) => {
                        return Err(anyhow!("WebSocket 连接已关闭"));
                    }
                    Err(e) => {
                        return Err(anyhow!("WebSocket 错误: {}", e));
                    }
                    _ => continue,
                }
            }
        }
    }

    pub async fn navigate(&self, url: &str) -> Result<()> {
        // 获取或创建页面的 WebSocket URL
        let ws_url = self.get_or_create_page(url).await?;
        self.connect_ws(&ws_url).await?;

        // 启用必要的域
        self.send_command("DOM.enable", json!({})).await?;
        self.send_command("CSS.enable", json!({})).await?;
        self.send_command("Page.enable", json!({})).await?;

        // 导航到目标 URL
        info!("导航到: {}", url);
        self.send_command("Page.navigate", json!({ "url": url }))
            .await?;

        // 等待页面加载
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

        Ok(())
    }

    pub async fn get_element_styles(
        &self,
        selector: &str,
        show_applied: bool,
        show_computed: bool,
        _show_pseudo: bool,
    ) -> Result<StyleInfo> {
        // 获取文档根节点
        let doc_result = self.send_command("DOM.getDocument", json!({})).await?;
        let root_node_id = doc_result
            .get("root")
            .and_then(|r| r.get("nodeId"))
            .and_then(|n| n.as_i64())
            .ok_or_else(|| anyhow!("无法获取文档根节点"))?;

        debug!("文档根节点 ID: {}", root_node_id);

        // 查询选择器
        let query_result = self
            .send_command(
                "DOM.querySelector",
                json!({
                    "nodeId": root_node_id,
                    "selector": selector
                }),
            )
            .await?;

        let node_id = query_result
            .get("nodeId")
            .and_then(|n| n.as_i64())
            .ok_or_else(|| anyhow!("未找到匹配选择器的元素: {}", selector))?;

        if node_id == 0 {
            return Err(anyhow!("未找到匹配选择器的元素: {}", selector));
        }

        debug!("找到节点 ID: {}", node_id);

        // 获取节点的 HTML
        let outer_html_result = self
            .send_command("DOM.getOuterHTML", json!({ "nodeId": node_id }))
            .await?;
        let element_html = outer_html_result
            .get("outerHTML")
            .and_then(|h| h.as_str())
            .unwrap_or("")
            .to_string();

        // 获取节点属性
        let attrs_result = self
            .send_command("DOM.getAttributes", json!({ "nodeId": node_id }))
            .await
            .ok();

        let mut attributes = HashMap::new();
        if let Some(attrs) = attrs_result {
            if let Some(attr_list) = attrs.get("attributes").and_then(|a| a.as_array()) {
                let mut i = 0;
                while i + 1 < attr_list.len() {
                    if let (Some(name), Some(value)) =
                        (attr_list[i].as_str(), attr_list[i + 1].as_str())
                    {
                        attributes.insert(name.to_string(), value.to_string());
                    }
                    i += 2;
                }
            }
        }

        let mut style_info = StyleInfo {
            selector: selector.to_string(),
            element_html,
            attributes,
            inline_styles: HashMap::new(),
            computed_styles: HashMap::new(),
            cascading_styles: Vec::new(),
            pseudo_styles: HashMap::new(),
        };

        // 获取内联样式
        if show_applied {
            let inline_result = self
                .send_command("CSS.getInlineStylesForNode", json!({ "nodeId": node_id }))
                .await?;

            if let Some(inline_style) = inline_result.get("inlineStyle") {
                if let Some(css_properties) = inline_style.get("cssProperties").and_then(|p| p.as_array()) {
                    for prop in css_properties {
                        if let (Some(name), Some(value)) = (
                            prop.get("name").and_then(|n| n.as_str()),
                            prop.get("value").and_then(|v| v.as_str()),
                        ) {
                            style_info
                                .inline_styles
                                .insert(name.to_string(), value.to_string());
                        }
                    }
                }
            }
        }

        // 获取计算样式
        if show_computed {
            let computed_result = self
                .send_command(
                    "CSS.getComputedStyleForNode",
                    json!({ "nodeId": node_id }),
                )
                .await?;

            if let Some(computed_style) = computed_result.get("computedStyle").and_then(|c| c.as_array()) {
                for prop in computed_style {
                    if let (Some(name), Some(value)) = (
                        prop.get("name").and_then(|n| n.as_str()),
                        prop.get("value").and_then(|v| v.as_str()),
                    ) {
                        style_info.computed_styles.insert(
                            name.to_string(),
                            CascadingStyle {
                                value: value.to_string(),
                                source: "computed".to_string(),
                                inherited: false,
                                priority: String::new(),
                            },
                        );
                    }
                }
            }
        }

        // 获取匹配的 CSS 规则（层叠样式）
        if show_applied {
            let matched_result = self
                .send_command("CSS.getMatchedStylesForNode", json!({ "nodeId": node_id }))
                .await?;

            // 解析匹配的规则
            if let Some(matched_rules) = matched_result.get("matchedCSSRules").and_then(|m| m.as_array()) {
                for rule_match in matched_rules {
                    if let Some(rule) = rule_match.get("rule") {
                        let selector_text = rule
                            .get("selectorList")
                            .and_then(|s| s.get("text"))
                            .and_then(|t| t.as_str())
                            .unwrap_or("unknown");

                        let source = rule
                            .get("origin")
                            .and_then(|o| o.as_str())
                            .unwrap_or("unknown");

                        let style_sheet_id = rule
                            .get("styleSheetId")
                            .and_then(|s| s.as_str())
                            .unwrap_or("");

                        if let Some(style) = rule.get("style") {
                            if let Some(css_properties) = style.get("cssProperties").and_then(|p| p.as_array()) {
                                for prop in css_properties {
                                    if let (Some(name), Some(value)) = (
                                        prop.get("name").and_then(|n| n.as_str()),
                                        prop.get("value").and_then(|v| v.as_str()),
                                    ) {
                                        let important = prop
                                            .get("important")
                                            .and_then(|i| i.as_bool())
                                            .unwrap_or(false);

                                        style_info.cascading_styles.push(CascadingStyle {
                                            value: format!(
                                                "{}: {}{}",
                                                name,
                                                value,
                                                if important { " !important" } else { "" }
                                            ),
                                            source: format!(
                                                "{} ({})",
                                                selector_text,
                                                if style_sheet_id.is_empty() {
                                                    source.to_string()
                                                } else {
                                                    style_sheet_id.to_string()
                                                }
                                            ),
                                            inherited: false,
                                            priority: source.to_string(),
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // 解析继承的样式
            if let Some(inherited_entries) = matched_result.get("inherited").and_then(|i| i.as_array()) {
                for inherited_entry in inherited_entries {
                    if let Some(matched_rules) = inherited_entry.get("matchedCSSRules").and_then(|m| m.as_array()) {
                        for rule_match in matched_rules {
                            if let Some(rule) = rule_match.get("rule") {
                                let selector_text = rule
                                    .get("selectorList")
                                    .and_then(|s| s.get("text"))
                                    .and_then(|t| t.as_str())
                                    .unwrap_or("unknown");

                                if let Some(style) = rule.get("style") {
                                    if let Some(css_properties) = style.get("cssProperties").and_then(|p| p.as_array()) {
                                        for prop in css_properties {
                                            if let (Some(name), Some(value)) = (
                                                prop.get("name").and_then(|n| n.as_str()),
                                                prop.get("value").and_then(|v| v.as_str()),
                                            ) {
                                                style_info.cascading_styles.push(CascadingStyle {
                                                    value: format!("{}: {}", name, value),
                                                    source: format!("{} (继承)", selector_text),
                                                    inherited: true,
                                                    priority: "inherited".to_string(),
                                                });
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        info!(
            "获取到 {} 个内联样式, {} 个计算样式, {} 个层叠规则",
            style_info.inline_styles.len(),
            style_info.computed_styles.len(),
            style_info.cascading_styles.len()
        );

        Ok(style_info)
    }

    pub async fn close(&self) -> Result<()> {
        debug!("关闭 CDP 连接");
        let mut ws = self.ws.lock().await;
        if let Some(mut stream) = ws.take() {
            let _ = stream.close(None).await;
        }
        Ok(())
    }
}
