<template>
  <div class="installer-window">
    <div class="installer-card">
      <!-- 头部 -->
      <div class="installer-header drag-region" data-tauri-drag-region>
        <!-- 窗口控制按钮 -->
        <div class="window-controls" data-tauri-drag-region="false">
          <button
            @click.stop="minimizeWindow"
            class="window-control-btn"
            title="最小化"
            data-tauri-drag-region="false"
          >
            <svg width="12" height="12" viewBox="0 0 12 12" fill="none">
              <path
                d="M2 6h8"
                stroke="currentColor"
                stroke-width="1.5"
                stroke-linecap="round"
              />
            </svg>
          </button>
          <button
            @click.stop="showCloseConfirm"
            class="window-control-btn close-btn"
            title="关闭"
            data-tauri-drag-region="false"
          >
            <svg width="12" height="12" viewBox="0 0 12 12" fill="none">
              <path
                d="M3 3l6 6M9 3l-6 6"
                stroke="currentColor"
                stroke-width="1.5"
                stroke-linecap="round"
              />
            </svg>
          </button>
        </div>

        <div class="header-content" data-tauri-drag-region>
          <h1 class="text-xl font-bold" data-tauri-drag-region>
            {{ $t("header.title") }}
          </h1>
          <p class="text-blue-100 mt-1 text-sm" data-tauri-drag-region>
            {{ $t("header.subtitle") }}
          </p>
        </div>
      </div>

      <!-- 内容区域 -->
      <div class="installer-content">
        <router-view v-slot="{ Component }">
          <transition name="fade" mode="out-in">
            <component :is="Component" />
          </transition>
        </router-view>
      </div>

      <!-- 底部导航 -->
      <div class="installer-footer" v-if="showNavigation">
        <div class="flex space-x-2">
          <button
            v-if="canGoBack"
            @click="goBack"
            class="btn btn-secondary"
            :disabled="isInstalling"
          >
            {{ $t("common.back") }}
          </button>
        </div>

        <div class="flex space-x-2">
          <button
            v-if="canCancel"
            @click="cancel"
            class="btn btn-secondary"
            :disabled="isInstalling"
          >
            {{ $t("common.cancel") }}
          </button>
          <button
            v-if="canGoNext"
            @click="goNext"
            class="btn btn-primary"
            :disabled="!canProceed || isInstalling"
          >
            {{ nextButtonText }}
          </button>
        </div>
      </div>

      <!-- 关闭确认对话框 -->
      <div v-if="showCloseDialog" class="dialog-overlay">
        <div class="dialog-content" @click.stop>
          <div class="dialog-header">
            <h3>{{ $t("dialog.exitConfirm.title") }}</h3>
          </div>
          <div class="dialog-body">
            <p>{{ $t("dialog.exitConfirm.message") }}</p>
          </div>
          <div class="dialog-footer">
            <button @click="hideCloseConfirm" class="btn btn-secondary">
              {{ $t("dialog.exitConfirm.cancel") }}
            </button>
            <button @click="closeWindow" class="btn btn-danger">
              {{ $t("dialog.exitConfirm.exit") }}
            </button>
          </div>
        </div>
      </div>

      <!-- 取消安装确认对话框 -->
      <div v-if="showCancelDialog" class="dialog-overlay">
        <div class="dialog-content" @click.stop>
          <div class="dialog-header">
            <h3>{{ $t("dialog.cancelConfirm.title") }}</h3>
          </div>
          <div class="dialog-body">
            <p>{{ $t("dialog.cancelConfirm.message") }}</p>
          </div>
          <div class="dialog-footer">
            <button @click="hideCancelConfirm" class="btn btn-secondary">
              {{ $t("dialog.cancelConfirm.cancel") }}
            </button>
            <button @click="confirmCancel" class="btn btn-danger">
              {{ $t("dialog.cancelConfirm.confirm") }}
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import { ref, computed, onMounted, watch } from "vue";
import { useRouter, useRoute } from "vue-router";
import { useI18n } from "vue-i18n";
import { appWindow } from "@tauri-apps/api/window";
import { invoke } from "@tauri-apps/api/tauri";
import { exit } from "@tauri-apps/api/process";

export default {
  name: "App",
  setup() {
    const router = useRouter();
    const route = useRoute();
    const { locale, t } = useI18n();

    const isInstalling = ref(false);
    const showCloseDialog = ref(false);
    const installConfig = ref({
      language: "zh",
      install_scope: "user",
      install_path: "",
      createDesktopShortcut: true,
      createStartMenuShortcut: true,
      addToPath: true,
      licenseAgreed: false,
    });

    // 监听语言变化
    watch(
      () => installConfig.value.language,
      (newLang) => {
        locale.value = newLang;
      },
      { immediate: true }
    );

    // 计算属性
    const showNavigation = computed(() => {
      return !["installing", "complete"].includes(route.name);
    });

    const canGoBack = computed(() => {
      return !["language"].includes(route.name);
    });

    const canCancel = computed(() => {
      return !["complete"].includes(route.name);
    });

    const canGoNext = computed(() => {
      return !["complete"].includes(route.name);
    });

    const canProceed = computed(() => {
      switch (route.name) {
        case "language":
          return installConfig.value.language.length > 0;
        case "welcome":
          return true;
        case "license":
          return installConfig.value.licenseAgreed === true;
        case "install-path":
          // 检查路径是否有效且有写入权限
          return (
            installConfig.value.install_path.length > 0 &&
            installConfig.value.isValidPath !== false &&
            installConfig.value.hasWritePermission !== false
          );
        default:
          return true;
      }
    });

    const nextButtonText = computed(() => {
      switch (route.name) {
        case "language":
          return t("common.next");
        case "welcome":
          return t("common.next");
        case "license":
          return t("common.agree");
        case "install-path":
          return t("common.install");
        default:
          return t("common.next");
      }
    });

    // 方法
    const goBack = () => {
      switch (route.name) {
        case "welcome":
          router.push("/");
          break;
        case "license":
          router.push("/welcome");
          break;
        case "install-path":
          router.push("/license");
          break;
      }
    };

    const goNext = () => {
      switch (route.name) {
        case "language":
          router.push("/welcome");
          break;
        case "welcome":
          router.push("/license");
          break;
        case "license":
          router.push("/install-path");
          break;
        case "install-path":
          startInstallation();
          break;
      }
    };

    const showCancelDialog = ref(false);

    const cancel = () => {
      // 如果正在安装，阻止取消操作
      if (isInstalling.value) {
        console.log("安装进行中，阻止取消操作");
        return;
      }
      showCancelDialog.value = true;
    };

    const hideCancelConfirm = () => {
      showCancelDialog.value = false;
    };

    const confirmCancel = async () => {
      showCancelDialog.value = false;
      await appWindow.close();
    };

    const minimizeWindow = async () => {
      console.log("Minimize button clicked");
      try {
        await appWindow.minimize();
        console.log("Window minimized successfully");
      } catch (error) {
        console.error("Failed to minimize window:", error);
      }
    };

    const showCloseConfirm = () => {
      showCloseDialog.value = true;
    };

    const hideCloseConfirm = () => {
      showCloseDialog.value = false;
    };

    const closeWindow = async () => {
      console.log("Close button clicked");

      // 如果正在安装，阻止关闭
      if (isInstalling.value) {
        console.log("安装进行中，阻止关闭操作");
        return;
      }

      try {
        await appWindow.close();
      } catch (error) {
        console.error("Failed to close window:", error);
      }
    };

    const startInstallation = async () => {
      // 检查安装目录是否为空
      const installPath = installConfig.value.install_path;
      if (installPath) {
        try {
          const isEmpty = await invoke("is_directory_empty", {
            path: installPath,
          });
          if (!isEmpty) {
            // 目录不为空，显示确认对话框
            const confirmed = await showDirectoryNotEmptyDialog();
            if (!confirmed) {
              return; // 用户取消安装
            }
          }
        } catch (error) {
          console.warn("Failed to check directory:", error);
          // 检查失败时继续安装
        }
      }

      isInstalling.value = true;
      router.push("/installing");
    };

    // 显示目录非空确认对话框
    const showDirectoryNotEmptyDialog = () => {
      return new Promise((resolve) => {
        const result = confirm(
          "安装目录不为空，继续安装可能会覆盖现有文件。\n\n是否继续安装？"
        );
        resolve(result);
      });
    };

    // 提供给子组件的方法和数据
    const provide = {
      installConfig,
      isInstalling,
      router,
      goToComplete: () => {
        isInstalling.value = false;
        router.push("/complete");
      },
      exitApp: async () => {
        console.log("退出安装程序");
        try {
          await exit(0);
        } catch (error) {
          console.error("退出程序失败:", error);
          // 备用方案
          if (window.close) {
            window.close();
          }
        }
      },
    };

    // 自动检测安装范围
    const detectInstallScope = async () => {
      try {
        const isAdmin = await invoke("check_admin_privileges");
        installConfig.value.install_scope = isAdmin ? "system" : "user";
        console.log(
          `检测到${isAdmin ? "管理员" : "普通用户"}权限，自动选择${
            installConfig.value.install_scope
          }安装`
        );
      } catch (error) {
        console.error("检测管理员权限失败:", error);
        // 默认使用用户安装
        installConfig.value.install_scope = "user";
      }
    };

    // 全局提供数据
    onMounted(async () => {
      // 自动检测安装范围
      await detectInstallScope();

      // 将数据挂载到全局，供子组件使用
      window.installerApp = provide;
    });

    return {
      showNavigation,
      canGoBack,
      canCancel,
      canGoNext,
      canProceed,
      nextButtonText,
      isInstalling,
      showCloseDialog,
      showCancelDialog,
      goBack,
      goNext,
      cancel,
      minimizeWindow,
      closeWindow,
      showCloseConfirm,
      hideCloseConfirm,
      hideCancelConfirm,
      confirmCancel,
      t,
    };
  },
};
</script>
