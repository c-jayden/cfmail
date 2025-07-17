<template>
  <div class="flex flex-col h-full">
    <!-- 标题 -->
    <div class="mb-3">
      <h2 class="text-xl font-bold text-gray-800 mb-1">
        {{ $t("installPath.title") }}
      </h2>
      <p class="text-gray-600 text-sm">{{ $t("installPath.subtitle") }}</p>
    </div>

    <!-- 安装路径 -->
    <div class="form-group mb-4">
      <label class="form-label">{{ $t("installPath.directory") }}</label>
      <div class="flex space-x-2">
        <input
          type="text"
          class="form-input flex-1"
          v-model="installPath"
          :placeholder="$t('installPath.placeholder')"
          @blur="handlePathBlur"
        />
        <button @click="browseFolder" class="btn btn-secondary px-4">
          {{ $t("installPath.browse") }}
        </button>
      </div>
    </div>

    <!-- 警告信息 -->
    <div
      v-if="!isValidPath || !hasWritePermission"
      class="mb-4 p-3 bg-red-50 border border-red-200 rounded-lg"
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
          <span v-if="!isValidPath">{{ $t("installPath.invalidPath") }}</span>
          <span v-else-if="!hasWritePermission"
            >路径无写入权限，可能需要管理员权限</span
          >
        </span>
      </div>
    </div>

    <!-- 磁盘空间信息 - 移到最下面 -->
    <div class="mt-auto">
      <div class="bg-gray-50 rounded-lg px-4 py-3 text-sm">
        <div class="flex items-center justify-between">
          <span class="text-gray-700">{{
            $t("installPath.requiredSpace")
          }}</span>
          <span class="font-medium">{{ $t("installPath.aboutSize") }}</span>
        </div>
        <div class="flex items-center justify-between mt-1">
          <span class="text-gray-700">{{
            $t("installPath.availableSpace")
          }}</span>
          <span class="font-medium">{{
            diskSpace ? formatBytes(diskSpace.free) : "-"
          }}</span>
        </div>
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
    const addToPath = ref(true); // 始终为true，命令行工具必需
    const diskSpace = ref(null);
    const isValidPath = ref(true);
    const hasWritePermission = ref(true);

    // 格式化字节数
    const formatBytes = (bytes) => {
      if (bytes === 0) return "0 Bytes";
      const k = 1024;
      const sizes = ["Bytes", "KB", "MB", "GB"];
      const i = Math.floor(Math.log(bytes) / Math.log(k));
      return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + " " + sizes[i];
    };

    // 处理安装路径，始终拼接 CFMail 目录
    const processInstallPath = (selectedPath) => {
      const separator = selectedPath.includes("/") ? "/" : "\\";
      const newPath = selectedPath.endsWith(separator)
        ? selectedPath + "CFMail"
        : selectedPath + separator + "CFMail";
      return newPath;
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
          const processedPath = processInstallPath(selected);
          installPath.value = processedPath;
        }
      } catch (error) {
        console.error("Failed to select folder:", error);
      }
    };

    // 处理输入框失去焦点
    const handlePathBlur = async () => {
      if (installPath.value) {
        // 重新验证路径并获取磁盘空间
        await validatePath(installPath.value);
      }
    };

    // 验证安装路径
    const validatePath = async (path) => {
      if (!path) {
        isValidPath.value = false;
        hasWritePermission.value = false;
        diskSpace.value = null;
        return;
      }

      try {
        // 检查路径有效性
        const valid = await invoke("validate_install_path", { path });
        isValidPath.value = valid;

        // 检查写入权限
        try {
          const permission = await invoke("check_write_permission", { path });
          hasWritePermission.value = permission;
        } catch (error) {
          console.warn("Failed to check write permission:", error);
          hasWritePermission.value = false;
        }

        // 获取磁盘空间信息（无论路径是否存在都尝试获取）
        try {
          const space = await invoke("get_disk_space", { path });
          diskSpace.value = {
            free: space[0],
            total: space[1],
          };
        } catch (error) {
          console.warn("Failed to get disk space:", error);
          // 如果获取失败，设置为 null，前端显示 "-"
          diskSpace.value = null;
        }
      } catch (error) {
        console.error("Failed to validate path:", error);
        isValidPath.value = false;
        hasWritePermission.value = false;
        diskSpace.value = null;
      }
    };

    // 监听路径变化
    watch(installPath, (newPath) => {
      validatePath(newPath);

      // 更新全局配置
      if (window.installerApp) {
        window.installerApp.installConfig.value.install_path = newPath;
        window.installerApp.installConfig.value.addToPath = addToPath.value;
      }
    });

    // 监听验证状态变化
    watch([isValidPath, hasWritePermission], ([valid, permission]) => {
      if (window.installerApp) {
        window.installerApp.installConfig.value.isValidPath = valid;
        window.installerApp.installConfig.value.hasWritePermission = permission;
      }
    });

    // 监听选项变化
    watch([addToPath], () => {
      if (window.installerApp) {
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
      addToPath,
      diskSpace,
      isValidPath,
      hasWritePermission,
      formatBytes,
      browseFolder,
      handlePathBlur,
    };
  },
};
</script>
