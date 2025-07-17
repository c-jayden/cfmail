<template>
  <div class="flex flex-col h-full overflow-y-auto">
    <!-- 标题 -->
    <div class="mb-4 text-center flex-shrink-0">
      <div
        class="w-12 h-12 mx-auto mb-3 bg-gradient-to-br from-blue-500 to-purple-600 rounded-full flex items-center justify-center text-white text-xl font-bold"
      >
        🌐
      </div>
      <h2 class="text-xl font-bold text-gray-800 mb-2">
        {{ $t("language.title") }}
      </h2>
      <p class="text-gray-600 text-sm">
        {{ $t("language.subtitle") }}
      </p>
    </div>

    <!-- 语言选项 -->
    <div class="flex-1 flex items-center justify-center min-h-0">
      <div class="w-full max-w-md flex gap-5 justify-center">
        <!-- 中文选项 -->
        <div
          @click="selectLanguage('zh')"
          class="language-option"
          :class="{ selected: selectedLanguage === 'zh' }"
        >
          <div class="flex flex-col items-center gap-4">
            <div
              class="w-10 h-10 bg-red-100 rounded-full flex items-center justify-center text-xl flex-shrink-0"
            >
              CN
            </div>
            <div class="flex-1 min-w-0">
              <h3 class="text-lg font-semibold text-gray-800">
                {{ $t("language.chinese") }}
              </h3>
            </div>
            <div class="radio-indicator flex-shrink-0">
              <div class="radio-dot" v-if="selectedLanguage === 'zh'"></div>
            </div>
          </div>
        </div>

        <!-- 英文选项 -->
        <div
          @click="selectLanguage('en')"
          class="language-option"
          :class="{ selected: selectedLanguage === 'en' }"
        >
          <div class="flex flex-col items-center gap-4">
            <div
              class="w-10 h-10 bg-blue-100 rounded-full flex items-center justify-center text-xl flex-shrink-0"
            >
              US
            </div>
            <div class="flex-1 min-w-0">
              <h3 class="text-lg font-semibold text-gray-800">
                {{ $t("language.english") }}
              </h3>
            </div>
            <div class="radio-indicator flex-shrink-0">
              <div class="radio-dot" v-if="selectedLanguage === 'en'"></div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 底部提示 -->
    <div class="text-center text-xs text-gray-500 mt-3 flex-shrink-0">
      {{ $t("language.note") }}
    </div>
  </div>
</template>

<script>
import { ref, computed, watch, onMounted } from "vue";
import { useI18n } from "vue-i18n";

export default {
  name: "LanguageSelect",
  setup() {
    const { locale, t } = useI18n();
    const selectedLanguage = ref("zh"); // 默认中文

    // 当前显示语言（用于界面文本）
    const currentLang = computed(() => selectedLanguage.value);

    // 初始化时从全局配置读取语言状态
    onMounted(() => {
      if (window.installerApp?.installConfig?.value?.language) {
        const globalLang = window.installerApp.installConfig.value.language;
        selectedLanguage.value = globalLang;
        locale.value = globalLang;
      }
    });

    // 选择语言
    const selectLanguage = (lang) => {
      selectedLanguage.value = lang;
      locale.value = lang;

      // 更新全局配置
      if (window.installerApp) {
        window.installerApp.installConfig.value.language = lang;
      }
    };

    // 监听语言变化，更新界面
    watch(selectedLanguage, (newLang) => {
      // 这里可以添加语言切换的逻辑
      document.documentElement.lang = newLang === "zh" ? "zh-CN" : "en-US";
    });

    return {
      selectedLanguage,
      currentLang,
      selectLanguage,
    };
  },
};
</script>

<style scoped>
.language-option {
  padding: 16px 0;
  width: 140px;
  border: 2px solid #e5e7eb;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.2s ease;
  background: white;
}

.language-option:hover {
  border-color: #3b82f6;
  background: #eff6ff;
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(59, 130, 246, 0.15);
}

.language-option.selected {
  border-color: #3b82f6;
  background: #eff6ff;
  box-shadow: 0 4px 12px rgba(59, 130, 246, 0.15);
}

.radio-indicator {
  width: 24px;
  height: 24px;
  border: 2px solid #d1d5db;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.2s ease;
}

.language-option.selected .radio-indicator {
  border-color: #3b82f6;
  background: #3b82f6;
}

.radio-dot {
  width: 8px;
  height: 8px;
  background: white;
  border-radius: 50%;
}
</style>
