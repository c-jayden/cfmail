#!/bin/bash

# CFMail 安装器快速测试脚本
set -e

# 颜色定义
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
RED='\033[0;31m'
NC='\033[0m'

# 参数解析
DEV=false
VERBOSE=false

while [[ $# -gt 0 ]]; do
    case $1 in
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

log_info "🧪 测试 CFMail 安装器..."

# 设置变量
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
INSTALLER_DIR="$PROJECT_ROOT/installer"

# 检查目录
if [ ! -d "$INSTALLER_DIR" ]; then
    echo -e "${RED}❌ 安装器目录不存在: $INSTALLER_DIR${NC}"
    exit 1
fi

# 进入安装器目录
cd "$INSTALLER_DIR"

# 检查必要工具
if ! node --version &> /dev/null; then
    echo -e "${RED}❌ 未找到 Node.js，请先安装 Node.js${NC}"
    exit 1
fi

if ! npm --version &> /dev/null; then
    echo -e "${RED}❌ 未找到 npm，请检查 Node.js 安装${NC}"
    exit 1
fi

# 检查依赖
if [ ! -d "node_modules" ]; then
    log_verbose "安装前端依赖"
    if [ "$VERBOSE" = true ]; then
        npm install
    else
        npm install --silent
    fi
    if [ $? -ne 0 ]; then
        echo -e "${RED}❌ 依赖安装失败${NC}"
        exit 1
    fi
fi

# 构建主程序（如果不存在）
MAIN_EXE="$PROJECT_ROOT/target/release/cfmail.exe"
if [ ! -f "$MAIN_EXE" ]; then
    log_verbose "构建主程序"
    cd "$PROJECT_ROOT"
    if [ "$VERBOSE" = true ]; then
        cargo build --release
    else
        cargo build --release --quiet
    fi
    if [ $? -ne 0 ]; then
        echo -e "${RED}❌ 主程序构建失败${NC}"
        exit 1
    fi
    cd "$INSTALLER_DIR"
fi

# 复制主程序到资源目录
RESOURCE_DIR="src-tauri"
cp "$MAIN_EXE" "$RESOURCE_DIR/cfmail.exe"
log_verbose "已复制主程序到资源目录"

# 生成图标（如果不存在）
if [ ! -f "src-tauri/icons/icon.svg" ]; then
    log_verbose "生成图标"
    cd "$PROJECT_ROOT"
    if [ "$VERBOSE" = true ]; then
        "$SCRIPT_DIR/generate-icons.sh" --verbose
    else
        "$SCRIPT_DIR/generate-icons.sh"
    fi
    cd "$INSTALLER_DIR"
fi

if [ "$DEV" = true ]; then
    log_info "🔧 启动开发模式..."
    npm run tauri:dev
else
    log_info "🔨 构建安装器..."
    if [ "$VERBOSE" = true ]; then
        npm run tauri:build
    else
        npm run tauri:build --silent 2>/dev/null
    fi

    if [ $? -eq 0 ]; then
        log_success "✓ 安装器构建成功"

        # 查找生成的文件
        BUNDLE_DIR="src-tauri/target/release/bundle"
        if [ -d "$BUNDLE_DIR" ] && [ "$VERBOSE" = true ]; then
            echo -e "${CYAN}📦 生成的安装器文件:${NC}"
            find "$BUNDLE_DIR" -name "*.msi" -o -name "*.exe" | while read -r file; do
                size=$(du -h "$file" | cut -f1)
                echo -e "${GREEN}  - $file ($size)${NC}"
            done
        fi
    else
        echo -e "${RED}❌ 安装器构建失败${NC}"
        exit 1
    fi
fi

# 返回项目根目录
cd "$PROJECT_ROOT"
