<template>
  <n-config-provider :theme="darkTheme" :locale="zhCN" :date-locale="dateZhCN">
    <n-message-provider>
      <n-dialog-provider>
        <n-notification-provider>
          <n-layout class="app-layout">
            <!-- 顶部标题栏 -->
            <n-layout-header bordered class="app-header">
              <div class="header-content">
                <div class="header-left">
                  <n-icon size="28" color="#18a058">
                    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor">
                      <path d="M19 9h-4V3H9v6H5l7 7 7-7zM5 18v2h14v-2H5z"/>
                    </svg>
                  </n-icon>
                  <n-h2 style="margin: 0; font-size: 20px;">网盘高速下载器</n-h2>
                </div>
                <div class="header-right">
                  <n-tag type="success" size="small">
                    {{ systemInfo.cpu_cores }} 核心
                  </n-tag>
                  <n-tag type="info" size="small">
                    {{ systemInfo.os }}
                  </n-tag>
                </div>
              </div>
            </n-layout-header>

            <!-- 主内容区 -->
            <n-layout-content class="app-content">
              <n-grid :cols="1" :y-gap="16" :x-gap="16">
                <!-- 链接输入区域 -->
                <n-gi>
                  <LinkInput />
                </n-gi>

                <!-- 下载任务列表 -->
                <n-gi>
                  <DownloadList />
                </n-gi>
              </n-grid>
            </n-layout-content>

            <!-- 底部状态栏 -->
            <n-layout-footer bordered class="app-footer">
              <div class="footer-content">
                <span>技术栈: Vue 3 + Naive UI + Pinia + Vite + Tauri 2 + Rust</span>
                <span>|</span>
                <span>多核多线程下载引擎</span>
              </div>
            </n-layout-footer>
          </n-layout>
        </n-notification-provider>
      </n-dialog-provider>
    </n-message-provider>
  </n-config-provider>
</template>

<script setup>
import { darkTheme, zhCN, dateZhCN } from "naive-ui";
import { onMounted, ref } from "vue";
import LinkInput from "./components/LinkInput.vue";
import DownloadList from "./components/DownloadList.vue";
import { useAppStore } from "./stores/app";

const appStore = useAppStore();
const systemInfo = ref({ cpu_cores: 0, os: "" });

onMounted(async () => {
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    systemInfo.value = await invoke("get_system_info");
    appStore.systemInfo = systemInfo.value;
  } catch (e) {
    console.error("获取系统信息失败:", e);
  }
});
</script>

<style>
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

html, body, #app {
  height: 100%;
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
}

.app-layout {
  height: 100vh;
}

.app-header {
  padding: 0 24px;
  height: 56px;
  display: flex;
  align-items: center;
}

.header-content {
  width: 100%;
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 12px;
}

.header-right {
  display: flex;
  gap: 8px;
}

.app-content {
  padding: 20px 24px;
  overflow-y: auto;
}

.app-footer {
  padding: 8px 24px;
  height: 40px;
  display: flex;
  align-items: center;
}

.footer-content {
  width: 100%;
  display: flex;
  justify-content: center;
  gap: 12px;
  font-size: 12px;
  color: #999;
}
</style>
