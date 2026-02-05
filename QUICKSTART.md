# 快速开始指南

## 5 分钟快速上手 stylens

### 第 1 步：启动 Chrome 调试服务

打开终端，执行以下命令启动 Chrome 的远程调试服务：

```bash
# macOS
/Applications/Google\ Chrome.app/Contents/MacOS/Google\ Chrome --remote-debugging-port=9222 &

# 或者使用 Homebrew
/opt/homebrew/bin/google-chrome --remote-debugging-port=9222 &

# Linux
google-chrome --remote-debugging-port=9222 &

# Windows (PowerShell)
& "C:\Program Files\Google\Chrome\Application\chrome.exe" --remote-debugging-port=9222
```

### 第 2 步：构建 stylens

```bash
cd /Volumes/2tb-ssd/nebula/Projects/stylens

# 构建 release 版本
cargo build --release
```

### 第 3 步：运行你的第一个命令

```bash
# 获取 GitHub 主页的标题样式
./target/release/stylens \
  --target-url "https://github.com" \
  --selector "h1" \
  --format table
```

## 常用命令

### 1. 查看帮助

```bash
./target/release/stylens --help
```

### 2. 获取表格格式的样式

```bash
./target/release/stylens \
  --target-url "https://example.com" \
  --selector ".button" \
  --format table
```

### 3. 导出为 JSON

```bash
./target/release/stylens \
  --target-url "https://example.com" \
  --selector ".container" \
  --format json \
  --output styles.json
```

### 4. 导出为 YAML

```bash
./target/release/stylens \
  --target-url "https://example.com" \
  --selector "#header" \
  --format yaml \
  --output styles.yaml
```

### 5. 启用详细日志

```bash
./target/release/stylens \
  --target-url "https://example.com" \
  --selector "button" \
  --verbose
```

## 更多示例

### 查询不同类型的元素

```bash
# 查询 class 选择器
./target/release/stylens -t https://example.com -s ".my-class" -f table

# 查询 ID 选择器
./target/release/stylens -t https://example.com -s "#my-id" -f json

# 查询属性选择器
./target/release/stylens -t https://example.com -s 'input[type="submit"]' -f table

# 查询伪类
./target/release/stylens -t https://example.com -s "a:hover" -f json

# 查询后代选择器
./target/release/stylens -t https://example.com -s "nav > ul > li > a" -f table
```

### 不同的输出格式

```bash
# 表格格式（默认，易读）
./target/release/stylens -t https://example.com -s "h1" -f table

# JSON 格式（机器可读，易处理）
./target/release/stylens -t https://example.com -s "h1" -f json

# YAML 格式（配置文件格式）
./target/release/stylens -t https://example.com -s "h1" -f yaml
```

### 与其他工具组合

```bash
# 使用 jq 处理 JSON 输出
./target/release/stylens -t https://example.com -s "h1" -f json | jq '.computed_styles'

# 使用 grep 查找特定样式
./target/release/stylens -t https://example.com -s "h1" -f json | grep "color"

# 保存输出到文件并在编辑器中打开
./target/release/stylens -t https://example.com -s "h1" -f json -o result.json
open result.json
```

## 故障排除

### 问题 1：连接被拒绝

```
❌ 无法连接到 Chrome
```

**解决方案：**
- 确认 Chrome 已启动并开启了远程调试
- 检查端口 9222 是否开放：`curl http://localhost:9222/json/version`
- 尝试明确指定 URL：`--url http://localhost:9222`

### 问题 2：找不到元素

```
❌ 未找到匹配选择器的元素
```

**解决方案：**
- 验证选择器是否正确
- 等待页面完全加载
- 使用浏览器开发者工具验证选择器
- 尝试更宽松的选择器

### 问题 3：权限错误

```
错误：无法保存文件
```

**解决方案：**
- 确保有写入权限：`chmod +w /output/directory`
- 使用绝对路径或检查当前目录权限

## 环境变量

设置环境变量控制日志级别：

```bash
# 显示所有日志（包括 debug 信息）
RUST_LOG=debug ./target/release/stylens ...

# 只显示错误和警告
RUST_LOG=warn ./target/release/stylens ...

# 只显示错误
RUST_LOG=error ./target/release/stylens ...

# 显示特定模块的日志
RUST_LOG=stylens=debug ./target/release/stylens ...
```

## 下一步

- 查看完整文档：`README.md`
- 探索更多选项：`./target/release/stylens --help`
- 运行示例脚本：`./examples.sh`

## 获取帮助

如果遇到问题：

1. 检查错误信息
2. 查看 README.md 中的故障排除部分
3. 使用 `--verbose` 标志获取详细日志
4. 提交 Issue（如果是 bug）

祝你使用愉快！🎉
