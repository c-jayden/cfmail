#!/bin/bash

# CFMail 图标生成脚本
set -e

# 颜色定义
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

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

log_info "🎨 生成应用图标..."

# 设置路径
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
ICONS_DIR="$PROJECT_ROOT/installer/src-tauri/icons"
SVG_FILE="$ICONS_DIR/icon.svg"

# 创建图标目录
mkdir -p "$ICONS_DIR"

# 创建 SVG 图标
log_verbose "创建 SVG 图标"
cat > "$SVG_FILE" << 'EOF'
<svg width="512" height="512" viewBox="0 0 512 512" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <!-- 渐变定义 -->
    <linearGradient id="bgGradient" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" style="stop-color:#667eea;stop-opacity:1" />
      <stop offset="100%" style="stop-color:#764ba2;stop-opacity:1" />
    </linearGradient>
    
    <linearGradient id="letterGradient" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" style="stop-color:#ffffff;stop-opacity:1" />
      <stop offset="100%" style="stop-color:#f0f9ff;stop-opacity:1" />
    </linearGradient>
    
    <linearGradient id="shadowGradient" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" style="stop-color:#000000;stop-opacity:0.3" />
      <stop offset="100%" style="stop-color:#000000;stop-opacity:0.1" />
    </linearGradient>
  </defs>
  
  <!-- 背景圆形 -->
  <circle cx="256" cy="256" r="240" fill="url(#bgGradient)" stroke="none"/>
  
  <!-- 内阴影效果 -->
  <circle cx="256" cy="256" r="240" fill="none" stroke="url(#shadowGradient)" stroke-width="8" opacity="0.3"/>
  
  <!-- 邮件图标背景 -->
  <rect x="128" y="180" width="256" height="180" rx="20" ry="20" fill="rgba(255,255,255,0.1)" stroke="rgba(255,255,255,0.3)" stroke-width="2"/>
  
  <!-- 邮件主体 -->
  <rect x="140" y="192" width="232" height="156" rx="12" ry="12" fill="rgba(255,255,255,0.9)" stroke="none"/>
  
  <!-- 邮件顶部条纹 -->
  <rect x="140" y="192" width="232" height="40" rx="12" ry="12" fill="url(#letterGradient)"/>
  <rect x="140" y="220" width="232" height="128" fill="rgba(255,255,255,0.95)"/>
  
  <!-- CF 字母 -->
  <g transform="translate(256,256)">
    <!-- C 字母 -->
    <path d="M -60 -40 Q -80 -40 -80 -20 L -80 20 Q -80 40 -60 40 L -40 40 L -40 20 L -60 20 Q -65 20 -65 15 L -65 -15 Q -65 -20 -60 -20 L -40 -20 L -40 -40 Z" 
          fill="url(#letterGradient)" stroke="rgba(102,126,234,0.5)" stroke-width="1"/>
    
    <!-- F 字母 -->
    <path d="M 20 -40 L 20 40 L 35 40 L 35 10 L 55 10 L 55 -5 L 35 -5 L 35 -25 L 60 -25 L 60 -40 Z" 
          fill="url(#letterGradient)" stroke="rgba(102,126,234,0.5)" stroke-width="1"/>
  </g>
  
  <!-- 装饰性元素 - 邮件线条 -->
  <line x1="160" y1="260" x2="280" y2="260" stroke="rgba(102,126,234,0.3)" stroke-width="2" stroke-linecap="round"/>
  <line x1="160" y1="280" x2="320" y2="280" stroke="rgba(102,126,234,0.2)" stroke-width="2" stroke-linecap="round"/>
  <line x1="160" y1="300" x2="240" y2="300" stroke="rgba(102,126,234,0.2)" stroke-width="2" stroke-linecap="round"/>
  
  <!-- 云朵装饰 (Cloudflare 主题) -->
  <g transform="translate(350,150)" opacity="0.3">
    <circle cx="0" cy="0" r="12" fill="rgba(255,255,255,0.6)"/>
    <circle cx="15" cy="-5" r="8" fill="rgba(255,255,255,0.6)"/>
    <circle cx="25" cy="0" r="10" fill="rgba(255,255,255,0.6)"/>
    <circle cx="12" cy="8" r="6" fill="rgba(255,255,255,0.6)"/>
  </g>
  
  <!-- 高光效果 -->
  <ellipse cx="200" cy="180" rx="60" ry="30" fill="rgba(255,255,255,0.2)" transform="rotate(-30 200 180)"/>
</svg>
EOF

log_verbose "SVG 图标已创建"

# 检查 ImageMagick
if ! magick --version &> /dev/null; then
    echo -e "${YELLOW}⚠️  ImageMagick 未找到，请安装 ImageMagick${NC}"
    echo -e "${YELLOW}💡 请确保 ImageMagick 已安装并在 PATH 中${NC}"
    echo -e "${YELLOW}💡 Windows: 下载并安装 ImageMagick，确保勾选 'Add to PATH'${NC}"
    exit 1
else
    MAGICK_VERSION=$(magick --version 2>/dev/null | head -n1 | cut -d' ' -f3)
    log_verbose "找到 ImageMagick $MAGICK_VERSION"
fi

# 生成不同尺寸的 PNG 图标
log_verbose "转换为 PNG 格式"

# 32x32
magick "$SVG_FILE" -resize 32x32 -background transparent "$ICONS_DIR/32x32.png" 2>/dev/null
log_verbose "生成 32x32.png"

# 128x128
magick "$SVG_FILE" -resize 128x128 -background transparent "$ICONS_DIR/128x128.png" 2>/dev/null
log_verbose "生成 128x128.png"

# 128x128@2x (实际是 256x256)
magick "$SVG_FILE" -resize 256x256 -background transparent "$ICONS_DIR/128x128@2x.png" 2>/dev/null
log_verbose "生成 128x128@2x.png"

# 生成 ICO 文件 (Windows)
log_verbose "生成 Windows ICO 文件"
magick "$SVG_FILE" -resize 256x256 -background transparent \
    \( -clone 0 -resize 16x16 \) \
    \( -clone 0 -resize 32x32 \) \
    \( -clone 0 -resize 48x48 \) \
    \( -clone 0 -resize 64x64 \) \
    \( -clone 0 -resize 128x128 \) \
    \( -clone 0 -resize 256x256 \) \
    -delete 0 "$ICONS_DIR/icon.ico" 2>/dev/null
log_verbose "生成 icon.ico"

# 生成 ICNS 文件 (macOS)
log_verbose "生成 macOS ICNS 文件"

# 创建临时目录
TEMP_ICONSET="$ICONS_DIR/icon.iconset"
mkdir -p "$TEMP_ICONSET"

# 生成各种尺寸
magick "$SVG_FILE" -resize 16x16 -background transparent "$TEMP_ICONSET/icon_16x16.png"
magick "$SVG_FILE" -resize 32x32 -background transparent "$TEMP_ICONSET/icon_16x16@2x.png"
magick "$SVG_FILE" -resize 32x32 -background transparent "$TEMP_ICONSET/icon_32x32.png"
magick "$SVG_FILE" -resize 64x64 -background transparent "$TEMP_ICONSET/icon_32x32@2x.png"
magick "$SVG_FILE" -resize 128x128 -background transparent "$TEMP_ICONSET/icon_128x128.png"
magick "$SVG_FILE" -resize 256x256 -background transparent "$TEMP_ICONSET/icon_128x128@2x.png"
magick "$SVG_FILE" -resize 256x256 -background transparent "$TEMP_ICONSET/icon_256x256.png"
magick "$SVG_FILE" -resize 512x512 -background transparent "$TEMP_ICONSET/icon_256x256@2x.png"
magick "$SVG_FILE" -resize 512x512 -background transparent "$TEMP_ICONSET/icon_512x512.png"
magick "$SVG_FILE" -resize 1024x1024 -background transparent "$TEMP_ICONSET/icon_512x512@2x.png"

# 尝试使用 iconutil (macOS) 或 png2icns
if command -v iconutil &> /dev/null; then
    iconutil -c icns "$TEMP_ICONSET" -o "$ICONS_DIR/icon.icns" 2>/dev/null
    log_verbose "生成 icon.icns (使用 iconutil)"
elif command -v png2icns &> /dev/null; then
    png2icns "$ICONS_DIR/icon.icns" "$TEMP_ICONSET"/*.png 2>/dev/null
    log_verbose "生成 icon.icns (使用 png2icns)"
else
    # 使用 ImageMagick 作为后备方案
    magick "$TEMP_ICONSET"/icon_*.png "$ICONS_DIR/icon.icns" 2>/dev/null
    if [ "$VERBOSE" = true ]; then
        echo -e "${YELLOW}⚠️  使用 ImageMagick 生成 icon.icns (可能不完全兼容)${NC}"
    fi
fi

# 清理临时文件
rm -rf "$TEMP_ICONSET"

# 生成高分辨率图标用于安装器
log_verbose "生成安装器图标"
magick "$SVG_FILE" -resize 512x512 -background transparent "$ICONS_DIR/installer-icon.png" 2>/dev/null
log_verbose "生成 installer-icon.png"

# 显示生成的文件
if [ "$VERBOSE" = true ]; then
    echo -e "${CYAN}📋 生成的图标文件:${NC}"
    ls -la "$ICONS_DIR" | grep -E '\.(png|ico|icns|svg)$' | while read -r line; do
        echo -e "${GREEN}  $line${NC}"
    done
fi

log_success "✓ 图标生成完成"
