<template>
  <div class="flex flex-col h-full">
    <!-- 标题 -->
    <div class="mb-3">
      <h2 class="text-xl font-bold text-gray-800 mb-2">
        {{ $t("installPath.title") }}
      </h2>
      <p class="text-gray-600 text-sm">{{ $t("installPath.subtitle") }}</p>
    </div>

    <!-- 安装路径 -->
    <div class="form-group">
      <label class="form-label">{{ $t("installPath.directory") }}</label>
      <div class="flex space-x-2">
        <input
          type="text"
          class="form-input flex-1"
          v-model="installPath"
          :placeholder="$t('installPath.placeholder')"
        />
        <button @click="browseFolder" class="btn btn-secondary px-4">
          {{ $t("installPath.browse") }}
        </button>
      </div>
    </div>

    <!-- 磁盘空间信息 -->
    <div class="bg-blue-50 rounded-lg px-4 py-2 mb-4 text-sm">
      <div class="flex items-center justify-between">
        <span class="text-gray-700">{{ $t("installPath.requiredSpace") }}</span>
        <span class="font-medium">{{ $t("installPath.aboutSize") }}</span>
      </div>
      <div class="flex items-center justify-between mt-1" v-if="diskSpace">
        <span class="text-gray-700">{{
          $t("installPath.availableSpace")
        }}</span>
        <span class="font-medium">{{ formatBytes(diskSpace.free) }}</span>
      </div>
    </div>

    <!-- 安装选项 -->
    <div class="space-y-3">
      <h3 class="text-lg font-semibold text-gray-800">
        {{ $t("installPath.options.title") }}
      </h3>

      <label class="checkbox-group cursor-pointer">
        <input
          type="checkbox"
          class="checkbox"
          v-model="createDesktopShortcut"
        />
        <span class="text-sm text-gray-700">{{
          $t("installPath.options.desktop")
        }}</span>
      </label>

      <label class="checkbox-group cursor-pointer">
        <input
          type="checkbox"
          class="checkbox"
          v-model="createStartMenuShortcut"
        />
        <span class="text-sm text-gray-700">{{
          $t("installPath.options.startMenu")
        }}</span>
      </label>

      <label class="checkbox-group cursor-pointer">
        <input type="checkbox" class="checkbox" v-model="addToPath" />
        <span class="text-sm text-gray-700">{{
          $t("installPath.options.addPath")
        }}</span>
      </label>
    </div>

    <!-- 警告信息 -->
    <div
      v-if="!isValidPath"
      class="mt-4 p-3 bg-red-50 border border-red-200 rounded-lg"
    >
      <div class="flex items-center">
        <svg
          class="w-5 h-5 text-red-500 mr-2"
          fill="none"
          stroke="currentColor"
          viewBox="0 0 24 24"
        >
          <path
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-width="2"
            d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-2.5L13.732 4c-.77-.833-1.964-.833-2.732 0L3.732 16.5c-.77.833.192 2.5 1.732 2.5z"
          ></path>
        </svg>
        <span class="text-sm text-red-700">
          {{ $t("installPath.invalidPath") }}
        </span>
      </div>
    </div>
  </div>
</template>

<script>
import { ref, onMounted, watch } from "vue";
import { invoke } from "@tauri-apps/api/tauri";
import { open } from "@tauri-apps/api/dialog";
import { useI18n } from "vue-i18n";

export default {
  name: "InstallPath",
  setup() {
    const { t } = useI18n();
    const installPath = ref("");
    const createDesktopShortcut = ref(true);
    const createStartMenuShortcut = ref(true);
    const addToPath = ref(true);
    const diskSpace = ref(null);
    const isValidPath = ref(true);

    // 格式化字节数
    const formatBytes = (bytes) => {
      if (bytes === 0) return "0 Bytes";
      const k = 1024;
      const sizes = ["Bytes", "KB", "MB", "GB"];
      const i = Math.floor(Math.log(bytes) / Math.log(k));
      return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + " " + sizes[i];
    };

    // 浏览文件夹
    const browseFolder = async () => {
      try {
        const selected = await open({
          directory: true,
          multiple: false,
          title: t("installPath.selectDirectory"),
        });

        if (selected) {
          installPath.value = selected;
        }
      } catch (error) {
        console.error("Failed to select folder:", error);
      }
    };

    // 验证安装路径
    const validatePath = async (path) => {
      if (!path) {
        isValidPath.value = false;
        return;
      }

      try {
        const valid = await invoke("validate_install_path", { path });
        isValidPath.value = valid;

        if (valid) {
          // 获取磁盘空间信息
          try {
            const space = await invoke("get_disk_space", { path });
            diskSpace.value = {
              free: space[0],
              total: space[1],
            };
          } catch (error) {
            console.warn("Failed to get disk space:", error);
          }
        }
      } catch (error) {
        console.error("Failed to validate path:", error);
        isValidPath.value = false;
      }
    };

    // 监听路径变化
    watch(installPath, (newPath) => {
      validatePath(newPath);

      // 更新全局配置
      if (window.installerApp) {
        window.installerApp.installConfig.value.install_path = newPath;
        window.installerApp.installConfig.value.createDesktopShortcut =
          createDesktopShortcut.value;
        window.installerApp.installConfig.value.createStartMenuShortcut =
          createStartMenuShortcut.value;
        window.installerApp.installConfig.value.addToPath = addToPath.value;
      }
    });

    // 监听选项变化
    watch([createDesktopShortcut, createStartMenuShortcut, addToPath], () => {
      if (window.installerApp) {
        window.installerApp.installConfig.value.createDesktopShortcut =
          createDesktopShortcut.value;
        window.installerApp.installConfig.value.createStartMenuShortcut =
          createStartMenuShortcut.value;
        window.installerApp.installConfig.value.addToPath = addToPath.value;
      }
    });

    // 初始化
    onMounted(async () => {
      try {
        const scope =
          window.installerApp?.installConfig?.value?.install_scope || "user";
        const defaultPath = await invoke("get_default_install_path", { scope });
        installPath.value = defaultPath;
      } catch (error) {
        console.error("Failed to get default install path:", error);
        installPath.value = "C:\\Users\\%USERNAME%\\AppData\\Local\\CFMail";
      }
    });

    return {
      installPath,
      createDesktopShortcut,
      createStartMenuShortcut,
      addToPath,
      diskSpace,
      isValidPath,
      formatBytes,
      browseFolder,
    };
  },
};
</script>
