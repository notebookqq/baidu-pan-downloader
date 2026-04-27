<template>
  <n-card title="📋 下载任务" class="download-list-card">
    <template #header-extra>
      <n-space align="center" :size="12">
        <n-tag v-if="appStore.activeTaskCount > 0" type="info" size="small">
          {{ appStore.activeTaskCount }} 个任务进行中
        </n-tag>
        <n-tag v-if="appStore.totalSpeed > 0" type="success" size="small">
          总速度: {{ appStore.formatSpeed(appStore.totalSpeed) }}
        </n-tag>
        <n-button text size="small" @click="appStore.refreshTasks()">
          <template #icon>
            <n-icon :component="RefreshIcon" />
          </template>
          刷新
        </n-button>
      </n-space>
    </template>

    <!-- 空状态 -->
    <n-empty
      v-if="appStore.downloadTasks.length === 0"
      description="暂无下载任务，请先解析分享链接"
      style="padding: 40px 0"
    >
      <template #icon>
        <n-icon size="48" :depth="3">
          <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor">
            <path d="M19 9h-4V3H9v6H5l7 7 7-7zM5 18v2h14v-2H5z"/>
          </svg>
        </n-icon>
      </template>
    </n-empty>

    <!-- 任务列表 -->
    <div v-else class="task-list">
      <div
        v-for="task in appStore.downloadTasks"
        :key="task.id"
        class="task-item"
      >
        <!-- 任务头部信息 -->
        <n-space align="center" justify="space-between" style="width: 100%">
          <n-space align="center" :size="8" style="flex: 1; min-width: 0;">
            <n-icon :component="FileIcon" size="20" color="#18a058" />
            <n-space vertical :size="2" style="flex: 1; min-width: 0;">
              <n-text strong class="task-name" style="overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">
                {{ task.filename }}
              </n-text>
              <n-space :size="8" align="center">
                <n-tag
                  :type="appStore.getStatusType(task.status)"
                  size="tiny"
                  round
                >
                  {{ appStore.getStatusText(task.status) }}
                </n-tag>
                <n-text depth="3" style="font-size: 12px;">
                  {{ appStore.formatFileSize(task.downloaded_size) }}
                  / {{ appStore.formatFileSize(task.file_size) }}
                </n-text>
                <n-text v-if="task.status === 'downloading'" depth="3" style="font-size: 12px; color: #18a058;">
                  {{ appStore.formatSpeed(task.speed) }}
                </n-text>
                <n-text depth="3" style="font-size: 12px;">
                  {{ task.thread_count }} 线程
                </n-text>
              </n-space>
            </n-space>
          </n-space>

          <!-- 操作按钮 -->
          <n-space :size="4">
            <n-button
              v-if="task.status === 'downloading'"
              quaternary
              circle
              size="small"
              @click="appStore.pauseTask(task.id)"
            >
              <template #icon>
                <n-icon :component="PauseIcon" />
              </template>
            </n-button>
            <n-button
              v-if="task.status === 'paused'"
              quaternary
              circle
              size="small"
              type="primary"
              @click="appStore.resumeTask(task.id)"
            >
              <template #icon>
                <n-icon :component="PlayIcon" />
              </template>
            </n-button>
            <n-button
              v-if="task.status === 'downloading' || task.status === 'paused'"
              quaternary
              circle
              size="small"
              type="error"
              @click="handleCancel(task.id)"
            >
              <template #icon>
                <n-icon :component="CloseIcon" />
              </template>
            </n-button>
            <n-button
              v-if="task.status === 'completed' || task.status === 'failed'"
              quaternary
              circle
              size="small"
              type="error"
              @click="handleRemove(task.id)"
            >
              <template #icon>
                <n-icon :component="TrashIcon" />
              </template>
            </n-button>
          </n-space>
        </n-space>

        <!-- 进度条 -->
        <div class="progress-wrapper">
          <n-progress
            type="line"
            :percentage="Math.min(task.progress, 100)"
            :status="getProgressStatus(task.status)"
            :show-indicator="true"
            :height="8"
            :border-radius="4"
            :processing="task.status === 'downloading'"
          />
        </div>

        <!-- 失败信息 -->
        <n-text v-if="task.status === 'failed'" type="error" style="font-size: 12px; margin-top: 4px; display: block;">
          {{ task.failed || '下载失败' }}
        </n-text>
      </div>
    </div>
  </n-card>
</template>

<script setup>
import { onMounted, onUnmounted } from "vue";
import { useMessage, useDialog } from "naive-ui";
import { useAppStore } from "../stores/app";
import {
  RefreshOutline as RefreshIcon,
  DocumentOutline as FileIcon,
  PauseOutline as PauseIcon,
  PlayOutline as PlayIcon,
  CloseOutline as CloseIcon,
  TrashOutline as TrashIcon,
} from "@vicons/ionicons5";

const appStore = useAppStore();
const message = useMessage();
const dialog = useDialog();

function getProgressStatus(status) {
  const map = {
    completed: "success",
    failed: "error",
    paused: "warning",
    downloading: "default",
    merging: "default",
    parsing: "default",
  };
  return map[status] || "default";
}

function handleCancel(taskId) {
  dialog.warning({
    title: "确认取消",
    content: "确定要取消此下载任务吗？已下载的部分将被保留。",
    positiveText: "取消下载",
    negativeText: "继续下载",
    onPositive: async () => {
      try {
        await appStore.cancelTask(taskId);
        message.info("已取消下载");
      } catch (e) {
        message.error(`操作失败: ${e}`);
      }
    },
  });
}

function handleRemove(taskId) {
  dialog.warning({
    title: "确认删除",
    content: "确定要删除此任务记录吗？",
    positiveText: "删除",
    negativeText: "取消",
    onPositive: async () => {
      try {
        await appStore.removeTask(taskId);
        message.success("已删除任务");
      } catch (e) {
        message.error(`操作失败: ${e}`);
      }
    },
  });
}

onMounted(() => {
  appStore.refreshTasks();
  if (appStore.activeTaskCount > 0) {
    appStore.startAutoRefresh();
  }
});

onUnmounted(() => {
  appStore.stopAutoRefresh();
});
</script>

<style scoped>
.download-list-card {
  border-radius: 12px;
}

.task-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.task-item {
  padding: 12px 16px;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid rgba(255, 255, 255, 0.06);
  transition: all 0.2s;
}

.task-item:hover {
  background: rgba(255, 255, 255, 0.06);
  border-color: rgba(255, 255, 255, 0.1);
}

.task-name {
  max-width: 500px;
  display: inline-block;
}

.progress-wrapper {
  margin-top: 8px;
}
</style>
