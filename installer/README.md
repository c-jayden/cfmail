# CFMail Tauri 安装器

这是一个使用 Tauri + Vue.js 构建的现代化 CFMail 安装程序。

## ✨ 特性

- 🎨 **现代化界面** - 使用 Vue.js + Tailwind CSS 构建的美观界面
- 🚀 **快速启动** - 基于 Tauri 的轻量级桌面应用
- 🌐 **多语言支持** - 支持中文和英文界面
- 📦 **智能安装** - 自动检测系统环境，智能选择安装选项
- 🔧 **灵活配置** - 支持自定义安装路径和选项
- 📊 **实时进度** - 实时显示安装进度和状态
- 🎯 **用户友好** - 直观的向导式安装流程

## 🛠️ 开发环境要求

- **Node.js** >= 16.0.0
- **Rust** >= 1.70.0
- **Tauri CLI** (自动安装)

## 🚀 快速开始

### 开发模式

```bash
# 运行构建脚本（开发模式）
.\build-tauri-installer.ps1 -Dev

# 或者手动运行
cd installer
npm install
npm run tauri:dev
```

### 构建安装器

```bash
# 运行构建脚本
.\build-tauri-installer.ps1

# 或者手动构建
cd installer
npm install
npm run tauri:build
```

## 📁 项目结构

```
installer/
├── src/                    # Vue.js 前端源码
│   ├── components/         # Vue 组件
│   │   ├── Welcome.vue     # 欢迎页面
│   │   ├── License.vue     # 许可协议页面
│   │   ├── InstallPath.vue # 安装路径选择
│   │   ├── Installing.vue  # 安装进度页面
│   │   └── Complete.vue    # 安装完成页面
│   ├── App.vue            # 主应用组件
│   ├── main.js            # 应用入口
│   └── style.css          # 全局样式
├── src-tauri/             # Tauri 后端源码
│   ├── src/
│   │   └── main.rs        # Rust 后端逻辑
│   ├── Cargo.toml         # Rust 依赖配置
│   ├── tauri.conf.json    # Tauri 配置
│   └── build.rs           # 构建脚本
├── package.json           # Node.js 依赖配置
├── vite.config.js         # Vite 构建配置
├── tailwind.config.js     # Tailwind CSS 配置
└── postcss.config.js      # PostCSS 配置
```

## 🎨 界面预览

### 欢迎页面
- 产品介绍和功能特点
- 现代化的渐变设计
- 清晰的功能列表

### 许可协议
- MIT 许可证全文
- 中英文对照说明
- 用户同意确认

### 安装配置
- 智能路径选择
- 磁盘空间检查
- 安装选项配置

### 安装进度
- 实时进度显示
- 动画效果
- 详细状态信息

### 安装完成
- 成功确认界面
- 快速开始指南
- 启动选项

## 🔧 自定义配置

### 修改应用信息

编辑 `src-tauri/tauri.conf.json`:

```json
{
  "package": {
    "productName": "您的应用名称",
    "version": "1.0.0"
  }
}
```

### 修改界面样式

编辑 `src/style.css` 或各个 Vue 组件的样式部分。

### 添加安装步骤

在 `src-tauri/src/main.rs` 中的 `install_cfmail` 函数中添加新的安装逻辑。

## 📦 构建输出

构建完成后，安装器文件将生成在：

```
target/installer/
├── cfmail-installer-1.0.0.msi    # Windows MSI 安装包
└── cfmail-installer-1.0.0.exe    # Windows EXE 安装程序
```

## 🐛 故障排除

### 常见问题

1. **Node.js 版本过低**
   ```bash
   # 升级 Node.js 到最新 LTS 版本
   ```

2. **Rust 编译错误**
   ```bash
   # 更新 Rust 工具链
   rustup update
   ```

3. **Tauri CLI 未找到**
   ```bash
   # 安装 Tauri CLI
   cargo install tauri-cli
   ```

### 调试模式

启用调试模式查看详细日志：

```bash
$env:TAURI_DEBUG = "true"
npm run tauri:dev
```

## 📄 许可证

MIT License - 详见 LICENSE 文件

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

## 📞 支持

如有问题，请联系 CFMail 团队或提交 GitHub Issue。
