<template>
  <div class="flex flex-col h-full">
    <!-- 标题 -->
    <div class="mb-3 text-center">
      <h2 class="text-xl font-bold text-gray-800 mb-1">正在安装 CFMail</h2>
      <p class="text-sm text-gray-600">请稍候，安装程序正在配置您的系统...</p>
    </div>

    <!-- 主要内容区域 -->
    <div class="flex-1 flex flex-col space-y-3 min-h-0 pb-16">
      <!-- 当前进度 -->
      <div class="bg-white border border-gray-200 rounded-lg p-3">
        <div class="flex items-center justify-between mb-2">
          <span class="text-sm font-medium text-gray-800">{{
            currentStep
          }}</span>
          <span class="text-sm text-gray-600">{{ progress }}%</span>
        </div>

        <!-- 进度条 -->
        <div class="w-full bg-gray-200 rounded-full h-2 mb-2">
          <div
            class="bg-gradient-to-r from-blue-500 to-purple-600 h-2 rounded-full transition-all duration-500 ease-out"
            :style="{ width: progress + '%' }"
          ></div>
        </div>

        <!-- 当前操作 -->
        <div class="text-xs text-gray-500 truncate">
          {{ currentMessage }}
        </div>
      </div>

      <!-- 安装步骤列表 -->
      <div class="bg-white border border-gray-200 rounded-lg p-3 pb-4">
        <h3 class="text-sm font-semibold text-gray-800 mb-2 flex items-center">
          <svg
            class="w-4 h-4 text-green-600 mr-2"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              stroke-width="2"
              d="M9 5H7a2 2 0 00-2 2v10a2 2 0 002 2h8a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2m-6 9l2 2 4-4"
            ></path>
          </svg>
          安装步骤
        </h3>
        <div class="space-y-2">
          <div
            v-for="step in installSteps"
            :key="step.key"
            class="flex items-center text-sm"
          >
            <div class="w-4 h-4 mr-3 flex-shrink-0">
              <!-- 已完成 -->
              <svg
                v-if="step.status === 'completed'"
                class="w-4 h-4 text-green-500"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
              >
                <path
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  stroke-width="2"
                  d="M5 13l4 4L19 7"
                ></path>
              </svg>
              <!-- 失败 -->
              <svg
                v-else-if="step.status === 'failed'"
                class="w-4 h-4 text-red-500"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
              >
                <path
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  stroke-width="2"
                  d="M6 18L18 6M6 6l12 12"
                ></path>
              </svg>
              <!-- 进行中 -->
              <svg
                v-else-if="step.status === 'running'"
                class="w-4 h-4 text-blue-500 animate-spin"
                fill="none"
                viewBox="0 0 24 24"
              >
                <circle
                  class="opacity-25"
                  cx="12"
                  cy="12"
                  r="10"
                  stroke="currentColor"
                  stroke-width="4"
                ></circle>
                <path
                  class="opacity-75"
                  fill="currentColor"
                  d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
                ></path>
              </svg>
              <!-- 等待中 -->
              <div
                v-else
                class="w-4 h-4 border-2 border-gray-300 rounded-full"
              ></div>
            </div>
            <span
              :class="{
                'text-green-700 font-medium': step.status === 'completed',
                'text-red-700 font-medium': step.status === 'failed',
                'text-blue-700 font-medium': step.status === 'running',
                'text-gray-500': step.status === 'pending',
              }"
            >
              {{ step.name }}
            </span>
            <div class="ml-auto text-xs text-gray-400">
              {{ getStepDescription(step.key) }}
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 底部按钮 - 固定在底部 -->
    <div
      class="absolute bottom-0 left-0 right-0 p-4 bg-white border-t border-gray-200 flex justify-between"
    >
      <button v-if="isError" @click="goBack" class="btn btn-secondary">
        返回
      </button>
      <div v-else></div>

      <div class="flex space-x-2">
        <button
          @click="
            () => {
              console.log('取消按钮被点击');
              console.log('isError:', isError.value);
              exitInstaller();
            }
          "
          :class="
            isError
              ? 'btn btn-secondary'
              : 'btn btn-secondary opacity-50 cursor-not-allowed'
          "
        >
          取消
        </button>
        <button v-if="isError" @click="retryInstall" class="btn btn-primary">
          重试
        </button>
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
    const installScope = ref("用户安装");
    const isError = ref(false);
    const showDetails = ref(false);
    let unlisten = null;

    // 安装步骤列表 - 简化为4个步骤
    const installSteps = ref([
      { key: "preparing", name: "准备安装环境", status: "pending" },
      { key: "copying", name: "复制程序文件", status: "pending" },
      { key: "environment", name: "配置环境变量", status: "pending" },
      { key: "completed", name: "完成安装", status: "pending" },
    ]);

    // 更新步骤状态
    const updateStepStatus = (stepKey, status) => {
      const step = installSteps.value.find((s) => s.key === stepKey);
      if (step) {
        step.status = status;
      }
    };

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
        installScope.value =
          config.install_scope === "system" ? "系统安装" : "用户安装";

        // 监听安装进度
        unlisten = await listen("install-progress", (event) => {
          const data = event.payload;
          currentStep.value = getStepName(data.step);
          progress.value = data.progress;
          currentMessage.value = data.message;

          // 更新步骤状态
          // 将之前的步骤标记为完成
          installSteps.value.forEach((step) => {
            if (step.key === data.step) {
              step.status = "running";
            } else if (getStepOrder(step.key) < getStepOrder(data.step)) {
              step.status = "completed";
            }
          });

          // 如果是最后一步且进度100%，标记为完成
          if (data.step === "completed" && data.progress === 100) {
            updateStepStatus("completed", "completed");
          }
        });

        // 执行安装
        await invoke("install_cfmail", { config });

        // 安装完成，跳转到完成页面
        setTimeout(() => {
          if (window.installerApp?.goToComplete) {
            window.installerApp.goToComplete();
          }
        }, 800);
      } catch (error) {
        console.error("安装失败:", error);
        isError.value = true;
        currentStep.value = "安装失败";
        currentMessage.value = error.toString();

        // 将当前正在进行的步骤标记为失败
        const runningStep = installSteps.value.find(
          (step) => step.status === "running"
        );
        if (runningStep) {
          runningStep.status = "failed";
        } else {
          // 如果没有正在进行的步骤，将第一个未完成的步骤标记为失败
          const pendingStep = installSteps.value.find(
            (step) => step.status === "pending"
          );
          if (pendingStep) {
            pendingStep.status = "failed";
          }
        }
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

    // 获取步骤顺序
    const getStepOrder = (stepKey) => {
      const stepOrder = {
        preparing: 0,
        copying: 1,
        environment: 2,
        completed: 3,
      };
      return stepOrder[stepKey] || 0;
    };

    // 获取步骤描述
    const getStepDescription = (stepKey) => {
      const descriptions = {
        preparing: "检查系统环境",
        copying: "复制可执行文件",
        environment: "配置环境变量和快捷方式",
        completed: "完成安装配置",
      };
      return descriptions[stepKey] || "";
    };

    // 重试安装
    const retryInstall = () => {
      isError.value = false;
      progress.value = 0;
      currentStep.value = "准备安装...";
      currentMessage.value = "";

      // 重置所有步骤状态
      installSteps.value.forEach((step) => {
        step.status = "pending";
      });

      startInstall();
    };

    // 返回上一步
    const goBack = () => {
      // 使用路由返回到安装路径页面
      if (window.installerApp?.router) {
        window.installerApp.router.push("/install-path");
      }
    };

    // 退出安装程序
    const exitInstaller = () => {
      console.log("exitInstaller 被调用");
      console.log("isError.value:", isError.value);

      // 只有在安装失败时才允许退出
      if (!isError.value) {
        console.log("安装未失败，不允许退出");
        return;
      }

      console.log("window.installerApp:", window.installerApp);
      console.log(
        "window.installerApp?.exitApp:",
        window.installerApp?.exitApp
      );

      if (window.installerApp?.exitApp) {
        console.log("调用 exitApp");
        window.installerApp.exitApp();
      } else {
        console.error("exitApp 方法不存在");
      }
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
      installScope,
      isError,
      showDetails,
      installSteps,
      getStepDescription,
      retryInstall,
      goBack,
      exitInstaller,
    };
  },
};
</script>

<style scoped>
/* 安装页面样式 */
</style>
