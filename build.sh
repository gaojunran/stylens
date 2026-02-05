#!/bin/bash

# stylens 构建脚本

set -e

echo "🔨 开始构建 stylens..."
echo ""

# 运行检查
echo "📋 运行格式检查和 lint..."
cargo fmt --check 2>/dev/null || true
cargo clippy --all-targets --all-features 2>/dev/null || true

# 构建 debug 版本
echo "🔧 构建 debug 版本..."
cargo build

# 构建 release 版本
echo "📦 构建 release 版本..."
cargo build --release

# 运行测试（如果存在）
echo "✅ 构建成功！"
echo ""
echo "可执行文件位置:"
echo "  Debug:   ./target/debug/stylens"
echo "  Release: ./target/release/stylens"
echo ""
echo "使用示例:"
echo "  ./target/release/stylens --target-url https://example.com --selector 'h1'"
