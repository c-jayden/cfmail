<template>
  <div class="installer-window">
    <div class="installer-card">
      <!-- 头部 -->
      <div class="installer-header drag-region" data-tauri-drag-region>
        <!-- 语言选择下拉菜单 -->
        <div
          class="absolute top-4 right-24 z-10"
          data-tauri-drag-region="false"
        >
          <LanguageDropdown />
        </div>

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
            {{ isUninstallMode ? "CFMail 卸载程序" : $t("header.title") }}
          </h1>
          <p class="text-blue-100 mt-1 text-sm" data-tauri-drag-region>
            {{
              isUninstallMode
                ? "安全地从您的计算机中移除 CFMail"
                : $t("header.subtitle")
            }}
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
      <ConfirmDialog
        :visible="store.showCloseDialog"
        type="warning"
        :title="$t('dialog.exitConfirm.title')"
        :message="$t('dialog.exitConfirm.message')"
        :confirm-text="$t('dialog.exitConfirm.exit')"
        :cancel-text="$t('dialog.exitConfirm.cancel')"
        @confirm="closeWindow"
        @cancel="hideCloseConfirm"
      />

      <!-- 取消安装确认对话框 -->
      <ConfirmDialog
        :visible="store.showCancelDialog"
        type="warning"
        :title="$t('dialog.cancelConfirm.title')"
        :message="$t('dialog.cancelConfirm.message')"
        :confirm-text="$t('dialog.cancelConfirm.confirm')"
        :cancel-text="$t('dialog.cancelConfirm.cancel')"
        @confirm="confirmCancel"
        @cancel="hideCancelConfirm"
      />

      <!-- 强制关闭确认对话框 -->
      <ConfirmDialog
        :visible="showForceCloseDialog"
        type="danger"
        :title="$t('dialog.forceClose.title')"
        :message="forceCloseMessage"
        :confirm-text="$t('dialog.forceClose.confirm')"
        :cancel-text="$t('dialog.forceClose.cancel')"
        @confirm="handleForceClose"
        @cancel="cancelForceClose"
      />

      <!-- 目录非空确认对话框 -->
      <ConfirmDialog
        :visible="showDirectoryNotEmptyConfirm"
        type="warning"
        :title="$t('dialog.directoryNotEmpty.title')"
        :message="$t('dialog.directoryNotEmpty.message')"
        :confirm-text="$t('dialog.directoryNotEmpty.confirm')"
        :cancel-text="$t('dialog.directoryNotEmpty.cancel')"
        @confirm="handleDirectoryNotEmptyConfirm"
        @cancel="handleDirectoryNotEmptyCancel"
      />
    </div>
  </div>
</template>

<script>
import { ref, computed, onMounted, watch } from "vue";
import { useRouter, useRoute } from "vue-router";
import { useI18n } from "vue-i18n";
import { appWindow } from "@tauri-apps/api/window";
import { exit } from "@tauri-apps/api/process";
import { invoke } from "@tauri-apps/api/tauri";
import { listen } from "@tauri-apps/api/event";
import { useInstallerStore } from "./stores/installer.js";
import LanguageDropdown from "./components/LanguageDropdown.vue";
import ConfirmDialog from "./components/ConfirmDialog.vue";

export default {
  name: "App",
  components: {
    LanguageDropdown,
    ConfirmDialog,
  },
  setup() {
    const router = useRouter();
    const route = useRoute();
    const { locale, t } = useI18n();
    const store = useInstallerStore();

    // 关闭确认对话框状态
    const showForceCloseDialog = ref(false);
    const forceCloseType = ref("");
    const forceCloseMessage = ref("");

    // 目录非空确认对话框状态
    const showDirectoryNotEmptyConfirm = ref(false);
    const directoryNotEmptyResolver = ref(null);

    // 监听语言变化
    watch(
      () => store.installConfig.language,
      (newLang) => {
        locale.value = newLang;
      },
      { immediate: true }
    );

    // 计算属性
    const isUninstallMode = computed(() => {
      return route.name === "uninstall";
    });

    const showNavigation = computed(() => {
      return !["installing", "complete", "uninstall"].includes(route.name);
    });

    // 计算当前流程的第一个页面
    const firstPage = computed(() => {
      // 如果是首次安装，第一个页面是语言选择
      // 如果不是首次安装，第一个页面是欢迎页
      return store.isFirstTimeInstall ? "language" : "welcome";
    });

    const canGoBack = computed(() => {
      // 当前页面不是第一个页面时才显示上一步按钮
      return route.name !== firstPage.value;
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
          return store.installConfig.language.length > 0;
        case "welcome":
          return true;
        case "license":
          return store.installConfig.licenseAgreed === true;
        case "install-path":
          // 检查路径是否有效且有写入权限
          return (
            store.installConfig.install_path.length > 0 &&
            store.installConfig.isValidPath !== false &&
            store.installConfig.hasWritePermission !== false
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
          // 只有首次安装时才能从welcome回到语言选择页
          if (store.isFirstTimeInstall) {
            router.push("/");
          }
          break;
        case "license":
          router.push("/welcome");
          break;
        case "install-path":
          // 返回许可协议页面时重置许可协议状态
          store.agreeLicense(false);
          // 重新生成安装路径
          store.getDefaultInstallPath();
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

    const cancel = () => {
      // 如果正在安装，阻止取消操作
      if (store.isInstalling) {
        console.log("安装进行中，阻止取消操作");
        return;
      }
      store.showCancelDialog = true;
    };

    const hideCancelConfirm = () => {
      store.showCancelDialog = false;
    };

    const confirmCancel = async () => {
      store.showCancelDialog = false;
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
      store.showCloseDialog = true;
    };

    const hideCloseConfirm = () => {
      store.showCloseDialog = false;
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
      const installPath = store.installConfig.install_path;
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

      store.startInstalling();
      router.push("/installing");
    };

    // 显示目录非空确认对话框
    const showDirectoryNotEmptyDialog = () => {
      return new Promise((resolve) => {
        directoryNotEmptyResolver.value = resolve;
        showDirectoryNotEmptyConfirm.value = true;
      });
    };

    // 处理目录非空确认
    const handleDirectoryNotEmptyConfirm = () => {
      showDirectoryNotEmptyConfirm.value = false;
      if (directoryNotEmptyResolver.value) {
        directoryNotEmptyResolver.value(true);
        directoryNotEmptyResolver.value = null;
      }
    };

    // 处理目录非空取消
    const handleDirectoryNotEmptyCancel = () => {
      showDirectoryNotEmptyConfirm.value = false;
      if (directoryNotEmptyResolver.value) {
        directoryNotEmptyResolver.value(false);
        directoryNotEmptyResolver.value = null;
      }
    };

    // 提供给子组件的方法和数据
    const provide = {
      installConfig: store.installConfig,
      isInstalling: store.isInstalling,
      router,
      goToComplete: () => {
        store.finishInstalling();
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

    // 处理强制关闭
    const handleForceClose = async () => {
      showForceCloseDialog.value = false;

      try {
        if (forceCloseType.value === "installing") {
          await invoke("force_stop_installation");
        } else if (forceCloseType.value === "uninstalling") {
          await invoke("force_stop_uninstallation");
        } else {
          await invoke("safe_close_window");
        }
      } catch (error) {
        console.error("关闭失败:", error);
      }
    };

    // 取消强制关闭
    const cancelForceClose = () => {
      showForceCloseDialog.value = false;
    };

    // 全局提供数据
    onMounted(async () => {
      // 初始化store
      await store.initialize();

      // 如果配置文件存在且不是首次安装，跳过语言选择页面
      if (!store.isFirstTimeInstall && route.name === "language") {
        router.push("/welcome");
      }

      // 监听窗口关闭请求
      const unlisten = await listen("window-close-requested", () => {
        // 检查当前状态
        if (store.isInstalling) {
          forceCloseType.value = "installing";
          forceCloseMessage.value = t("dialog.forceClose.installing");
          showForceCloseDialog.value = true;
        } else if (store.isUninstalling) {
          forceCloseType.value = "uninstalling";
          forceCloseMessage.value = t("dialog.forceClose.uninstalling");
          showForceCloseDialog.value = true;
        } else {
          // 正常关闭
          appWindow.close();
        }
      });

      // 将数据挂载到全局，供子组件使用
      window.installerApp = provide;
    });

    return {
      isUninstallMode,
      showNavigation,
      firstPage,
      canGoBack,
      canCancel,
      canGoNext,
      canProceed,
      nextButtonText,
      isInstalling: store.isInstalling,
      showCloseDialog: store.showCloseDialog,
      showCancelDialog: store.showCancelDialog,
      showForceCloseDialog,
      forceCloseMessage,
      showDirectoryNotEmptyConfirm,
      goBack,
      goNext,
      cancel,
      startInstallation,
      minimizeWindow,
      closeWindow,
      showCloseConfirm,
      hideCloseConfirm,
      hideCancelConfirm,
      confirmCancel,
      handleForceClose,
      cancelForceClose,
      handleDirectoryNotEmptyConfirm,
      handleDirectoryNotEmptyCancel,
      t,
      store, // 导出store以便模板可以直接访问
    };
  },
};
</script>
