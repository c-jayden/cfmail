<template>
  <div class="flex flex-col h-full">
    <!-- 顶部成功信息 - 水平布局 -->
    <div class="flex items-center justify-center mb-5 rounded-lg">
      <!-- 成功图标 -->
      <div
        class="w-12 h-12 mr-4 bg-green-100 rounded-full flex items-center justify-center flex-shrink-0"
      >
        <svg
          class="w-6 h-6 text-green-600"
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

      <!-- 标题和描述 -->
      <div class="text-left">
        <h2 class="text-xl font-bold text-gray-800">
          {{ $t("complete.title") }}！
        </h2>
        <p class="text-sm text-gray-600">{{ $t("complete.subtitle") }}</p>
      </div>
    </div>

    <!-- 快速启动说明 - 紧凑布局 -->
    <div class="bg-gradient-to-r from-blue-50 to-purple-50 rounded-lg p-4">
      <h3 class="text-base font-semibold text-gray-800 mb-2 flex items-center">
        <svg
          class="w-4 h-4 text-blue-600 mr-2"
          fill="none"
          stroke="currentColor"
          viewBox="0 0 24 24"
        >
          <path
            stroke-linecap="round"
            stroke-linejoin="round"
            stroke-width="2"
            d="M13 10V3L4 14h7v7l9-11h-7z"
          ></path>
        </svg>
        {{ $t("complete.quickStart") }}
      </h3>

      <div class="space-y-3">
        <div class="bg-white rounded-lg p-3 border border-blue-100">
          <p class="text-sm text-gray-700 mb-2">
            {{ $t("complete.pathAdded") }}
          </p>

          <div class="bg-gray-900 rounded-lg p-2 font-mono text-sm">
            <div class="text-gray-400 text-xs">
              # {{ $t("complete.initComment") }}
            </div>
            <div class="text-green-400 mb-1">
              <span class="text-gray-500 mr-2">$</span>
              <span>cfmail</span>
              <span class="text-gray-50"> init</span>
            </div>
            <div class="h-3"></div>
            <div class="text-gray-400 text-xs">
              # {{ $t("complete.helpComment") }}
            </div>
            <div class="text-green-400 mb-1">
              <span class="text-gray-500 mr-2">$</span>
              <span>cfmail</span>
              <span class="text-gray-300"> --help</span>
            </div>
          </div>
        </div>

        <div class="bg-blue-50 rounded-lg px-2 py-1">
          <p class="text-xs text-blue-700">
            💡 <strong>{{ $t("complete.tip") }}：</strong>
            {{ $t("complete.restartTip") }}
          </p>
        </div>
      </div>
    </div>

    <!-- 底部按钮 - 紧凑布局 -->
    <div class="absolute bottom-0 left-0 right-0 p-4 border-t border-gray-200">
      <div class="flex justify-end items-center gap-4">
        <button @click="finish" class="btn btn-success">
          {{ $t("common.complete") }}
        </button>
      </div>
    </div>
  </div>
</template>

<script>
import { appWindow } from "@tauri-apps/api/window";

export default {
  name: "Complete",
  setup() {
    // 完成安装
    const finish = async () => {
      // 关闭安装程序
      setTimeout(async () => {
        await appWindow.close();
      }, 300);
    };

    return {
      finish,
    };
  },
};
</script>
