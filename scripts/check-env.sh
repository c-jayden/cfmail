#!/bin/bash

# CFMail 环境检测脚本
# 用于诊断构建环境问题

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m'

echo -e "${CYAN}🔍 CFMail 环境检测${NC}"
echo "=================================="

# 检查操作系统
echo -e "\n${BLUE}📋 系统信息${NC}"
echo "操作系统: $(uname -s)"
echo "架构: $(uname -m)"
if [[ "$OSTYPE" == "msys" || "$OSTYPE" == "cygwin" ]]; then
    echo "环境: Git Bash/MSYS2"
elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
    echo "环境: Linux"
elif [[ "$OSTYPE" == "darwin"* ]]; then
    echo "环境: macOS"
fi

# 检查 Shell
echo "Shell: $SHELL"
echo "当前目录: $(pwd)"

# 检查 PATH
echo -e "\n${BLUE}🛤️  PATH 环境变量${NC}"
echo "PATH 包含的目录:"
echo "$PATH" | tr ':' '\n' | head -10
if [ $(echo "$PATH" | tr ':' '\n' | wc -l) -gt 10 ]; then
    echo "... (还有更多目录)"
fi

# 检查 Node.js
echo -e "\n${BLUE}📦 Node.js 检测${NC}"
if command -v node &> /dev/null; then
    NODE_VERSION=$(node --version 2>/dev/null)
    NODE_PATH=$(which node 2>/dev/null)
    echo -e "${GREEN}✓ Node.js 已安装${NC}"
    echo "  版本: $NODE_VERSION"
    echo "  路径: $NODE_PATH"
else
    echo -e "${RED}❌ 未找到 Node.js (使用 command -v)${NC}"
fi

# 直接测试 node 命令
if node --version &> /dev/null; then
    NODE_VERSION=$(node --version 2>/dev/null)
    echo -e "${GREEN}✓ node 命令可执行${NC}"
    echo "  版本: $NODE_VERSION"
else
    echo -e "${RED}❌ node 命令不可执行${NC}"
fi

# 检查 npm
echo -e "\n${BLUE}📦 npm 检测${NC}"
if command -v npm &> /dev/null; then
    NPM_VERSION=$(npm --version 2>/dev/null)
    NPM_PATH=$(which npm 2>/dev/null)
    echo -e "${GREEN}✓ npm 已安装${NC}"
    echo "  版本: $NPM_VERSION"
    echo "  路径: $NPM_PATH"
else
    echo -e "${RED}❌ 未找到 npm${NC}"
fi

# 检查 Rust
echo -e "\n${BLUE}🦀 Rust 检测${NC}"
if command -v cargo &> /dev/null; then
    CARGO_VERSION=$(cargo --version 2>/dev/null)
    CARGO_PATH=$(which cargo 2>/dev/null)
    echo -e "${GREEN}✓ Rust 已安装${NC}"
    echo "  版本: $CARGO_VERSION"
    echo "  路径: $CARGO_PATH"
else
    echo -e "${RED}❌ 未找到 Rust${NC}"
fi

# 检查 Tauri CLI
echo -e "\n${BLUE}🚀 Tauri CLI 检测${NC}"
if command -v cargo-tauri &> /dev/null; then
    echo -e "${GREEN}✓ Tauri CLI 已安装 (cargo-tauri)${NC}"
    TAURI_VERSION=$(cargo-tauri --version 2>/dev/null)
    echo "  版本: $TAURI_VERSION"
elif cargo tauri --version &> /dev/null; then
    echo -e "${GREEN}✓ Tauri CLI 已安装 (cargo tauri)${NC}"
    TAURI_VERSION=$(cargo tauri --version 2>/dev/null | head -n1)
    echo "  版本: $TAURI_VERSION"
else
    echo -e "${YELLOW}⚠️  Tauri CLI 未安装${NC}"
    echo "  可以运行: cargo install tauri-cli"
fi

# 检查 ImageMagick
echo -e "\n${BLUE}🎨 ImageMagick 检测${NC}"
if command -v magick &> /dev/null; then
    MAGICK_VERSION=$(magick --version 2>/dev/null | head -n1)
    MAGICK_PATH=$(which magick 2>/dev/null)
    echo -e "${GREEN}✓ ImageMagick 已安装${NC}"
    echo "  版本: $MAGICK_VERSION"
    echo "  路径: $MAGICK_PATH"
else
    echo -e "${YELLOW}⚠️  ImageMagick 未安装${NC}"
    echo "  Windows: 下载 https://imagemagick.org/script/download.php#windows"
    echo "  macOS: brew install imagemagick"
    echo "  Linux: sudo apt install imagemagick (Ubuntu/Debian)"
fi

# 检查项目文件
echo -e "\n${BLUE}📁 项目文件检测${NC}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

echo "脚本目录: $SCRIPT_DIR"
echo "项目根目录: $PROJECT_ROOT"

# 检查关键文件
files_to_check=(
    "$PROJECT_ROOT/Cargo.toml"
    "$PROJECT_ROOT/installer/package.json"
    "$PROJECT_ROOT/installer/src-tauri/tauri.conf.json"
    "$PROJECT_ROOT/target/release/cfmail.exe"
)

for file in "${files_to_check[@]}"; do
    if [ -f "$file" ]; then
        echo -e "${GREEN}✓ $(basename "$file")${NC} - $file"
    else
        echo -e "${YELLOW}⚠️  $(basename "$file")${NC} - $file (不存在)"
    fi
done

# 检查目录
dirs_to_check=(
    "$PROJECT_ROOT/installer/node_modules"
    "$PROJECT_ROOT/installer/src-tauri/icons"
    "$PROJECT_ROOT/target"
)

for dir in "${dirs_to_check[@]}"; do
    if [ -d "$dir" ]; then
        echo -e "${GREEN}✓ $(basename "$dir")/${NC} - $dir"
    else
        echo -e "${YELLOW}⚠️  $(basename "$dir")/${NC} - $dir (不存在)"
    fi
done

# 总结
echo -e "\n${CYAN}📋 检测总结${NC}"
echo "=================================="

# 检查必需工具
missing_tools=()

if ! node --version &> /dev/null; then
    missing_tools+=("Node.js")
fi

if ! npm --version &> /dev/null; then
    missing_tools+=("npm")
fi

if ! cargo --version &> /dev/null; then
    missing_tools+=("Rust/Cargo")
fi

if [ ${#missing_tools[@]} -eq 0 ]; then
    echo -e "${GREEN}✅ 所有必需工具都已安装${NC}"
    echo -e "${GREEN}✅ 可以开始构建 CFMail 安装器${NC}"
else
    echo -e "${RED}❌ 缺少以下必需工具:${NC}"
    for tool in "${missing_tools[@]}"; do
        echo -e "${RED}  - $tool${NC}"
    done
    echo ""
    echo -e "${YELLOW}💡 请安装缺少的工具后重新运行检测${NC}"
fi

# 可选工具
optional_missing=()

if ! magick --version &> /dev/null; then
    optional_missing+=("ImageMagick")
fi

if ! cargo tauri --version &> /dev/null; then
    optional_missing+=("Tauri CLI")
fi

if [ ${#optional_missing[@]} -gt 0 ]; then
    echo -e "\n${YELLOW}⚠️  可选工具 (可自动安装):${NC}"
    for tool in "${optional_missing[@]}"; do
        echo -e "${YELLOW}  - $tool${NC}"
    done
fi

echo ""
echo -e "${CYAN}🚀 运行构建命令:${NC}"
echo "  ./build.sh quick -v    # 快速构建（详细输出）"
echo "  ./build.sh check       # 重新运行此检测"
