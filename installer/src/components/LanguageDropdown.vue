<template>
  <div class="relative" v-if="showDropdown">
    <!-- 语言选择按钮 -->
    <button
      @click="toggleDropdown"
      class="flex items-center space-x-2 px-3 py-1.5 text-sm text-white/80 hover:text-white hover:bg-white/10 rounded-md transition-colors"
      :class="{ 'bg-white/10': isOpen }"
    >
      <svg
        class="w-4 h-4"
        fill="none"
        stroke="currentColor"
        viewBox="0 0 24 24"
      >
        <path
          stroke-linecap="round"
          stroke-linejoin="round"
          stroke-width="2"
          d="M3 5h12M9 3v2m1.048 9.5A18.022 18.022 0 016.412 9m6.088 9h7M11 21l5-10 5 10M12.751 5C11.783 10.77 8.07 15.61 3 18.129"
        />
      </svg>
      <span>{{ currentLanguageLabel }}</span>
      <svg
        class="w-3 h-3 transition-transform"
        :class="{ 'rotate-180': isOpen }"
        fill="none"
        stroke="currentColor"
        viewBox="0 0 24 24"
      >
        <path
          stroke-linecap="round"
          stroke-linejoin="round"
          stroke-width="2"
          d="M19 9l-7 7-7-7"
        />
      </svg>
    </button>

    <!-- 下拉菜单 -->
    <div
      v-if="isOpen"
      class="absolute right-0 top-full mt-1 bg-white rounded-lg shadow-lg border border-gray-200 py-1 z-50"
      @click.stop
    >
      <button
        v-for="lang in languages"
        :key="lang.code"
        @click="selectLanguage(lang.code)"
        class="w-full px-3 py-2 text-left text-sm hover:bg-gray-50 transition-colors flex items-center space-x-2"
        :class="{
          'bg-blue-50 text-blue-600': currentLanguage === lang.code,
          'text-gray-500': currentLanguage !== lang.code,
        }"
      >
        <span class="text-lg">{{ lang.flag }}</span>
        <span class="whitespace-nowrap">{{ lang.label }}</span>
        <svg
          v-if="currentLanguage === lang.code"
          class="w-4 h-4 ml-auto text-blue-600"
          fill="currentColor"
          viewBox="0 0 20 20"
        >
          <path
            fill-rule="evenodd"
            d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z"
            clip-rule="evenodd"
          />
        </svg>
      </button>
    </div>

    <!-- 点击外部关闭下拉菜单 -->
    <div v-if="isOpen" class="fixed inset-0 z-40" @click="closeDropdown"></div>
  </div>
</template>

<script>
import { ref, computed, onMounted, onUnmounted } from "vue";
import { useI18n } from "vue-i18n";
import { useRoute } from "vue-router";
import { useInstallerStore } from "../stores/installer.js";

export default {
  name: "LanguageDropdown",
  setup() {
    const { locale } = useI18n();
    const route = useRoute();
    const store = useInstallerStore();
    const isOpen = ref(false);

    const languages = [
      { code: "zh", label: "简体中文", flag: "🇨🇳" },
      { code: "en", label: "English", flag: "🇺🇸" },
    ];

    const currentLanguage = computed(() => {
      return (
        window.installerApp?.installConfig?.value?.language ||
        locale.value ||
        "zh"
      );
    });

    const currentLanguageLabel = computed(() => {
      const lang = languages.find((l) => l.code === currentLanguage.value);
      return lang ? lang.label : "简体中文";
    });

    // 只在非语言选择页面显示下拉菜单
    const showDropdown = computed(() => {
      return route.name !== "language" && route.name !== "uninstall";
    });

    const toggleDropdown = () => {
      isOpen.value = !isOpen.value;
    };

    const closeDropdown = () => {
      isOpen.value = false;
    };

    const selectLanguage = (langCode) => {
      // 更新store配置（这会同时更新全局配置和保存到localStorage）
      store.setLanguage(langCode);

      // 更新i18n locale
      locale.value = langCode;

      // 关闭下拉菜单
      closeDropdown();
    };

    // 键盘事件处理
    const handleKeydown = (event) => {
      if (event.key === "Escape" && isOpen.value) {
        closeDropdown();
      }
    };

    onMounted(() => {
      document.addEventListener("keydown", handleKeydown);
    });

    onUnmounted(() => {
      document.removeEventListener("keydown", handleKeydown);
    });

    return {
      isOpen,
      languages,
      currentLanguage,
      currentLanguageLabel,
      showDropdown,
      toggleDropdown,
      closeDropdown,
      selectLanguage,
    };
  },
};
</script>

<style scoped>
/* 确保下拉菜单在最顶层 */
.z-50 {
  z-index: 50;
}

.z-40 {
  z-index: 40;
}
</style>
