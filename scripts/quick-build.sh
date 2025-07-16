#!/bin/bash

# 快速构建脚本 - 适用于开发测试
set -e

# 获取脚本目录
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

# 解析参数
VERBOSE=false
while [[ $# -gt 0 ]]; do
    case $1 in
        -v|--verbose)
            VERBOSE=true
            shift
            ;;
        *)
            shift
            ;;
    esac
done

echo "🚀 CFMail 快速构建"

# 生成图标
echo "🎨 生成图标..."
cd "$PROJECT_ROOT"
if [ "$VERBOSE" = true ]; then
    "$SCRIPT_DIR/generate-icons.sh" --verbose
else
    "$SCRIPT_DIR/generate-icons.sh"
fi

# 测试构建
echo "🔨 构建安装器..."
if [ "$VERBOSE" = true ]; then
    "$SCRIPT_DIR/test-installer.sh" --verbose
else
    "$SCRIPT_DIR/test-installer.sh"
fi

echo "✅ 完成!"
