import { createI18n } from "vue-i18n";

// 中文翻译
const zh = {
  common: {
    next: "下一步",
    back: "上一步",
    cancel: "取消",
    confirm: "确认",
    close: "关闭",
    exit: "退出",
    agree: "我同意",
    install: "安装",
    installing: "正在安装...",
    complete: "完成",
    error: "错误",
    warning: "警告",
    success: "成功",
    recommended: "推荐",
    adminRequired: "需要管理员权限",
  },
  header: {
    title: "CFMail 安装器",
    subtitle: "Cloudflare 邮箱别名生成器",
  },
  language: {
    title: "选择语言",
    subtitle: "请选择安装程序的显示语言",
    chinese: "简体中文",
    english: "English",
    note: "您可以在安装过程中随时更改语言设置",
  },
  welcome: {
    title: "欢迎使用 CFMail",
    subtitle: "CFMail 是一个强大的 Cloudflare 邮箱别名生成器",
    description: "这个安装向导将引导您完成 CFMail 的安装过程。",
    version: "版本",
    features: {
      title: "主要功能：",
      items: [
        "快速生成 Cloudflare 邮箱别名",
        "简洁直观的用户界面",
        "支持多种配置选项",
        "跨平台支持",
      ],
    },
  },
  license: {
    title: "许可协议",
    subtitle: "请仔细阅读以下许可协议",
    content: `MIT 许可证

版权所有 (c) 2024 CFMail

特此免费授予任何获得本软件及相关文档文件（"软件"）副本的人不受限制地处理软件的权利，包括但不限于使用、复制、修改、合并、发布、分发、再许可和/或销售软件副本的权利，并允许向其提供软件的人员这样做，但须符合以下条件：

上述版权声明和本许可声明应包含在软件的所有副本或重要部分中。

本软件按"原样"提供，不提供任何形式的明示或暗示保证，包括但不限于对适销性、特定用途适用性和非侵权性的保证。在任何情况下，作者或版权持有人均不对任何索赔、损害或其他责任负责，无论是在合同诉讼、侵权行为还是其他方面，由软件或软件的使用或其他交易引起、由此产生或与之相关。`,
    checkbox: "我已阅读并同意上述许可协议",
  },
  scope: {
    title: "安装范围",
    subtitle: "选择安装范围",
    user: {
      title: "仅为当前用户安装",
      description: "推荐选项，无需管理员权限",
    },
    system: {
      title: "为所有用户安装",
      description: "需要管理员权限",
    },
  },
  installPath: {
    title: "选择安装位置",
    subtitle: "选择 CFMail 的安装目录",
    directory: "安装目录",
    placeholder: "选择安装目录...",
    browse: "浏览...",
    requiredSpace: "所需空间：",
    availableSpace: "可用空间：",
    aboutSize: "约 10 MB",
    selectDirectory: "选择安装目录",
    invalidPath: "所选路径无效或没有写入权限，请选择其他目录",
    options: {
      title: "安装选项",
      desktop: "创建桌面快捷方式",
      startMenu: "创建开始菜单快捷方式",
      addPath: "添加到系统 PATH",
    },
  },
  scope: {
    title: "安装范围",
    subtitle: "选择安装范围",
    pathPreview: "安装路径预览",
    user: {
      title: "仅为当前用户安装",
      description: "推荐选项，无需管理员权限",
    },
    system: {
      title: "为所有用户安装",
      description: "需要管理员权限",
    },
  },
  installing: {
    title: "正在安装",
    subtitle: "请稍候，安装程序正在配置您的系统...",
    cancelled: "安装已被用户取消",
    failed: "安装失败",
    preparing: "准备安装...",
    stepsTitle: "安装步骤",
    steps: {
      preparing: "准备安装环境",
      copying: "复制程序文件",
      environment: "配置环境变量",
      completed: "完成安装",
      extracting: "正在解压文件...",
      shortcuts: "正在创建快捷方式...",
      registry: "正在更新注册表...",
      cleanup: "正在清理临时文件...",
    },
    stepDescriptions: {
      preparing: "检查系统环境",
      copying: "复制可执行文件",
      environment: "配置环境变量和快捷方式",
      completed: "完成安装配置",
    },
  },
  complete: {
    title: "安装完成",
    subtitle: "CFMail 已成功安装到您的计算机上",
    quickStart: "快速启动",
    pathAdded: "CFMail 已添加到系统 PATH，您可以在任何位置使用：",
    initComment: "首次使用建议先初始化配置",
    helpComment: "查看所有可用命令",
    tip: "提示",
    restartTip: "重新打开命令提示符以确保 PATH 环境变量生效",
    launch: "立即启动 CFMail",
    finish: "完成",
  },
  dialog: {
    exitConfirm: {
      title: "确认退出",
      message: "确定要退出安装程序吗？",
      cancel: "取消",
      exit: "退出",
    },
    cancelConfirm: {
      title: "确认取消",
      message: "确定要取消安装吗？",
      cancel: "继续安装",
      confirm: "取消安装",
    },
    forceClose: {
      title: "警告",
      installing: "安装正在进行中，强制关闭可能导致系统不稳定。确定要退出吗？",
      uninstalling:
        "卸载正在进行中，强制关闭可能导致系统状态不一致。确定要退出吗？",
      confirm: "强制退出",
      cancel: "取消",
    },
    directoryNotEmpty: {
      title: "确认安装",
      message: "安装目录不为空，继续安装可能会覆盖现有文件。\n\n是否继续安装？",
      confirm: "继续安装",
      cancel: "取消",
    },
  },
};

// 英文翻译
const en = {
  common: {
    next: "Next",
    back: "Back",
    cancel: "Cancel",
    confirm: "Confirm",
    close: "Close",
    exit: "Exit",
    agree: "I Agree",
    install: "Install",
    installing: "Installing...",
    complete: "Complete",
    error: "Error",
    warning: "Warning",
    success: "Success",
    recommended: "Recommended",
    adminRequired: "Admin Required",
  },
  header: {
    title: "CFMail Installer",
    subtitle: "Cloudflare Email Alias Generator",
  },
  language: {
    title: "Choose Language",
    subtitle: "Please select the display language for the installer",
    chinese: "简体中文",
    english: "English",
    note: "You can change the language settings at any time during installation",
  },
  welcome: {
    title: "Welcome to CFMail",
    subtitle: "CFMail is a powerful Cloudflare email alias generator",
    description:
      "This installation wizard will guide you through the CFMail installation process.",
    version: "Version",
    features: {
      title: "Key Features:",
      items: [
        "Quick Cloudflare email alias generation",
        "Clean and intuitive user interface",
        "Multiple configuration options",
        "Cross-platform support",
      ],
    },
  },
  license: {
    title: "License Agreement",
    subtitle: "Please read the following license agreement carefully",
    content: `MIT License

Copyright (c) 2024 CFMail

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.`,
    checkbox: "I have read and agree to the above license agreement",
  },
  scope: {
    title: "Installation Scope",
    subtitle: "Choose installation scope",
    user: {
      title: "Install for current user only",
      description: "Recommended option, no administrator privileges required",
    },
    system: {
      title: "Install for all users",
      description: "Administrator privileges required",
    },
  },
  installPath: {
    title: "Choose Install Location",
    subtitle: "Choose the installation directory for CFMail",
    directory: "Installation Directory",
    placeholder: "Choose installation directory...",
    browse: "Browse...",
    requiredSpace: "Required space:",
    availableSpace: "Available space:",
    aboutSize: "About 10 MB",
    selectDirectory: "Select Installation Directory",
    invalidPath:
      "Selected path is invalid or no write permission, please choose another directory",
    options: {
      title: "Installation Options",
      desktop: "Create desktop shortcut",
      startMenu: "Create start menu shortcut",
      addPath: "Add to system PATH",
    },
  },
  scope: {
    title: "Installation Scope",
    subtitle: "Choose installation scope",
    pathPreview: "Installation Path Preview",
    user: {
      title: "Install for current user only",
      description: "Recommended option, no administrator privileges required",
    },
    system: {
      title: "Install for all users",
      description: "Administrator privileges required",
    },
  },
  installing: {
    title: "Installing",
    subtitle: "Please wait, the installer is configuring your system...",
    cancelled: "Installation cancelled by user",
    failed: "Installation Failed",
    preparing: "Preparing installation...",
    stepsTitle: "Installation Steps",
    steps: {
      preparing: "Preparing installation environment",
      copying: "Copying program files",
      environment: "Configuring environment variables",
      completed: "Installation completed",
      extracting: "Extracting files...",
      shortcuts: "Creating shortcuts...",
      registry: "Updating registry...",
      cleanup: "Cleaning up temporary files...",
    },
    stepDescriptions: {
      preparing: "Checking system environment",
      copying: "Copying executable files",
      environment: "Configuring environment variables and shortcuts",
      completed: "Completing installation configuration",
    },
  },
  complete: {
    title: "Installation Complete",
    subtitle: "CFMail has been successfully installed on your computer",
    quickStart: "Quick Start",
    pathAdded: "CFMail has been added to system PATH, you can use it anywhere:",
    initComment: "Recommended to initialize configuration first",
    helpComment: "View all available commands",
    tip: "Tip",
    restartTip:
      "Restart command prompt to ensure PATH environment variable takes effect",
    launch: "Launch CFMail now",
    finish: "Finish",
  },
  dialog: {
    exitConfirm: {
      title: "Confirm Exit",
      message: "Are you sure you want to exit the installer?",
      cancel: "Cancel",
      exit: "Exit",
    },
    cancelConfirm: {
      title: "Confirm Cancel",
      message: "Are you sure you want to cancel the installation?",
      cancel: "Continue Installation",
      confirm: "Cancel Installation",
    },
    forceClose: {
      title: "Warning",
      installing:
        "Installation is in progress, force closing may cause system instability. Are you sure you want to exit?",
      uninstalling:
        "Uninstallation is in progress, force closing may cause system state inconsistency. Are you sure you want to exit?",
      confirm: "Force Exit",
      cancel: "Cancel",
    },
    directoryNotEmpty: {
      title: "Confirm Installation",
      message:
        "Installation directory is not empty, continuing installation may overwrite existing files.\n\nDo you want to continue installation?",
      confirm: "Continue Installation",
      cancel: "Cancel",
    },
  },
};

const messages = {
  zh,
  en,
};

const i18n = createI18n({
  locale: "zh", // 默认语言
  fallbackLocale: "en",
  messages,
  legacy: false, // 使用组合式API模式
  globalInjection: true, // 启用全局注入，允许在模板中使用$t
});

export default i18n;
