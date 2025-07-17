<template>
  <div class="flex flex-col h-full">
    <!-- 欢迎内容 -->
    <div class="flex-1 flex items-center justify-center">
      <div class="text-center">
        <!-- Logo 区域 -->
        <div class="mb-4">
          <div
            class="w-16 h-16 mx-auto bg-gradient-to-br from-blue-500 to-purple-600 rounded-full flex items-center justify-center text-white text-2xl font-bold"
          >
            📧
          </div>
        </div>

        <!-- 标题和描述 -->
        <h2 class="text-xl font-bold text-gray-800 mb-2">
          {{ $t("welcome.title") }}
        </h2>
        <p class="text-sm text-gray-600 mb-4 max-w-md mx-auto leading-relaxed">
          {{ $t("welcome.description") }}
        </p>

        <!-- 功能特点 -->
        <div class="text-left">
          <h3 class="text-base font-semibold text-gray-800 mb-2 text-center">
            {{ $t("welcome.features.title") }}
          </h3>
          <div class="grid grid-cols-2 gap-2 max-w-md mx-auto">
            <div
              v-for="(feature, index) in features"
              :key="index"
              class="flex items-center space-x-2"
            >
              <div
                class="w-5 h-5 bg-green-100 rounded-full flex items-center justify-center flex-shrink-0 mt-0.5"
              >
                <svg
                  class="w-4 h-4 text-green-600"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                >
                  <path
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="2"
                    d="M5 13l4 4L19 7"
                  ></path>
                </svg>
              </div>
              <span class="text-xs text-gray-700 leading-tight">{{
                feature
              }}</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 版本信息 -->
    <div class="text-center text-xs text-gray-400 py-2">
      <p>{{ $t("welcome.version") }} 1.0.0 | CFMail Team</p>
    </div>
  </div>
</template>

<script>
import { computed } from "vue";
import { useI18n } from "vue-i18n";

export default {
  name: "Welcome",
  setup() {
    const { locale } = useI18n();

    const features = computed(() => {
      // 直接从翻译对象中获取数组
      const lang = locale.value;
      const translations = {
        zh: ["快速生成邮箱别名", "简洁直观界面", "多种配置选项", "跨平台支持"],
        en: [
          "Quick email alias generation",
          "Clean intuitive interface",
          "Multiple configuration options",
          "Cross-platform support",
        ],
      };
      return translations[lang] || translations.zh;
    });

    return {
      features,
    };
  },
};
</script>
