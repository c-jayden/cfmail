<template>
  <div class="flex flex-col h-full">
    <!-- 标题 -->
    <div class="mb-3">
      <h2 class="text-xl font-bold text-gray-800 mb-2">
        {{ $t("license.title") }}
      </h2>
      <p class="text-gray-600 text-sm">{{ $t("license.subtitle") }}</p>
    </div>

    <!-- 许可协议内容 -->
    <div class="flex-1 bg-gray-50 rounded-lg p-3 overflow-y-auto border">
      <div class="text-xs text-gray-700 leading-relaxed whitespace-pre-line">
        {{ $t("license.content") }}
      </div>
    </div>

    <!-- <div>
      <p class="mb-4">
        THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
        OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
        MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
        IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
        CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
        TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
        SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
      </p>

      <hr class="my-6" />

      <h3 class="font-bold mb-3">中文说明</h3>

      <p class="mb-4">
        CFMail 是一个开源软件，采用 MIT 许可证。这意味着您可以：
      </p>

      <ul class="list-disc list-inside mb-4 space-y-1">
        <li>免费使用本软件</li>
        <li>修改和分发本软件</li>
        <li>将本软件用于商业用途</li>
        <li>在遵循许可证条款的前提下自由使用</li>
      </ul>

      <p class="mb-4">
        <strong>免责声明：</strong
        >本软件按"原样"提供，不提供任何明示或暗示的保证。
        作者不对使用本软件造成的任何损害承担责任。
      </p>

      <p class="mb-4">
        <strong>隐私政策：</strong>CFMail
        不会收集您的个人信息。所有配置文件都存储在您的本地计算机上。
      </p>
    </div> -->

    <!-- 同意选项 -->
    <div class="mt-3">
      <label class="checkbox-group cursor-pointer">
        <input type="checkbox" class="checkbox" v-model="agreed" />
        <span class="text-sm text-gray-700">
          {{ $t("license.checkbox") }}
        </span>
      </label>
    </div>
  </div>
</template>

<script>
import { ref, watch, onMounted } from "vue";

export default {
  name: "License",
  setup() {
    const agreed = ref(false);

    // 监听同意状态变化，更新全局配置
    watch(agreed, (newValue) => {
      if (window.installerApp) {
        window.installerApp.installConfig.value.licenseAgreed = newValue;
      }
    });

    // 初始化时从全局配置读取状态
    onMounted(() => {
      // 如果全局配置中已经有许可协议状态，则使用它
      if (
        window.installerApp?.installConfig?.value?.licenseAgreed !== undefined
      ) {
        agreed.value = window.installerApp.installConfig.value.licenseAgreed;
      } else {
        // 首次进入时初始化为false
        agreed.value = false;
        if (window.installerApp) {
          window.installerApp.installConfig.value.licenseAgreed = false;
        }
      }
    });

    return {
      agreed,
    };
  },
};
</script>
