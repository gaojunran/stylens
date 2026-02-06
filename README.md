# stylens - Chrome DevTools Protocol 样式提取 CLI

> [!NOTE]
> 该项目为 AI Coding 实现，暂未验证其可用性。谨慎用于生产用途。

一个基于 Chrome DevTools Protocol (CDP) 的 Rust CLI 工具，用于获取网页元素的完整样式信息，包括层叠关系、计算样式和内联样式等所有 DevTools 数据。

## 功能特性

- 🔍 **精确元素选择**：通过 CSS 选择器查询特定元素
- 🎨 **完整样式获取**：包括内联样式、计算样式、层叠关系等
- 📊 **多种输出格式**：支持 JSON、YAML、Table 等格式
- 💾 **灵活输出**：支持控制台输出或保存到文件
- 🔗 **样式来源追踪**：显示每个样式的来源（样式表文件或内联）
- ⚙️ **继承信息**：显示样式是否为继承的
- 🚀 **异步操作**：基于 Tokio 的高性能异步处理

## 安装

### 前置要求

- Rust 1.87.0 或更高版本
- Chrome/Chromium 浏览器（启用远程调试）

### 编译

```bash
cargo build --release
```

编译后的二进制文件位于 `target/release/stylens`

## 使用

### 基本用法

首先，启动 Chrome 的远程调试服务器：

```bash
# macOS
/Applications/Google\ Chrome.app/Contents/MacOS/Google\ Chrome --remote-debugging-port=9222

# Linux
google-chrome --remote-debugging-port=9222

# Windows
chrome.exe --remote-debugging-port=9222
```

然后运行 stylens：

```bash
stylens --target-url https://example.com --selector ".my-class"
```

### 命令行选项

```
用法: stylens [OPTIONS] --target-url <TARGET_URL> --selector <SELECTOR>

选项:
  -u, --url <URL>
          Chrome/Chromium 远程调试地址
          [默认: http://localhost:9222]

  -t, --target-url <TARGET_URL>
          目标网页的 URL
          [必需]

  -s, --selector <SELECTOR>
          CSS 选择器，用于选择元素
          [必需]

  -f, --format <FORMAT>
          输出格式 (json, yaml, table)
          [默认: table]

  -o, --output <OUTPUT>
          输出到文件 (可选)

  --computed <COMPUTED>
          显示计算的样式
          [默认: true]

  --applied <APPLIED>
          显示应用的样式 (层叠信息)
          [默认: true]

  --pseudo <PSEUDO>
          显示伪元素样式
          [默认: false]

  -v, --verbose
          详细日志输出

  -h, --help
          打印帮助信息

  -V, --version
          打印版本信息
```

### 使用示例

#### 1. 获取元素样式并在终端显示（表格格式）

```bash
stylens \
  --target-url "https://example.com" \
  --selector "h1" \
  --format table
```

#### 2. 导出为 JSON 格式

```bash
stylens \
  --target-url "https://example.com" \
  --selector ".container" \
  --format json \
  --output styles.json
```

#### 3. 导出为 YAML 格式

```bash
stylens \
  --target-url "https://example.com" \
  --selector "#header" \
  --format yaml \
  --output styles.yaml
```

#### 4. 获取复杂选择器的样式

```bash
stylens \
  --target-url "https://example.com" \
  --selector "nav > ul > li:first-child > a" \
  --format json
```

#### 5. 启用详细日志

```bash
stylens \
  --target-url "https://example.com" \
  --selector ".button" \
  --verbose
```

#### 6. 只显示计算样式（不显示层叠信息）

```bash
stylens \
  --target-url "https://example.com" \
  --selector "button" \
  --applied false
```

## 输出示例

### 表格格式输出

```
╔════════════════════════════════════════════════════════════╗
║                      元素样式信息                           ║
╚════════════════════════════════════════════════════════════╝

📌 选择器: h1

┌─ 📝 内联样式 ─────────────────────────────────────────┐
│ color                          : rgb(0, 0, 0)
│ padding                        : 10px
└──────────────────────────────────────────────────────────┘

┌─ 🎨 计算样式 ─────────────────────────────────────────┐
│ display                    : block           (computed)
│ width                      : auto            (computed)
│ font-size                  : 24px            (computed)
│ color                      : rgb(0, 0, 0)   (computed)
│ ... 还有 6 个计算样式
└──────────────────────────────────────────────────────────┘

┌─ 🔗 层叠样式规则 ─────────────────────────────────────┐
│ [规则1] color: navy http://example.com/style.css:42
│ [规则2] padding: 10px inline
│ [规则3] font-family: inherit [继承]
└──────────────────────────────────────────────────────────┘
```

### JSON 格式输出

```json
{
  "selector": "h1",
  "element_html": "<h1 class=\"title\">Example Title</h1>",
  "attributes": {
    "class": "title"
  },
  "inline_styles": {
    "color": "rgb(0, 0, 0)",
    "padding": "10px"
  },
  "computed_styles": {
    "display": {
      "value": "block",
      "source": "computed",
      "inherited": false,
      "priority": ""
    },
    "color": {
      "value": "rgb(0, 0, 0)",
      "source": "computed",
      "inherited": false,
      "priority": ""
    }
  },
  "cascading_styles": [
    {
      "value": "color: navy",
      "source": "http://example.com/style.css:42",
      "inherited": false,
      "priority": "stylesheet"
    }
  ],
  "pseudo_styles": {}
}
```

## 代码结构

```
src/
├── main.rs          # 程序入口
├── cli.rs           # CLI 参数处理和运行逻辑
├── cdp.rs           # Chrome DevTools Protocol 客户端
└── style.rs         # 样式信息数据结构和格式化器
```

### 核心模块

- **cli.rs**: 处理命令行参数、协调整个流程
- **cdp.rs**: 实现 CDP 连接和样式获取逻辑
- **style.rs**: 定义样式信息数据结构，提供多种格式化输出

## 项目架构

### 数据流程

```
Chrome DevTools Protocol
         ↓
    CDP Client
         ↓
   Style Info
         ↓
  Style Formatter
         ↓
  JSON/YAML/Table
         ↓
  Console / File
```

## 依赖

- `tokio`: 异步运行时
- `chromiumoxide`: Chrome DevTools Protocol 客户端库
- `clap`: 命令行参数解析
- `serde` / `serde_json`: JSON 序列化
- `anyhow`: 错误处理
- `log` / `env_logger`: 日志记录
- `reqwest`: HTTP 客户端

## 开发计划

- [ ] 支持伪元素样式提取
- [ ] 支持动画和过渡样式信息
- [ ] 添加样式优先级计算
- [ ] 支持 CSS 变量解析
- [ ] 添加样式对比功能
- [ ] 支持导出为 CSS 文件
- [ ] 实现样式规则过滤
- [ ] 添加交互式 REPL 模式

## 故障排除

### 连接错误

如果收到 "无法连接到 Chrome" 错误：

1. 确保 Chrome 已启动并开启了远程调试
2. 检查调试端口是否正确（默认 9222）
3. 尝试手动访问 `http://localhost:9222` 确认服务可用

### 找不到元素

如果收到 "未找到匹配选择器的元素" 错误：

1. 检查 CSS 选择器是否正确
2. 等待页面完全加载（增加等待时间）
3. 尝试使用更具体的选择器

## 许可证

MIT

## 贡献

欢迎提交 Issue 和 Pull Request！

## 作者

Created with ❤️ for web developers
