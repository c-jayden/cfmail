import { defineStore } from "pinia";
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/tauri";

export const useInstallerStore = defineStore("installer", () => {
  // 从localStorage读取保存的语言设置，默认为中文
  const getSavedLanguage = () => {
    try {
      return localStorage.getItem("installer-language") || "zh";
    } catch {
      return "zh";
    }
  };

  // 安装配置状态
  const installConfig = ref({
    language: getSavedLanguage(),
    install_scope: "user",
    install_path: "",
    createDesktopShortcut: true,
    createStartMenuShortcut: true,
    addToPath: true,
    licenseAgreed: false,
  });

  // 安装状态
  const isInstalling = ref(false);
  const installProgress = ref(0);
  const installStep = ref("");
  const installMessage = ref("");

  // 卸载状态
  const isUninstalling = ref(false);
  const uninstallProgress = ref(0);
  const uninstallStep = ref("");
  const uninstallMessage = ref("");

  // 系统状态
  const isFirstTimeInstall = ref(true);
  const configExists = ref(false);
  const configPath = ref("");

  // UI状态
  const showCloseDialog = ref(false);
  const showCancelDialog = ref(false);

  // 计算属性
  const canProceed = computed(() => {
    // 根据不同页面返回是否可以继续
    return !isInstalling.value && !isUninstalling.value;
  });

  const isProcessing = computed(() => {
    return isInstalling.value || isUninstalling.value;
  });

  // Actions
  const setLanguage = (language) => {
    installConfig.value.language = language;
    // 保存到localStorage
    try {
      localStorage.setItem("installer-language", language);
    } catch (error) {
      console.warn("Failed to save language to localStorage:", error);
    }
  };

  const setInstallPath = (path) => {
    installConfig.value.install_path = path;
  };

  const setInstallScope = (scope) => {
    installConfig.value.install_scope = scope;
  };

  const agreeLicense = (agreed = true) => {
    installConfig.value.licenseAgreed = agreed;
  };

  const startInstalling = () => {
    isInstalling.value = true;
    installProgress.value = 0;
    installStep.value = "preparing";
    installMessage.value = "准备安装...";
  };

  const updateInstallProgress = (progress, step, message) => {
    installProgress.value = progress;
    installStep.value = step;
    installMessage.value = message;
  };

  const finishInstalling = () => {
    isInstalling.value = false;
    installProgress.value = 100;
    installStep.value = "completed";
    installMessage.value = "安装完成!";
  };

  const startUninstalling = () => {
    isUninstalling.value = true;
    uninstallProgress.value = 0;
    uninstallStep.value = "preparing";
    uninstallMessage.value = "准备卸载...";
  };

  const updateUninstallProgress = (progress, step, message) => {
    uninstallProgress.value = progress;
    uninstallStep.value = step;
    uninstallMessage.value = message;
  };

  const finishUninstalling = () => {
    isUninstalling.value = false;
    uninstallProgress.value = 100;
    uninstallStep.value = "completed";
    uninstallMessage.value = "卸载完成!";
  };

  // 检查配置文件是否存在
  const checkConfigExists = async () => {
    try {
      const exists = await invoke("check_config_exists");
      configExists.value = exists;
      isFirstTimeInstall.value = !exists;

      if (exists) {
        // 获取配置文件路径
        configPath.value = await invoke("get_config_file_path");

        // 读取语言设置
        const language = await invoke("get_config_language");
        installConfig.value.language = language;
      }

      return exists;
    } catch (error) {
      console.warn("检查配置文件失败:", error);
      return false;
    }
  };

  // 检测安装范围
  const detectInstallScope = async () => {
    try {
      const isAdmin = await invoke("check_admin_privileges");
      installConfig.value.install_scope = isAdmin ? "system" : "user";
      return isAdmin;
    } catch (error) {
      console.warn("检测管理员权限失败:", error);
      installConfig.value.install_scope = "user";
      return false;
    }
  };

  // 获取默认安装路径
  const getDefaultInstallPath = async () => {
    try {
      const path = await invoke("get_default_install_path", {
        scope: installConfig.value.install_scope,
      });
      installConfig.value.install_path = path;
      return path;
    } catch (error) {
      console.error("获取默认安装路径失败:", error);
      return "";
    }
  };

  // 验证安装路径
  const validateInstallPath = async (path) => {
    try {
      const isValid = await invoke("validate_install_path", { path });
      return isValid;
    } catch (error) {
      console.error("验证安装路径失败:", error);
      return false;
    }
  };

  // 检查写入权限
  const checkWritePermission = async (path) => {
    try {
      const hasPermission = await invoke("check_write_permission", { path });
      return hasPermission;
    } catch (error) {
      console.error("检查写入权限失败:", error);
      return false;
    }
  };

  // 获取磁盘空间
  const getDiskSpace = async (path) => {
    try {
      const space = await invoke("get_disk_space", { path });
      return {
        free: space[0],
        total: space[1],
      };
    } catch (error) {
      console.error("获取磁盘空间失败:", error);
      return { free: 0, total: 0 };
    }
  };

  // 检查目录是否为空
  const isDirectoryEmpty = async (path) => {
    try {
      const isEmpty = await invoke("is_directory_empty", { path });
      return isEmpty;
    } catch (error) {
      console.error("检查目录是否为空失败:", error);
      return true;
    }
  };

  // 执行安装
  const performInstall = async () => {
    try {
      await invoke("install_cfmail", { config: installConfig.value });
      return true;
    } catch (error) {
      console.error("安装失败:", error);
      throw error;
    }
  };

  // 执行卸载
  const performUninstall = async () => {
    try {
      await invoke("uninstall_cfmail");
      return true;
    } catch (error) {
      console.error("卸载失败:", error);
      throw error;
    }
  };

  // 初始化
  const initialize = async () => {
    await detectInstallScope();
    await checkConfigExists();
    await getDefaultInstallPath();
  };

  return {
    // State
    installConfig,
    isInstalling,
    installProgress,
    installStep,
    installMessage,
    isUninstalling,
    uninstallProgress,
    uninstallStep,
    uninstallMessage,
    isFirstTimeInstall,
    configExists,
    configPath,
    showCloseDialog,
    showCancelDialog,

    // Computed
    canProceed,
    isProcessing,

    // Actions
    setLanguage,
    setInstallPath,
    setInstallScope,
    agreeLicense,
    startInstalling,
    updateInstallProgress,
    finishInstalling,
    startUninstalling,
    updateUninstallProgress,
    finishUninstalling,
    checkConfigExists,
    detectInstallScope,
    getDefaultInstallPath,
    validateInstallPath,
    checkWritePermission,
    getDiskSpace,
    isDirectoryEmpty,
    performInstall,
    performUninstall,
    initialize,
  };
});
