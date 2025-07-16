# CFMail 构建脚本

这个目录包含了 CFMail 项目的所有构建和开发脚本。

## 📁 脚本文件

### 🔨 构建脚本
- **`build-tauri-installer.sh`** - 完整的 Tauri 安装器构建脚本
- **`test-installer.sh`** - 快速测试和开发脚本
- **`quick-build.sh`** - 一键快速构建脚本

### 🎨 资源脚本
- **`generate-icons.sh`** - 图标生成脚本（SVG → PNG/ICO/ICNS）

## 🚀 使用方法

### 从项目根目录运行（推荐）

```bash
# 使用便捷入口脚本
./build.sh quick           # 快速构建（简洁输出）
./build.sh quick -v        # 快速构建（详细输出）
./build.sh build --clean   # 完整构建
./build.sh test --dev      # 开发模式
./build.sh icons -v        # 生成图标（详细输出）
./build.sh help            # 查看帮助
```

### 直接运行脚本

```bash
# 进入 scripts 目录
cd scripts

# 快速构建
./quick-build.sh

# 完整构建
./build-tauri-installer.sh --version 1.0.0 --clean

# 开发模式
./test-installer.sh --dev

# 生成图标
./generate-icons.sh
```

## 📋 脚本详情

### build-tauri-installer.sh

完整的构建脚本，包含：
- 环境检查（Node.js, Rust, Tauri CLI, ImageMagick）
- 图标生成
- 主程序构建
- 安装器构建
- 输出文件整理

**参数：**
- `--version VERSION` - 设置版本号
- `--clean` - 清理构建目录
- `--dev` - 开发模式
- `-v, --verbose` - 详细输出

### test-installer.sh

快速测试脚本，适用于开发：
- 检查依赖
- 构建主程序（如需要）
- 生成图标（如需要）
- 构建或运行安装器

**参数：**
- `--dev` - 启动开发模式（实时预览）
- `-v, --verbose` - 详细输出

### generate-icons.sh

图标生成脚本：
- 创建 SVG 源文件
- 使用 ImageMagick 转换为多种格式
- 生成 Windows ICO 和 macOS ICNS
- 创建各种尺寸的 PNG

**参数：**
- `-v, --verbose` - 详细输出

**依赖：**
- ImageMagick (`magick` 命令)

### quick-build.sh

一键构建脚本：
- 生成图标
- 测试构建
- 适合快速验证

## 🔧 环境要求

### 必需工具
- **Node.js** >= 16.0.0
- **Rust** >= 1.70.0
- **Git Bash** (Windows) 或 Bash (Linux/macOS)

### 可选工具
- **ImageMagick** - 图标生成（推荐）
- **Tauri CLI** - 自动安装

## 📂 输出目录

构建完成后的文件位置：

```
target/
├── release/
│   └── cfmail.exe              # 主程序
└── installer/
    ├── cfmail-installer-1.0.0.exe  # NSIS 安装器
    └── cfmail-installer-1.0.0.msi  # MSI 安装器
```

## 🐛 故障排除

### 常见问题

1. **权限错误**
   ```bash
   # 在 Git Bash 中运行
   chmod +x scripts/*.sh
   ```

2. **ImageMagick 未找到**
   ```bash
   # Windows: 安装 ImageMagick
   # 确保 magick 命令在 PATH 中
   ```

3. **Node.js 版本过低**
   ```bash
   # 升级到最新 LTS 版本
   ```

4. **Rust 编译错误**
   ```bash
   # 更新 Rust 工具链
   rustup update
   ```

## 📝 开发提示

- 使用 `./build.sh test --dev` 进行实时开发
- 修改图标后运行 `./build.sh icons` 重新生成
- 使用 `./build.sh quick` 进行快速验证
- 正式发布前使用 `./build.sh build --clean` 完整构建

## 🔗 相关文档

- [Tauri 官方文档](https://tauri.app/)
- [ImageMagick 文档](https://imagemagick.org/)
- [项目主 README](../README.md)
