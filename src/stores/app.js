import { defineStore } from "pinia";
import { ref, computed } from "vue";

export const useAppStore = defineStore("app", () => {
  // ========== 系统信息 ==========
  const systemInfo = ref({
    cpu_cores: 4,
    os: "unknown",
  });

  // ========== 链接解析 ==========
  const shareLink = ref("");
  const sharePassword = ref("");
  const parsing = ref(false);
  const parsedFiles = ref([]);

  // ========== 下载设置 ==========
  const savePath = ref("");
  const threadCount = ref(8);

  // ========== 下载任务列表 ==========
  const downloadTasks = ref([]);
  const refreshInterval = ref(null);

  // ========== 计算属性 ==========
  const activeTaskCount = computed(() => {
    return downloadTasks.value.filter(
      (t) => t.status === "downloading" || t.status === "parsing"
    ).length;
  });

  const totalSpeed = computed(() => {
    return downloadTasks.value
      .filter((t) => t.status === "downloading")
      .reduce((sum, t) => sum + (t.speed || 0), 0);
  });

  // ========== 方法 ==========

  /**
   * 解析分享链接
   */
  async function parseLink() {
    if (!shareLink.value.trim()) {
      throw new Error("请输入分享链接");
    }

    parsing.value = true;
    try {
      const { invoke } = await import("@tauri-apps/api/core");
      const files = await invoke("parse_share_link", {
        shareUrl: shareLink.value.trim(),
        password: sharePassword.value.trim() || null,
      });
      parsedFiles.value = files;
      return files;
    } finally {
      parsing.value = false;
    }
  }

  /**
   * 创建并启动下载任务
   */
  async function startFileDownload(fileInfo) {
    const { invoke } = await import("@tauri-apps/api/core");

    // 选择保存目录
    let path = savePath.value;
    if (!path) {
      path = await invoke("select_save_dir");
      if (path) {
        savePath.value = path;
      } else {
        throw new Error("未选择保存目录");
      }
    }

    // 创建下载任务
    const taskId = await invoke("create_download_task", {
      url: fileInfo.downloadUrl || fileInfo.download_url,
      filename: fileInfo.fileName || fileInfo.file_name,
      savePath: path,
      fileSize: fileInfo.fileSize || fileInfo.file_size,
      threadCount: threadCount.value,
      sharePassword: sharePassword.value.trim() || null,
    });

    // 启动下载
    await invoke("start_download", { taskId });

    // 刷新任务列表
    await refreshTasks();

    // 启动自动刷新
    startAutoRefresh();

    return taskId;
  }

  /**
   * 刷新所有任务状态
   */
  async function refreshTasks() {
    try {
      const { invoke } = await import("@tauri-apps/api/core");
      downloadTasks.value = await invoke("get_all_tasks");
    } catch (e) {
      console.error("刷新任务失败:", e);
    }
  }

  /**
   * 启动自动刷新定时器
   */
  function startAutoRefresh() {
    if (refreshInterval.value) return;
    refreshInterval.value = setInterval(refreshTasks, 1000);
  }

  /**
   * 停止自动刷新定时器
   */
  function stopAutoRefresh() {
    if (refreshInterval.value) {
      clearInterval(refreshInterval.value);
      refreshInterval.value = null;
    }
  }

  /**
   * 暂停下载
   */
  async function pauseTask(taskId) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("pause_download", { taskId });
    await refreshTasks();
  }

  /**
   * 恢复下载
   */
  async function resumeTask(taskId) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("resume_download", { taskId });
    await refreshTasks();
  }

  /**
   * 取消下载
   */
  async function cancelTask(taskId) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("cancel_download", { taskId });
    await refreshTasks();
  }

  /**
   * 删除任务
   */
  async function removeTask(taskId) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("remove_task", { taskId });
    await refreshTasks();

    // 如果没有活跃任务，停止刷新
    if (activeTaskCount.value === 0) {
      stopAutoRefresh();
    }
  }

  /**
   * 格式化文件大小
   */
  function formatFileSize(bytes) {
    if (bytes === 0) return "0 B";
    const k = 1024;
    const sizes = ["B", "KB", "MB", "GB", "TB"];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + " " + sizes[i];
  }

  /**
   * 格式化速度
   */
  function formatSpeed(bytesPerSecond) {
    return formatFileSize(bytesPerSecond) + "/s";
  }

  /**
   * 获取状态标签类型
   */
  function getStatusType(status) {
    const map = {
      pending: "default",
      parsing: "warning",
      downloading: "info",
      paused: "warning",
      completed: "success",
      merging: "info",
      failed: "error",
    };
    return map[status] || "default";
  }

  /**
   * 获取状态文本
   */
  function getStatusText(status) {
    const map = {
      pending: "等待中",
      parsing: "解析中",
      downloading: "下载中",
      paused: "已暂停",
      completed: "已完成",
      merging: "合并中",
      failed: "失败",
    };
    return map[status] || status;
  }

  return {
    // 状态
    systemInfo,
    shareLink,
    sharePassword,
    parsing,
    parsedFiles,
    savePath,
    threadCount,
    downloadTasks,
    activeTaskCount,
    totalSpeed,

    // 方法
    parseLink,
    startFileDownload,
    refreshTasks,
    startAutoRefresh,
    stopAutoRefresh,
    pauseTask,
    resumeTask,
    cancelTask,
    removeTask,
    formatFileSize,
    formatSpeed,
    getStatusType,
    getStatusText,
  };
});
