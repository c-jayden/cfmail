<template>
  <div v-if="visible" class="dialog-overlay">
    <div class="dialog-content" @click.stop>
      <!-- 标题栏 -->
      <div class="dialog-header flex items-center">
        <div class="mr-3">
          <div
            v-if="type === 'warning'"
            class="dialog-icon dialog-icon-warning"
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
                d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-2.5L13.732 4c-.77-.833-1.964-.833-2.732 0L3.732 16.5c-.77.833.192 2.5 1.732 2.5z"
              />
            </svg>
          </div>
          <div
            v-else-if="type === 'danger'"
            class="dialog-icon dialog-icon-danger"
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
                d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-2.5L13.732 4c-.77-.833-1.964-.833-2.732 0L3.732 16.5c-.77.833.192 2.5 1.732 2.5z"
              />
            </svg>
          </div>
          <div v-else class="dialog-icon dialog-icon-info">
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
                d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"
              />
            </svg>
          </div>
        </div>
        <h3 class="text-base font-medium text-gray-900 m-0">{{ title }}</h3>
      </div>

      <!-- 内容 -->
      <div class="dialog-body">
        <p
          class="text-sm text-gray-600 leading-relaxed whitespace-pre-line m-0"
        >
          {{ message }}
        </p>
      </div>

      <!-- 按钮 -->
      <div class="dialog-footer">
        <button
          v-if="showCancel"
          @click="handleCancel"
          class="btn btn-secondary"
        >
          {{ computedCancelText }}
        </button>
        <button @click="handleConfirm" class="btn" :class="confirmButtonClass">
          {{ computedConfirmText }}
        </button>
      </div>
    </div>
  </div>
</template>

<script>
import { computed } from "vue";
import { useI18n } from "vue-i18n";

export default {
  name: "ConfirmDialog",
  props: {
    visible: {
      type: Boolean,
      default: false,
    },
    type: {
      type: String,
      default: "info", // info, warning, danger
      validator: (value) => ["info", "warning", "danger"].includes(value),
    },
    title: {
      type: String,
      required: true,
    },
    message: {
      type: String,
      required: true,
    },
    confirmText: {
      type: String,
      default: "",
    },
    cancelText: {
      type: String,
      default: "",
    },
    showCancel: {
      type: Boolean,
      default: true,
    },
  },
  emits: ["confirm", "cancel"],
  setup(props, { emit }) {
    const { t } = useI18n();

    const confirmButtonClass = computed(() => {
      switch (props.type) {
        case "warning":
          return "btn-warning";
        case "danger":
          return "btn-danger";
        default:
          return "btn-primary";
      }
    });

    // 计算按钮文本，如果props没有提供则使用默认翻译
    const computedConfirmText = computed(() => {
      return props.confirmText || t("common.confirm");
    });

    const computedCancelText = computed(() => {
      return props.cancelText || t("common.cancel");
    });

    const handleConfirm = () => {
      emit("confirm");
    };

    const handleCancel = () => {
      emit("cancel");
    };

    return {
      confirmButtonClass,
      computedConfirmText,
      computedCancelText,
      handleConfirm,
      handleCancel,
    };
  },
};
</script>

<style scoped>
/* 图标样式 */
.dialog-icon {
  width: 1.5rem;
  height: 1.5rem;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  color: white;
}

.dialog-icon-warning {
  background-color: #f59e0b;
}

.dialog-icon-danger {
  background-color: #ef4444;
}

.dialog-icon-info {
  background-color: #3b82f6;
}

/* 弹窗动画 */
.dialog-content {
  animation: dialogSlideIn 0.15s ease-out;
}

@keyframes dialogSlideIn {
  from {
    opacity: 0;
    transform: scale(0.96) translateY(-8px);
  }
  to {
    opacity: 1;
    transform: scale(1) translateY(0);
  }
}
</style>
