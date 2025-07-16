<template>
  <div class="installer-window">
    <div class="installer-card">
      <!-- 头部 -->
      <div class="installer-header drag-region" data-tauri-drag-region>
        <!-- 窗口控制按钮 -->
        <div class="window-controls">
          <button
            @click.stop="minimizeWindow"
            class="window-control-btn"
            title="最小化"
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

        <div class="header-content">
          <h1 class="text-xl font-bold">{{ $t("header.title") }}</h1>
          <p class="text-blue-100 mt-1 text-sm">{{ $t("header.subtitle") }}</p>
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
        case "scope":
          return installConfig.value.install_scope.length > 0;
        case "install-path":
          return installConfig.value.install_path.length > 0;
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
        case "scope":
          return t("common.next");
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
        case "scope":
          router.push("/license");
          break;
        case "install-path":
          router.push("/scope");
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
          router.push("/scope");
          break;
        case "scope":
          router.push("/install-path");
          break;
        case "install-path":
          startInstallation();
          break;
      }
    };

    const showCancelDialog = ref(false);

    const cancel = () => {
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
      try {
        await appWindow.close();
      } catch (error) {
        console.error("Failed to close window:", error);
      }
    };

    const startInstallation = () => {
      isInstalling.value = true;
      router.push("/installing");
    };

    // 提供给子组件的方法和数据
    const provide = {
      installConfig,
      isInstalling,
      goToComplete: () => {
        isInstalling.value = false;
        router.push("/complete");
      },
    };

    // 全局提供数据
    onMounted(() => {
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
