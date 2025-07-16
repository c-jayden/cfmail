<template>
  <div class="flex flex-col h-full">
    <!-- 标题 -->
    <div class="mb-4">
      <h2 class="text-xl font-bold text-gray-800">
        {{ $t("scope.title") }}
      </h2>
      <p class="text-gray-600 text-sm">{{ $t("scope.subtitle") }}</p>
    </div>

    <!-- 安装范围选项 - 左右布局 -->
    <div class="flex-1 flex flex-col gap-4">
      <div class="flex gap-3">
        <!-- 当前用户安装 -->
        <div
          @click="selectScope('user')"
          class="scope-option flex-1 relative"
          :class="{ selected: selectedScope === 'user' }"
        >
          <span
            class="absolute top-2 right-2 px-2 py-1 bg-green-100 text-green-800 text-xs rounded-full whitespace-nowrap"
          >
            {{ $t("common.recommended") }}
          </span>
          <div class="flex items-center gap-2">
            <div class="radio-indicator">
              <div class="radio-dot" v-if="selectedScope === 'user'"></div>
            </div>
            <div
              class="w-12 h-12 bg-green-100 rounded-full flex items-center justify-center text-2xl"
            >
              👤
            </div>
            <div>
              <h3 class="text-sm font-semibold text-gray-800 mb-1">
                {{ $t("scope.user.title") }}
              </h3>
              <p class="text-sm text-gray-600">
                {{ $t("scope.user.description") }}
              </p>
            </div>
          </div>
        </div>

        <!-- 所有用户安装 -->
        <div
          @click="selectScope('system')"
          class="scope-option flex-1"
          :class="{ selected: selectedScope === 'system' }"
        >
          <div class="flex items-center gap-2">
            <div class="radio-indicator">
              <div class="radio-dot" v-if="selectedScope === 'system'"></div>
            </div>
            <div
              class="w-12 h-12 bg-orange-100 rounded-full flex items-center justify-center text-2xl"
            >
              🏢
            </div>
            <div class="flex-1">
              <div class="flex gap-1 items-center">
                <h3 class="text-sm font-semibold text-gray-800">
                  {{ $t("scope.system.title") }}
                </h3>
                <!-- Windows UAC 盾牌图标 -->
                <img
                  src="/microsoft-admin.png"
                  alt="需要管理员权限"
                  class="w-4 h-4"
                />
              </div>
              <p class="text-sm text-gray-600 mt-1">
                {{ $t("scope.system.description") }}
              </p>
            </div>
          </div>
        </div>
      </div>

      <!-- 预览路径 -->
      <div class="p-3 bg-gray-50 rounded-lg">
        <div class="text-sm text-gray-600 mb-1">
          {{ $t("scope.pathPreview") }}：
        </div>
        <div
          class="text-sm font-mono text-gray-800 bg-white px-2 py-1 rounded border"
        >
          {{ previewPath }}
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import { ref, computed, onMounted } from "vue";
import { homeDir } from "@tauri-apps/api/path";

export default {
  name: "InstallScope",
  setup() {
    const selectedScope = ref("user"); // 默认用户安装
    const userName = ref("User");

    const previewPath = computed(() => {
      if (selectedScope.value === "user") {
        return `C:\\Users\\${userName.value}\\AppData\\Local\\CFMail`;
      } else {
        return "C:\\Program Files\\CFMail";
      }
    });

    // 获取当前用户名
    const getCurrentUser = async () => {
      try {
        // 使用Tauri API获取用户主目录
        const homePath = await homeDir();
        // 从路径中提取用户名 (C:\Users\username\ -> username)
        const pathParts = homePath.split(/[\\\/]/);
        const userIndex = pathParts.findIndex(
          (part) => part.toLowerCase() === "users"
        );
        if (userIndex !== -1 && userIndex + 1 < pathParts.length) {
          userName.value = pathParts[userIndex + 1];
        } else {
          userName.value = "User";
        }
      } catch (error) {
        console.log("无法获取用户名，使用默认值:", error);
        userName.value = "User";
      }
    };

    // 选择安装范围
    const selectScope = (scope) => {
      selectedScope.value = scope;

      // 更新全局配置
      if (window.installerApp) {
        window.installerApp.installConfig.value.install_scope = scope;
      }
    };

    onMounted(() => {
      // 获取用户名
      getCurrentUser();

      // 初始化全局配置
      if (window.installerApp) {
        window.installerApp.installConfig.value.install_scope =
          selectedScope.value;
      }
    });

    return {
      selectedScope,
      previewPath,
      selectScope,
    };
  },
};
</script>

<style scoped>
.scope-option {
  border: 2px solid #e5e7eb;
  border-radius: 0.5rem;
  padding: 1rem;
  cursor: pointer;
  transition: all 0.2s;
}

.scope-option:hover {
  border-color: #93c5fd;
  box-shadow: 0 4px 6px -1px rgba(0, 0, 0, 0.1);
}

.scope-option.selected {
  border-color: #3b82f6;
  background-color: #eff6ff;
}

.radio-indicator {
  width: 1.25rem;
  height: 1.25rem;
  border: 2px solid #d1d5db;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
}

.scope-option.selected .radio-indicator {
  border-color: #3b82f6;
  background-color: #3b82f6;
}

.radio-dot {
  width: 0.75rem;
  height: 0.75rem;
  background-color: white;
  border-radius: 50%;
}
</style>
