<template>
  <div class="flex flex-col h-full bg-gradient-to-br from-red-50 to-orange-50">
    <!-- 标题区域 -->
    <div class="text-center py-8">
      <div
        class="w-16 h-16 mx-auto mb-4 bg-red-100 rounded-full flex items-center justify-center"
      >
        <svg
          class="w-8 h-8 text-red-600"
          fill="none"
          stroke="currentColor"
          viewBox="0 0 24 24"
        >
          <path
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-width="2"
            d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
          />
        </svg>
      </div>
      <h1 class="text-2xl font-bold text-gray-800 mb-2">卸载 CFMail</h1>
      <p class="text-gray-600">确认要卸载 CFMail 吗？</p>
    </div>

    <!-- 内容区域 -->
    <div class="flex-1 px-8">
      <div v-if="!isUninstalling && !isCompleted" class="max-w-md mx-auto">
        <div class="bg-white rounded-lg shadow-sm border border-red-200 p-6">
          <div class="text-center mb-6">
            <div
              class="w-12 h-12 mx-auto mb-3 bg-yellow-100 rounded-full flex items-center justify-center"
            >
              <svg
                class="w-6 h-6 text-yellow-600"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
              >
                <path
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  stroke-width="2"
                  d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-2.5L13.732 4c-.77-.833-1.964-.833-2.732 0L3.732 16.5c-.77.833.192 2.5 1.732 2.5z"
                />
              </svg>
            </div>
            <h3 class="text-lg font-semibold text-gray-800 mb-2">警告</h3>
            <p class="text-gray-600 text-sm">卸载将删除以下内容：</p>
          </div>

          <ul class="text-sm text-gray-600 space-y-2 mb-6">
            <li class="flex items-center">
              <svg
                class="w-4 h-4 text-red-500 mr-2"
                fill="currentColor"
                viewBox="0 0 20 20"
              >
                <path
                  fill-rule="evenodd"
                  d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z"
                  clip-rule="evenodd"
                />
              </svg>
              程序文件和可执行文件
            </li>
            <li class="flex items-center">
              <svg
                class="w-4 h-4 text-red-500 mr-2"
                fill="currentColor"
                viewBox="0 0 20 20"
              >
                <path
                  fill-rule="evenodd"
                  d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z"
                  clip-rule="evenodd"
                />
              </svg>
              配置文件和用户数据
            </li>
            <li class="flex items-center">
              <svg
                class="w-4 h-4 text-red-500 mr-2"
                fill="currentColor"
                viewBox="0 0 20 20"
              >
                <path
                  fill-rule="evenodd"
                  d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z"
                  clip-rule="evenodd"
                />
              </svg>
              桌面和开始菜单快捷方式
            </li>
            <li class="flex items-center">
              <svg
                class="w-4 h-4 text-red-500 mr-2"
                fill="currentColor"
                viewBox="0 0 20 20"
              >
                <path
                  fill-rule="evenodd"
                  d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z"
                  clip-rule="evenodd"
                />
              </svg>
              环境变量设置
            </li>
          </ul>

          <div class="flex space-x-3">
            <button
              @click="cancelUninstall"
              class="flex-1 px-4 py-2 border border-gray-300 rounded-lg text-gray-700 hover:bg-gray-50 transition-colors"
            >
              取消
            </button>
            <button
              @click="startUninstall"
              class="flex-1 px-4 py-2 bg-red-600 text-white rounded-lg hover:bg-red-700 transition-colors"
            >
              确认卸载
            </button>
          </div>
        </div>
      </div>

      <!-- 卸载进度 -->
      <div v-if="isUninstalling" class="max-w-md mx-auto">
        <div class="bg-white rounded-lg shadow-sm border p-6">
          <div class="text-center mb-6">
            <div
              class="w-12 h-12 mx-auto mb-3 bg-red-100 rounded-full flex items-center justify-center"
            >
              <svg
                class="w-6 h-6 text-red-600 animate-spin"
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
                />
                <path
                  class="opacity-75"
                  fill="currentColor"
                  d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
                />
              </svg>
            </div>
            <h3 class="text-lg font-semibold text-gray-800 mb-2">正在卸载</h3>
            <p class="text-gray-600 text-sm">{{ currentMessage }}</p>
          </div>

          <div class="mb-4">
            <div class="flex justify-between text-sm text-gray-600 mb-1">
              <span>进度</span>
              <span>{{ progress }}%</span>
            </div>
            <div class="w-full bg-gray-200 rounded-full h-2">
              <div
                class="bg-red-600 h-2 rounded-full transition-all duration-300"
                :style="{ width: progress + '%' }"
              ></div>
            </div>
          </div>

          <div class="text-xs text-gray-500 space-y-1">
            <div
              v-for="step in steps"
              :key="step.name"
              class="flex items-center justify-between"
            >
              <span>{{ step.label }}</span>
              <span v-if="step.status === 'completed'" class="text-green-600"
                >✓</span
              >
              <span v-else-if="step.status === 'current'" class="text-red-600"
                >●</span
              >
              <span v-else class="text-gray-400">○</span>
            </div>
          </div>
        </div>
      </div>

      <!-- 卸载完成 -->
      <div v-if="isCompleted" class="max-w-md mx-auto">
        <div
          class="bg-white rounded-lg shadow-sm border border-green-200 p-6 text-center"
        >
          <div
            class="w-12 h-12 mx-auto mb-3 bg-green-100 rounded-full flex items-center justify-center"
          >
            <svg
              class="w-6 h-6 text-green-600"
              fill="none"
              stroke="currentColor"
              viewBox="0 0 24 24"
            >
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                stroke-width="2"
                d="M5 13l4 4L19 7"
              />
            </svg>
          </div>
          <h3 class="text-lg font-semibold text-gray-800 mb-2">卸载完成</h3>
          <p class="text-gray-600 text-sm mb-6">
            CFMail 已成功从您的计算机中移除。
          </p>
          <button
            @click="closeUninstaller"
            class="px-6 py-2 bg-green-600 text-white rounded-lg hover:bg-green-700 transition-colors"
          >
            关闭
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/tauri";
import { listen } from "@tauri-apps/api/event";
import { appWindow } from "@tauri-apps/api/window";

export default {
  name: "Uninstall",
  setup() {
    const isUninstalling = ref(false);
    const isCompleted = ref(false);
    const progress = ref(0);
    const currentMessage = ref("");

    const steps = ref([
      { name: "preparing", label: "准备卸载", status: "pending" },
      { name: "removing_files", label: "删除程序文件", status: "pending" },
      { name: "removing_shortcuts", label: "删除快捷方式", status: "pending" },
      { name: "removing_path", label: "清理环境变量", status: "pending" },
      { name: "removing_config", label: "删除配置文件", status: "pending" },
      { name: "removing_registry", label: "清理注册表", status: "pending" },
      { name: "completed", label: "完成", status: "pending" },
    ]);

    const startUninstall = async () => {
      isUninstalling.value = true;

      try {
        await invoke("uninstall_cfmail");
      } catch (error) {
        console.error("卸载失败:", error);
        // 这里可以显示错误信息
      }
    };

    const cancelUninstall = async () => {
      await appWindow.close();
    };

    const closeUninstaller = async () => {
      await appWindow.close();
    };

    // 监听卸载进度
    onMounted(async () => {
      await listen("uninstall-progress", (event) => {
        const data = event.payload;
        progress.value = data.progress;
        currentMessage.value = data.message;

        // 更新步骤状态
        const currentStepIndex = steps.value.findIndex(
          (step) => step.name === data.step
        );
        if (currentStepIndex !== -1) {
          // 标记当前步骤为进行中
          steps.value[currentStepIndex].status = "current";

          // 标记之前的步骤为完成
          for (let i = 0; i < currentStepIndex; i++) {
            steps.value[i].status = "completed";
          }

          // 如果是最后一步，标记为完成
          if (data.step === "completed") {
            steps.value[currentStepIndex].status = "completed";
            isUninstalling.value = false;
            isCompleted.value = true;
          }
        }
      });

      // 监听强制停止卸载事件
      await listen("force-stop-uninstallation", () => {
        isUninstalling.value = false;
        currentMessage.value = "卸载已被用户取消";
        progress.value = 0;

        // 重置所有步骤状态
        steps.value.forEach((step) => {
          step.status = "pending";
        });

        console.log("卸载被强制停止");
      });
    });

    return {
      isUninstalling,
      isCompleted,
      progress,
      currentMessage,
      steps,
      startUninstall,
      cancelUninstall,
      closeUninstaller,
    };
  },
};
</script>
