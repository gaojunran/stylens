#!/bin/bash

# stylens 示例脚本
# 演示如何使用 stylens CLI 工具

echo "=== stylens 示例脚本 ==="
echo ""

# 获取脚本目录
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
STYLENS="$SCRIPT_DIR/target/release/stylens"

# 检查二进制文件是否存在
if [ ! -f "$STYLENS" ]; then
    echo "❌ 错误: 未找到 stylens 二进制文件"
    echo "请先运行: cargo build --release"
    exit 1
fi

# 检查 Chrome 是否运行
if ! curl -s http://localhost:9222/json/version > /dev/null; then
    echo "⚠️  警告: Chrome 调试服务未运行"
    echo "请在另一个终端运行:"
    echo "  /Applications/Google\\ Chrome.app/Contents/MacOS/Google\\ Chrome --remote-debugging-port=9222"
    echo ""
    exit 1
fi

echo "✅ Chrome 调试服务已连接"
echo ""

# 示例 1: 获取 GitHub 主页的 h1 元素样式
echo "📌 示例 1: 获取 GitHub 主页的 h1 元素样式（表格格式）"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
$STYLENS \
  --target-url "https://github.com" \
  --selector "h1" \
  --format table \
  --verbose

echo ""
echo ""

# 示例 2: 导出为 JSON
echo "📌 示例 2: 获取样式并导出为 JSON"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
$STYLENS \
  --target-url "https://www.example.com" \
  --selector "body" \
  --format json \
  --output /tmp/example_body_style.json

echo "✅ 结果已保存到 /tmp/example_body_style.json"
cat /tmp/example_body_style.json | head -30
echo "... (更多内容已保存到文件)"

echo ""
echo ""

# 示例 3: 获取复杂选择器
echo "📌 示例 3: 获取 MDN 网站按钮元素的样式"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
$STYLENS \
  --target-url "https://developer.mozilla.org" \
  --selector "button" \
  --format table

echo ""
echo "✅ 示例完成！"
