<template>
  <div class="flex flex-col h-full">
    <!-- 标题 -->
    <div class="mb-8 text-center">
      <h2 class="text-2xl font-bold text-gray-800 mb-2">正在安装 CFMail</h2>
      <p class="text-gray-600">请稍候，安装程序正在复制文件...</p>
    </div>

    <!-- 安装动画 -->
    <div class="flex-1 flex items-center justify-center">
      <div class="text-center">
        <!-- 旋转动画 -->
        <div class="relative mb-8">
          <div class="w-32 h-32 mx-auto">
            <!-- 外圈 -->
            <div
              class="absolute inset-0 border-4 border-gray-200 rounded-full"
            ></div>
            <!-- 进度圈 -->
            <div
              class="absolute inset-0 border-4 border-blue-500 rounded-full transition-all duration-500 ease-out"
              :style="{
                'border-top-color': 'transparent',
                'border-right-color': progress > 25 ? '#3b82f6' : 'transparent',
                'border-bottom-color':
                  progress > 50 ? '#3b82f6' : 'transparent',
                'border-left-color': progress > 75 ? '#3b82f6' : 'transparent',
                transform: `rotate(${progress * 3.6}deg)`,
              }"
            ></div>
            <!-- 中心图标 -->
            <div class="absolute inset-0 flex items-center justify-center">
              <div
                class="w-16 h-16 bg-gradient-to-br from-blue-500 to-purple-600 rounded-full flex items-center justify-center text-white text-2xl font-bold"
              >
                CF
              </div>
            </div>
          </div>
        </div>

        <!-- 进度信息 -->
        <div class="space-y-4">
          <div class="text-lg font-semibold text-gray-800">
            {{ currentStep }}
          </div>

          <!-- 进度条 -->
          <div class="progress-bar max-w-md mx-auto">
            <div
              class="progress-fill transition-all duration-500"
              :style="{ width: progress + '%' }"
            ></div>
          </div>

          <div class="text-sm text-gray-600">{{ progress }}% 完成</div>

          <!-- 当前操作 -->
          <div class="text-sm text-gray-500 min-h-[20px]">
            {{ currentMessage }}
          </div>
        </div>
      </div>
    </div>

    <!-- 安装详情 -->
    <div class="mt-8 bg-gray-50 rounded-lg p-4">
      <h3 class="text-sm font-semibold text-gray-700 mb-2">安装详情</h3>
      <div class="space-y-1 text-xs text-gray-600">
        <div class="flex justify-between">
          <span>安装位置：</span>
          <span class="font-mono">{{ installPath }}</span>
        </div>
        <div class="flex justify-between">
          <span>版本：</span>
          <span>1.0.0</span>
        </div>
        <div class="flex justify-between">
          <span>大小：</span>
          <span>约 10 MB</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import { ref, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/tauri";
import { listen } from "@tauri-apps/api/event";

export default {
  name: "Installing",
  setup() {
    const progress = ref(0);
    const currentStep = ref("准备安装...");
    const currentMessage = ref("");
    const installPath = ref("");
    let unlisten = null;

    // 开始安装
    const startInstall = async () => {
      try {
        // 获取安装配置
        const globalConfig = window.installerApp?.installConfig?.value || {};

        // 转换为Rust期望的格式
        const config = {
          install_path:
            globalConfig.install_path ||
            "C:\\Users\\%USERNAME%\\AppData\\Local\\CFMail",
          install_scope: globalConfig.install_scope || "user",
          language: globalConfig.language || "zh",
          create_desktop_shortcut:
            globalConfig.create_desktop_shortcut !== false,
          create_start_menu_shortcut:
            globalConfig.create_start_menu_shortcut !== false,
          add_to_path: globalConfig.add_to_path !== false,
        };

        installPath.value = config.install_path;

        // 监听安装进度
        unlisten = await listen("install-progress", (event) => {
          const data = event.payload;
          currentStep.value = getStepName(data.step);
          progress.value = data.progress;
          currentMessage.value = data.message;
        });

        // 执行安装
        await invoke("install_cfmail", { config });

        // 安装完成，跳转到完成页面
        setTimeout(() => {
          if (window.installerApp?.goToComplete) {
            window.installerApp.goToComplete();
          }
        }, 1000);
      } catch (error) {
        console.error("安装失败:", error);
        currentStep.value = "安装失败";
        currentMessage.value = error.toString();
      }
    };

    // 获取步骤名称
    const getStepName = (step) => {
      const stepNames = {
        preparing: "准备安装",
        copying: "复制文件",
        shortcuts: "创建快捷方式",
        environment: "配置环境",
        registry: "写入注册表",
        completed: "安装完成",
      };
      return stepNames[step] || step;
    };

    onMounted(() => {
      startInstall();
    });

    onUnmounted(() => {
      if (unlisten) {
        unlisten();
      }
    });

    return {
      progress,
      currentStep,
      currentMessage,
      installPath,
    };
  },
};
</script>

<style scoped>
@keyframes spin {
  from {
    transform: rotate(0deg);
  }
  to {
    transform: rotate(360deg);
  }
}

.animate-spin {
  animation: spin 2s linear infinite;
}
</style>
