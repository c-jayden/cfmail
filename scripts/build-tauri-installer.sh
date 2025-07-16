#!/bin/bash

# CFMail Tauri 安装器构建脚本
set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# 参数解析
VERSION="1.0.0"
CLEAN=false
DEV=false
VERBOSE=false

while [[ $# -gt 0 ]]; do
    case $1 in
        --version)
            VERSION="$2"
            shift 2
            ;;
        --clean)
            CLEAN=true
            shift
            ;;
        --dev)
            DEV=true
            shift
            ;;
        -v|--verbose)
            VERBOSE=true
            shift
            ;;
        -h|--help)
            echo "Usage: $0 [OPTIONS]"
            echo "Options:"
            echo "  --version VERSION    Set version (default: 1.0.0)"
            echo "  --clean             Clean build directories"
            echo "  --dev               Run in development mode"
            echo "  -v, --verbose       Verbose output"
            echo "  -h, --help          Show this help"
            exit 0
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

# 输出函数
log_info() {
    echo -e "${CYAN}$1${NC}"
}

log_success() {
    echo -e "${GREEN}$1${NC}"
}

log_verbose() {
    if [ "$VERBOSE" = true ]; then
        echo -e "${GREEN}✓ $1${NC}"
    fi
}

log_warning() {
    echo -e "${YELLOW}$1${NC}"
}

log_info "🚀 构建 CFMail 安装器..."

# 设置变量
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
INSTALLER_DIR="$PROJECT_ROOT/installer"
TARGET_DIR="$PROJECT_ROOT/target/release"
OUTPUT_DIR="$PROJECT_ROOT/target/installer"

# 检查必要工具
log_verbose "检查构建环境"

# 检查 Node.js
if ! node --version &> /dev/null; then
    echo -e "${RED}❌ 未找到 Node.js，请先安装 Node.js${NC}"
    echo -e "${YELLOW}💡 请确保 Node.js 已安装并在 PATH 中${NC}"
    exit 1
else
    NODE_VERSION=$(node --version 2>/dev/null)
    log_verbose "找到 Node.js $NODE_VERSION"
fi

# 检查 Rust
if ! cargo --version &> /dev/null; then
    echo -e "${RED}❌ 未找到 Rust，请先安装 Rust${NC}"
    echo -e "${YELLOW}💡 请确保 Rust 已安装并在 PATH 中${NC}"
    exit 1
else
    CARGO_VERSION=$(cargo --version 2>/dev/null | cut -d' ' -f2)
    log_verbose "找到 Rust $CARGO_VERSION"
fi

# 检查 Tauri CLI
if ! cargo tauri --version &> /dev/null; then
    log_verbose "安装 Tauri CLI"
    if [ "$VERBOSE" = true ]; then
        cargo install tauri-cli
    else
        cargo install tauri-cli --quiet
    fi
else
    TAURI_VERSION=$(cargo tauri --version 2>/dev/null | head -n1 | cut -d' ' -f2)
    log_verbose "找到 Tauri CLI $TAURI_VERSION"
fi

# 检查 ImageMagick
if ! magick --version &> /dev/null; then
    if [ "$VERBOSE" = true ]; then
        log_warning "⚠️  未找到 ImageMagick，将跳过图标生成"
    fi
    SKIP_ICONS=true
else
    MAGICK_VERSION=$(magick --version 2>/dev/null | head -n1 | cut -d' ' -f3)
    log_verbose "找到 ImageMagick $MAGICK_VERSION"
    SKIP_ICONS=false
fi

# 清理输出目录
if [ "$CLEAN" = true ] || [ ! -d "$OUTPUT_DIR" ]; then
    echo -e "${YELLOW}🧹 清理输出目录...${NC}"
    rm -rf "$OUTPUT_DIR"
    mkdir -p "$OUTPUT_DIR"
fi

# 生成图标
if [ "$SKIP_ICONS" = false ]; then
    echo -e "${CYAN}🎨 生成应用图标...${NC}"
    cd "$PROJECT_ROOT"
    "$SCRIPT_DIR/generate-icons.sh"
fi

# 构建主程序
echo -e "${CYAN}🦀 构建 CFMail 主程序...${NC}"
cd "$PROJECT_ROOT"
cargo build --release

if [ $? -ne 0 ]; then
    echo -e "${RED}❌ CFMail 主程序构建失败${NC}"
    exit 1
fi

# 检查主程序文件
MAIN_EXE="$TARGET_DIR/cfmail.exe"
if [ ! -f "$MAIN_EXE" ]; then
    echo -e "${RED}❌ 找不到主程序文件: $MAIN_EXE${NC}"
    exit 1
fi

# 复制主程序到安装器资源目录
echo -e "${CYAN}📁 准备安装器资源...${NC}"
RESOURCE_DIR="$INSTALLER_DIR/src-tauri"
mkdir -p "$RESOURCE_DIR"

cp "$MAIN_EXE" "$RESOURCE_DIR/cfmail.exe"
echo -e "${GREEN}✓ 已复制主程序到安装器资源目录${NC}"

# 进入安装器目录
cd "$INSTALLER_DIR"

# 安装依赖
if [ ! -d "node_modules" ] || [ "$CLEAN" = true ]; then
    echo -e "${CYAN}📦 安装前端依赖...${NC}"
    npm install
    if [ $? -ne 0 ]; then
        echo -e "${RED}❌ 前端依赖安装失败${NC}"
        exit 1
    fi
fi

# 构建安装器
if [ "$DEV" = true ]; then
    echo -e "${CYAN}🔧 启动开发模式...${NC}"
    npm run tauri:dev
else
    echo -e "${CYAN}🔨 构建安装器...${NC}"
    npm run tauri:build
    
    if [ $? -eq 0 ]; then
        echo -e "${GREEN}✅ 安装器构建成功!${NC}"
        
        # 查找生成的安装器文件
        BUNDLE_DIR="$INSTALLER_DIR/src-tauri/target/release/bundle"
        if [ -d "$BUNDLE_DIR" ]; then
            # 查找 NSIS 安装器
            NSIS_DIR="$BUNDLE_DIR/nsis"
            if [ -d "$NSIS_DIR" ]; then
                find "$NSIS_DIR" -name "*.exe" -type f | while read -r file; do
                    filename=$(basename "$file")
                    new_name="cfmail-installer-$VERSION.exe"
                    cp "$file" "$OUTPUT_DIR/$new_name"
                    size=$(du -h "$file" | cut -f1)
                    echo -e "${GREEN}✓ 安装器已生成: $OUTPUT_DIR/$new_name ($size)${NC}"
                done
            fi
            
            # 查找 MSI 安装器
            MSI_DIR="$BUNDLE_DIR/msi"
            if [ -d "$MSI_DIR" ]; then
                find "$MSI_DIR" -name "*.msi" -type f | while read -r file; do
                    filename=$(basename "$file")
                    new_name="cfmail-installer-$VERSION.msi"
                    cp "$file" "$OUTPUT_DIR/$new_name"
                    size=$(du -h "$file" | cut -f1)
                    echo -e "${GREEN}✓ 安装器已生成: $OUTPUT_DIR/$new_name ($size)${NC}"
                done
            fi
        fi
    else
        echo -e "${RED}❌ 安装器构建失败${NC}"
        exit 1
    fi
fi

# 返回项目根目录
cd "$PROJECT_ROOT"

if [ "$DEV" = false ]; then
    echo -e "${GREEN}✅ Tauri 安装器构建完成!${NC}"
    echo -e "${BLUE}📦 输出目录: $OUTPUT_DIR${NC}"
    
    if [ -d "$OUTPUT_DIR" ]; then
        echo -e "${BLUE}📋 生成的文件:${NC}"
        ls -lh "$OUTPUT_DIR" | grep -v "^total" | while read -r line; do
            echo -e "${CYAN}  $line${NC}"
        done
    fi
    
    echo -e "${GREEN}🎉 构建完成!${NC}"
fi
