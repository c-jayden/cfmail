import { createApp } from "vue";
import { createRouter, createWebHistory } from "vue-router";
import "./style.css";
import App from "./App.vue";
import i18n from "./i18n";

// 导入页面组件
import LanguageSelect from "./components/LanguageSelect.vue";
import Welcome from "./components/Welcome.vue";
import License from "./components/License.vue";
import InstallScope from "./components/InstallScope.vue";
import InstallPath from "./components/InstallPath.vue";
import Installing from "./components/Installing.vue";
import Complete from "./components/Complete.vue";

// 路由配置
const routes = [
  { path: "/", name: "language", component: LanguageSelect },
  { path: "/welcome", name: "welcome", component: Welcome },
  { path: "/license", name: "license", component: License },
  { path: "/scope", name: "scope", component: InstallScope },
  { path: "/install-path", name: "install-path", component: InstallPath },
  { path: "/installing", name: "installing", component: Installing },
  { path: "/complete", name: "complete", component: Complete },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

const app = createApp(App);
app.use(router);
app.use(i18n);
app.mount("#app");
