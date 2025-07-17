import { createApp } from "vue";
import { createRouter, createWebHistory } from "vue-router";
import { createPinia } from "pinia";
import "./style.css";
import App from "./App.vue";
import i18n from "./i18n";

// 导入页面组件
import LanguageSelect from "./components/LanguageSelect.vue";
import Welcome from "./components/Welcome.vue";
import License from "./components/License.vue";
import InstallPath from "./components/InstallPath.vue";
import Installing from "./components/Installing.vue";
import Complete from "./components/Complete.vue";
import Uninstall from "./components/Uninstall.vue";

// 检查是否是卸载模式
const isUninstallMode = () => {
  const args = window.__TAURI__?.process?.args || [];
  return args.includes("--uninstall");
};

// 路由配置
const routes = isUninstallMode()
  ? [{ path: "/", name: "uninstall", component: Uninstall }]
  : [
      { path: "/", name: "language", component: LanguageSelect },
      { path: "/welcome", name: "welcome", component: Welcome },
      { path: "/license", name: "license", component: License },
      { path: "/install-path", name: "install-path", component: InstallPath },
      { path: "/installing", name: "installing", component: Installing },
      { path: "/complete", name: "complete", component: Complete },
    ];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

const app = createApp(App);
const pinia = createPinia();

app.use(pinia);
app.use(router);
app.use(i18n);

// 设置全局属性
app.config.globalProperties.$isUninstallMode = isUninstallMode();

app.mount("#app");
