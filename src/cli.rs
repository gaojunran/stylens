use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

use crate::cdp::CDPClient;
use crate::style::StyleFormatter;

#[derive(Parser, Debug)]
#[command(name = "stylens")]
#[command(about = "获取元素样式的 CLI 工具，基于 Chrome DevTools Protocol")]
pub struct Args {
    /// Chrome/Chromium 远程调试地址 (例: http://localhost:9222)
    #[arg(short, long, default_value = "http://localhost:9222")]
    pub url: String,

    /// 目标网页的 URL
    #[arg(short, long)]
    pub target_url: String,

    /// CSS 选择器，用于选择元素
    #[arg(short, long)]
    pub selector: String,

    /// 输出格式 (json, yaml, table)
    #[arg(short, long, default_value = "table")]
    pub format: String,

    /// 输出到文件 (可选)
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// 显示计算的样式
    #[arg(long, default_value_t = true)]
    pub computed: bool,

    /// 显示应用的样式 (层叠信息)
    #[arg(long, default_value_t = true)]
    pub applied: bool,

    /// 显示伪元素样式
    #[arg(long, default_value_t = false)]
    pub pseudo: bool,

    /// 详细日志输出
    #[arg(short, long)]
    pub verbose: bool,
}

pub async fn run(args: Args) -> Result<()> {
    if args.verbose {
        std::env::set_var("RUST_LOG", "debug");
    }

    // 创建 CDP 客户端
    let client = CDPClient::new(&args.url).await?;

    // 导航到目标 URL
    println!("📍 导航到: {}", args.target_url);
    client.navigate(&args.target_url).await?;

    // 等待页面加载
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

    // 获取元素样式信息
    println!("🔍 查询选择器: {}", args.selector);
    let style_info = client
        .get_element_styles(&args.selector, args.applied, args.computed, args.pseudo)
        .await?;

    // 格式化并输出
    let formatter = StyleFormatter::new(&args.format);
    let output = formatter.format(&style_info)?;

    if let Some(path) = args.output {
        std::fs::write(&path, &output)?;
        println!("✅ 结果已保存到: {}", path.display());
    } else {
        println!("{}", output);
    }

    client.close().await?;
    Ok(())
}
