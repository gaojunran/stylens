use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CascadingStyle {
    pub value: String,
    pub source: String,
    pub inherited: bool,
    pub priority: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StyleInfo {
    pub selector: String,
    pub element_html: String,
    pub attributes: HashMap<String, String>,
    pub inline_styles: HashMap<String, String>,
    pub computed_styles: HashMap<String, CascadingStyle>,
    pub cascading_styles: Vec<CascadingStyle>,
    pub pseudo_styles: HashMap<String, HashMap<String, String>>,
}

pub struct StyleFormatter {
    format: String,
}

impl StyleFormatter {
    pub fn new(format: &str) -> Self {
        StyleFormatter {
            format: format.to_lowercase(),
        }
    }

    pub fn format(&self, style_info: &StyleInfo) -> Result<String> {
        match self.format.as_str() {
            "json" => self.format_json(style_info),
            "yaml" => self.format_yaml(style_info),
            "table" => self.format_table(style_info),
            _ => Err(anyhow!("不支持的格式: {}", self.format)),
        }
    }

    fn format_json(&self, style_info: &StyleInfo) -> Result<String> {
        let json = serde_json::to_string_pretty(style_info)?;
        Ok(json)
    }

    fn format_yaml(&self, style_info: &StyleInfo) -> Result<String> {
        // 基础 YAML 格式化
        let mut output = String::new();
        output.push_str(&format!("选择器: {}\n", style_info.selector));
        output.push_str(&format!("元素HTML: {}\n", style_info.element_html));

        output.push_str("\n内联样式:\n");
        for (k, v) in &style_info.inline_styles {
            output.push_str(&format!("  {}: {}\n", k, v));
        }

        output.push_str("\n计算样式:\n");
        for (k, v) in &style_info.computed_styles {
            output.push_str(&format!("  {}:\n", k));
            output.push_str(&format!("    value: {}\n", v.value));
            output.push_str(&format!("    source: {}\n", v.source));
            output.push_str(&format!("    inherited: {}\n", v.inherited));
        }

        output.push_str("\n层叠样式:\n");
        for (idx, style) in style_info.cascading_styles.iter().enumerate() {
            output.push_str(&format!("  规则 {}:\n", idx + 1));
            output.push_str(&format!("    value: {}\n", style.value));
            output.push_str(&format!("    source: {}\n", style.source));
            output.push_str(&format!("    inherited: {}\n", style.inherited));
            output.push_str(&format!("    priority: {}\n", style.priority));
        }

        Ok(output)
    }

    fn format_table(&self, style_info: &StyleInfo) -> Result<String> {
        let mut output = String::new();

        output.push_str("╔════════════════════════════════════════════════════════════╗\n");
        output.push_str("║                      元素样式信息                           ║\n");
        output.push_str("╚════════════════════════════════════════════════════════════╝\n\n");

        output.push_str(&format!("📌 选择器: {}\n\n", style_info.selector));

        // 内联样式
        if !style_info.inline_styles.is_empty() {
            output.push_str("┌─ 📝 内联样式 ─────────────────────────────────────────┐\n");
            for (k, v) in &style_info.inline_styles {
                output.push_str(&format!("│ {:<30} : {}\n", k, v));
            }
            output.push_str("└──────────────────────────────────────────────────────────┘\n\n");
        }

        // 计算样式
        if !style_info.computed_styles.is_empty() {
            output.push_str("┌─ 🎨 计算样式 ─────────────────────────────────────────┐\n");
            for (k, v) in style_info.computed_styles.iter().take(10) {
                output.push_str(&format!(
                    "│ {:<25} : {:<20} ({})\n",
                    k, v.value, v.source
                ));
            }
            if style_info.computed_styles.len() > 10 {
                output.push_str(&format!(
                    "│ ... 还有 {} 个计算样式\n",
                    style_info.computed_styles.len() - 10
                ));
            }
            output.push_str("└──────────────────────────────────────────────────────────┘\n\n");
        }

        // 层叠样式
        if !style_info.cascading_styles.is_empty() {
            output.push_str("┌─ 🔗 层叠样式规则 ─────────────────────────────────────┐\n");
            for (idx, style) in style_info.cascading_styles.iter().enumerate().take(5) {
                output.push_str(&format!(
                    "│ [规则{}] {} {} {}\n",
                    idx + 1,
                    style.value,
                    if style.inherited { "[继承]" } else { "" },
                    style.source
                ));
            }
            if style_info.cascading_styles.len() > 5 {
                output.push_str(&format!(
                    "│ ... 还有 {} 个层叠规则\n",
                    style_info.cascading_styles.len() - 5
                ));
            }
            output.push_str("└──────────────────────────────────────────────────────────┘\n");
        }

        Ok(output)
    }
}
