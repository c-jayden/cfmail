# 更新日志

本文件记录 **CFMail** 的重要版本变更。发版前在顶部新增 `## <版本号>` 小节，GitHub Release 工作流会自动提取对应版本说明。

## [Unreleased]

### ⚡ 优化
- 新增 Windows / macOS / Linux 三平台 CI 检查工作流。
- 重构 GitHub Release 发布流：升级至 `dtolnay/rust-toolchain`、补齐 macOS Apple Silicon (`arm64`) 构建、生成 `SHA256SUMS.txt` 并采用清爽表格排版。

## 0.1.0 - 2025-07-19

### ✨ 新增
- **Cloudflare 邮箱别名管理**：支持随机或自定义生成邮箱别名、列表查询与删除。
- **IMAP 验证码监听**：支持通过 TLS 监听收件箱、自动提取验证码并复制到系统剪贴板（无剪贴板环境自动降级提示）。
- **多语言与跨平台支持**：内置中英文 (`zh-CN` / `en-US`) CLI 界面与安装/卸载脚本，适配 Windows、macOS 与 Linux。
