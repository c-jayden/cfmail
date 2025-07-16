#!/bin/bash

# CFMail 构建入口脚本
# 这个脚本位于项目根目录，用于调用 scripts 目录中的构建脚本

set -e

# 获取项目根目录
PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SCRIPTS_DIR="$PROJECT_ROOT/scripts"

# 颜色定义
GREEN='\033[0;32m'
CYAN='\033[0;36m'
YELLOW='\033[1;33m'
NC='\033[0m'

# 显示帮助信息
show_help() {
    echo "CFMail 构建工具"
    echo ""
    echo "用法: $0 [COMMAND] [OPTIONS]"
    echo ""
    echo "命令:"
    echo "  build [OPTIONS]     构建安装器"
    echo "  test [--dev]        测试安装器"
    echo "  icons               生成图标"
    echo "  quick               快速构建（图标+测试）"
    echo "  check               检测构建环境"
    echo "  help                显示此帮助信息"
    echo ""
    echo "构建选项:"
    echo "  --version VERSION   设置版本号 (默认: 1.0.0)"
    echo "  --clean            清理构建目录"
    echo "  --dev              开发模式"
    echo "  -v, --verbose      详细输出"
    echo ""
    echo "示例:"
    echo "  $0 check           # 检测构建环境"
    echo "  $0 quick           # 快速构建和测试"
    echo "  $0 quick -v        # 快速构建（详细输出）"
    echo "  $0 build --clean   # 清理构建"
    echo "  $0 test --dev      # 开发模式测试"
    echo "  $0 icons -v        # 生成图标（详细输出）"
}

# 检查 scripts 目录
if [ ! -d "$SCRIPTS_DIR" ]; then
    echo -e "${RED}❌ scripts 目录不存在: $SCRIPTS_DIR${NC}"
    exit 1
fi

# 解析命令
case "${1:-help}" in
    build)
        shift
        echo -e "${CYAN}🔨 构建 CFMail 安装器...${NC}"
        "$SCRIPTS_DIR/build-tauri-installer.sh" "$@"
        ;;
    test)
        shift
        echo -e "${CYAN}🧪 测试 CFMail 安装器...${NC}"
        "$SCRIPTS_DIR/test-installer.sh" "$@"
        ;;
    icons)
        shift
        echo -e "${CYAN}🎨 生成应用图标...${NC}"
        "$SCRIPTS_DIR/generate-icons.sh" "$@"
        ;;
    quick)
        shift
        echo -e "${CYAN}🚀 快速构建...${NC}"
        "$SCRIPTS_DIR/quick-build.sh" "$@"
        ;;
    check)
        echo -e "${CYAN}🔍 检测构建环境...${NC}"
        "$SCRIPTS_DIR/check-env.sh"
        ;;
    help|--help|-h)
        show_help
        ;;
    *)
        echo "未知命令: $1"
        echo "使用 '$0 help' 查看帮助信息"
        exit 1
        ;;
esac
