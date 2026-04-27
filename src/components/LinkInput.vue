<template>
  <n-card title="📥 链接解析" class="link-input-card">
    <!-- 链接输入 -->
    <n-space vertical :size="12">
      <n-input
        v-model:value="appStore.shareLink"
        type="textarea"
        placeholder="请粘贴百度网盘分享链接，例如: https://pan.baidu.com/s/1xxxxxxx"
        :autosize="{ minRows: 2, maxRows: 4 }"
        clearable
        @keydown.enter.ctrl="handleParse"
      >
        <template #prefix>
          <n-icon :component="LinkIcon" />
        </template>
      </n-input>

      <!-- 密码输入 + 操作按钮 -->
      <n-space align="center" justify="space-between">
        <n-space align="center" :size="12">
          <!-- 提取码输入 -->
          <n-input
            v-model:value="appStore.sharePassword"
            placeholder="提取码（选填）"
            :maxlength="4"
            :allow-input="onlyAlphaNum"
            clearable
            style="width: 140px"
          >
            <template #prefix>
              <n-icon :component="LockIcon" />
            </template>
          </n-input>

          <!-- 线程数设置 -->
          <n-input-number
            v-model:value="appStore.threadCount"
            :min="1"
            :max="64"
            placeholder="线程数"
            style="width: 120px"
          >
            <template #prefix>线程</template>
          </n-input-number>

          <!-- 保存路径 -->
          <n-input
            v-model:value="appStore.savePath"
            placeholder="保存路径"
            style="width: 200px"
          >
            <template #prefix>
              <n-icon :component="FolderIcon" />
            </template>
          </n-input>
        </n-space>

        <n-space>
          <n-button
            type="primary"
            :loading="appStore.parsing"
            @click="handleParse"
            :disabled="!appStore.shareLink.trim()"
          >
            <template #icon>
              <n-icon :component="SearchIcon" />
            </template>
            解析链接
          </n-button>
        </n-space>
      </n-space>

      <!-- 解析结果 -->
      <n-collapse-transition :show="appStore.parsedFiles.length > 0">
        <n-divider style="margin: 4px 0" />
        <div class="parse-result">
          <n-text strong style="margin-bottom: 8px; display: block;">
            📂 解析到 {{ appStore.parsedFiles.length }} 个文件
          </n-text>
          <n-list bordered :show-divider="true" hoverable>
            <n-list-item v-for="(file, index) in appStore.parsedFiles" :key="index">
              <n-space align="center" justify="space-between" style="width: 100%">
                <n-space align="center" :size="8">
                  <n-icon :component="FileIcon" size="20" color="#18a058" />
                  <n-space vertical :size="2">
                    <n-text strong>{{ file.file_name || file.fileName }}</n-text>
                    <n-text depth="3" style="font-size: 12px;">
                      {{ appStore.formatFileSize(file.file_size || file.fileSize) }}
                      <template v-if="file.md5"> · MD5: {{ file.md5 }}</template>
                    </n-text>
                  </n-space>
                </n-space>
                <n-button
                  type="primary"
                  size="small"
                  @click="handleDownload(file)"
                >
                  <template #icon>
                    <n-icon :component="DownloadIcon" />
                  </template>
                  下载
                </n-button>
              </n-space>
            </n-list-item>
          </n-list>
        </div>
      </n-collapse-transition>
    </n-space>
  </n-card>
</template>

<script setup>
import { useMessage } from "naive-ui";
import { useAppStore } from "../stores/app";
import {
  LinkOutline as LinkIcon,
  LockClosedOutline as LockIcon,
  SearchOutline as SearchIcon,
  FolderOutline as FolderIcon,
  DocumentOutline as FileIcon,
  DownloadOutline as DownloadIcon,
} from "@vicons/ionicons5";

const appStore = useAppStore();
const message = useMessage();

function onlyAlphaNum(value) {
  return /^[a-zA-Z0-9]*$/.test(value);
}

async function handleParse() {
  try {
    const files = await appStore.parseLink();
    if (files && files.length > 0) {
      message.success(`成功解析 ${files.length} 个文件`);
    } else {
      message.warning("未找到可下载的文件");
    }
  } catch (e) {
    message.error(`解析失败: ${e}`);
  }
}

async function handleDownload(file) {
  try {
    message.info("正在创建下载任务...");
    await appStore.startFileDownload(file);
    message.success("下载任务已创建");
  } catch (e) {
    message.error(`创建下载失败: ${e}`);
  }
}
</script>

<style scoped>
.link-input-card {
  border-radius: 12px;
}

.parse-result {
  margin-top: 4px;
}
</style>
