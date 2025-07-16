<template>
  <div class="flex flex-col h-full">
    <!-- 成功图标和标题 -->
    <div class="text-center mb-8">
      <!-- 成功图标 -->
      <div class="w-24 h-24 mx-auto mb-6 bg-green-100 rounded-full flex items-center justify-center">
        <svg class="w-12 h-12 text-green-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7"></path>
        </svg>
      </div>

      <h2 class="text-3xl font-bold text-gray-800 mb-4">
        安装完成！
      </h2>
      <p class="text-lg text-gray-600 mb-6">
        CFMail 已成功安装到您的计算机上
      </p>
    </div>

    <!-- 安装信息 -->
    <div class="bg-green-50 rounded-lg p-6 mb-6">
      <h3 class="text-lg font-semibold text-green-800 mb-4">安装摘要</h3>
      <div class="space-y-3 text-sm">
        <div class="flex items-center justify-between">
          <span class="text-green-700">安装位置：</span>
          <span class="font-mono text-green-800 text-xs">{{ installPath }}</span>
        </div>
        <div class="flex items-center justify-between">
          <span class="text-green-700">版本：</span>
          <span class="text-green-800">1.0.0</span>
        </div>
        <div class="flex items-center justify-between" v-if="shortcuts.desktop">
          <span class="text-green-700">桌面快捷方式：</span>
          <span class="text-green-800">✓ 已创建</span>
        </div>
        <div class="flex items-center justify-between" v-if="shortcuts.startMenu">
          <span class="text-green-700">开始菜单：</span>
          <span class="text-green-800">✓ 已创建</span>
        </div>
        <div class="flex items-center justify-between" v-if="shortcuts.path">
          <span class="text-green-700">环境变量：</span>
          <span class="text-green-800">✓ 已添加到 PATH</span>
        </div>
      </div>
    </div>

    <!-- 快速开始 -->
    <div class="bg-blue-50 rounded-lg p-6 mb-6">
      <h3 class="text-lg font-semibold text-blue-800 mb-4">快速开始</h3>
      <div class="space-y-3 text-sm text-blue-700">
        <p>现在您可以开始使用 CFMail 了！以下是一些常用命令：</p>
        
        <div class="bg-white rounded p-3 font-mono text-xs space-y-1">
          <div><span class="text-blue-600">cfmail --help</span> <span class="text-gray-500"># 查看帮助信息</span></div>
          <div><span class="text-blue-600">cfmail init</span> <span class="text-gray-500"># 初始化配置文件</span></div>
          <div><span class="text-blue-600">cfmail generate</span> <span class="text-gray-500"># 生成邮箱别名</span></div>
          <div><span class="text-blue-600">cfmail list</span> <span class="text-gray-500"># 查看别名列表</span></div>
        </div>
      </div>
    </div>

    <!-- 操作按钮 -->
    <div class="flex-1 flex items-end">
      <div class="w-full space-y-4">
        <!-- 启动选项 -->
        <div class="space-y-3">
          <label class="checkbox-group cursor-pointer">
            <input 
              type="checkbox" 
              class="checkbox" 
              v-model="openTerminal"
            />
            <span class="text-sm text-gray-700">
              打开命令提示符并显示 CFMail 帮助信息
            </span>
          </label>

          <label class="checkbox-group cursor-pointer">
            <input 
              type="checkbox" 
              class="checkbox" 
              v-model="openFolder"
            />
            <span class="text-sm text-gray-700">
              打开安装目录
            </span>
          </label>
        </div>

        <!-- 底部按钮 -->
        <div class="flex justify-between items-center pt-4 border-t">
          <div class="text-sm text-gray-500">
            感谢您使用 CFMail！
          </div>
          
          <div class="flex space-x-3">
            <button 
              @click="openInstallDir" 
              class="btn btn-secondary"
              v-if="openFolder"
            >
              打开目录
            </button>
            <button 
              @click="launchApp" 
              class="btn btn-primary"
              v-if="openTerminal"
            >
              启动 CFMail
            </button>
            <button 
              @click="finish" 
              class="btn btn-success"
            >
              完成
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/tauri'
import { appWindow } from '@tauri-apps/api/window'

export default {
  name: 'Complete',
  setup() {
    const installPath = ref('')
    const openTerminal = ref(true)
    const openFolder = ref(false)
    const shortcuts = ref({
      desktop: false,
      startMenu: false,
      path: false
    })

    // 打开安装目录
    const openInstallDir = async () => {
      try {
        await invoke('open_install_directory', { path: installPath.value })
      } catch (error) {
        console.error('打开目录失败:', error)
      }
    }

    // 启动应用
    const launchApp = async () => {
      try {
        // 这里可以启动 CFMail 或打开命令提示符
        await invoke('open_install_directory', { path: installPath.value })
        // 或者执行其他启动逻辑
      } catch (error) {
        console.error('启动应用失败:', error)
      }
    }

    // 完成安装
    const finish = async () => {
      if (openFolder.value) {
        await openInstallDir()
      }
      
      if (openTerminal.value) {
        await launchApp()
      }

      // 关闭安装程序
      setTimeout(async () => {
        await appWindow.close()
      }, 500)
    }

    onMounted(() => {
      // 获取安装配置信息
      const config = window.installerApp?.installConfig?.value
      if (config) {
        installPath.value = config.installPath
        shortcuts.value = {
          desktop: config.createDesktopShortcut,
          startMenu: config.createStartMenuShortcut,
          path: config.addToPath
        }
      }
    })

    return {
      installPath,
      openTerminal,
      openFolder,
      shortcuts,
      openInstallDir,
      launchApp,
      finish
    }
  }
}
</script>
