use std::fs::{self, File, OpenOptions};
use std::io::{self, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::Mutex;
use futures_util::StreamExt;

/// 下载任务状态
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DownloadStatus {
    Pending,
    Parsing,
    Downloading,
    Paused,
    Completed,
    Failed(String),
    Merging,
}

/// 下载任务信息
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DownloadTask {
    pub id: String,
    pub url: String,
    pub filename: String,
    pub save_path: String,
    pub file_size: u64,
    pub downloaded_size: u64,
    pub status: DownloadStatus,
    pub thread_count: u32,
    pub speed: f64,          // bytes/s
    pub progress: f64,       // 0.0 - 100.0
    pub share_password: Option<String>,
    pub created_at: String,
}

/// 分块下载信息
#[derive(Debug, Clone)]
struct ChunkInfo {
    index: usize,
    start: u64,
    end: u64,
    downloaded: u64,
}

/// 多线程下载引擎
pub struct DownloadEngine {
    client: reqwest::Client,
    tasks: Arc<Mutex<std::collections::HashMap<String, Arc<DownloadTaskState>>>>,
}

struct DownloadTaskState {
    task: Mutex<DownloadTask>,
    cancel_flag: AtomicBool,
    pause_flag: AtomicBool,
    total_downloaded: AtomicU64,
    speed_counter: AtomicU64,
}

impl DownloadEngine {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .cookie_store(true)
            .pool_max_idle_per_host(16)
            .timeout(std::time::Duration::from_secs(30))
            .connect_timeout(std::time::Duration::from_secs(10))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            tasks: Arc::new(Mutex::new(std::collections::HashMap::new())),
        }
    }

    /// 解析百度网盘分享链接，提取文件信息
    /// 注意：实际百度网盘API需要用户自行实现具体逻辑
    pub async fn parse_share_link(
        &self,
        share_url: &str,
        password: Option<&str>,
    ) -> Result<Vec<ParsedFileInfo>, String> {
        // 验证链接格式
        if !share_url.contains("pan.baidu.com") && !share_url.contains("baidu.com") {
            return Err("无效的百度网盘链接".to_string());
        }

        // TODO: 这里需要对接实际的百度网盘API
        // 目前返回模拟数据用于演示架构
        // 实际实现需要:
        // 1. 通过分享链接获取 share_id
        // 2. 使用密码(如果有)验证分享
        // 3. 获取文件列表和下载链接
        // 4. 可能需要用户登录获取Cookie

        let file_info = ParsedFileInfo {
            file_name: "示例文件.zip".to_string(),
            file_size: 104857600, // 100MB
            file_path: "/示例文件.zip".to_string(),
            fs_id: 123456789,
            is_dir: false,
            md5: "abc123def456".to_string(),
            download_url: share_url.to_string(),
        };

        Ok(vec![file_info])
    }

    /// 创建下载任务
    pub async fn create_task(
        &self,
        url: String,
        filename: String,
        save_path: String,
        file_size: u64,
        thread_count: u32,
        share_password: Option<String>,
    ) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

        let task = DownloadTask {
            id: id.clone(),
            url,
            filename,
            save_path,
            file_size,
            downloaded_size: 0,
            status: DownloadStatus::Pending,
            thread_count,
            speed: 0.0,
            progress: 0.0,
            share_password,
            created_at: now,
        };

        let state = Arc::new(DownloadTaskState {
            task: Mutex::new(task),
            cancel_flag: AtomicBool::new(false),
            pause_flag: AtomicBool::new(false),
            total_downloaded: AtomicU64::new(0),
            speed_counter: AtomicU64::new(0),
        });

        self.tasks.lock().await.insert(id.clone(), state);
        Ok(id)
    }

    /// 启动多线程下载
    pub async fn start_download(&self, task_id: &str) -> Result<(), String> {
        let tasks = self.tasks.lock().await;
        let state = tasks.get(task_id)
            .ok_or("任务不存在")?
            .clone();
        drop(tasks);

        // 更新状态
        {
            let mut task = state.task.lock().await;
            task.status = DownloadStatus::Downloading;
        }

        let client = self.client.clone();
        let state_clone = state.clone();
        let task_id_owned = task_id.to_string();

        tokio::spawn(async move {
            if let Err(e) = Self::download_file(client, state_clone.clone()).await {
                let mut task = state_clone.task.lock().await;
                task.status = DownloadStatus::Failed(e);
            }
        });

        Ok(())
    }

    /// 核心多线程下载逻辑
    async fn download_file(
        client: reqwest::Client,
        state: Arc<DownloadTaskState>,
    ) -> Result<(), String> {
        let task = state.task.lock().await.clone();
        let file_size = task.file_size;
        let thread_count = task.thread_count;
        let url = task.url.clone();
        let save_path = task.save_path.clone();
        let filename = task.filename.clone();
        drop(task);

        // 创建保存目录
        let save_dir = PathBuf::from(&save_path);
        fs::create_dir_all(&save_dir).map_err(|e| format!("创建目录失败: {}", e))?;

        let file_path = save_dir.join(&filename);

        // 如果文件已存在，获取已下载大小
        let existing_size = if file_path.exists() {
            fs::metadata(&file_path).map(|m| m.len()).unwrap_or(0)
        } else {
            0
        };

        if existing_size >= file_size && file_size > 0 {
            let mut task = state.task.lock().await;
            task.status = DownloadStatus::Completed;
            task.progress = 100.0;
            task.downloaded_size = file_size;
            return Ok(());
        }

        // 计算分块
        let actual_start = existing_size;
        let remaining = file_size - actual_start;
        let chunk_size = remaining / thread_count as u64;
        let mut chunks = Vec::new();

        for i in 0..thread_count {
            let start = actual_start + i as u64 * chunk_size;
            let end = if i == thread_count - 1 {
                file_size - 1
            } else {
                actual_start + (i as u64 + 1) * chunk_size - 1
            };
            chunks.push(ChunkInfo {
                index: i as usize,
                start,
                end,
                downloaded: 0,
            });
        }

        // 创建临时分块文件
        let temp_dir = save_dir.join(".temp");
        fs::create_dir_all(&temp_dir).map_err(|e| format!("创建临时目录失败: {}", e))?;

        // 启动速度监控
        let speed_state = state.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                let prev = speed_state.speed_counter.swap(0, Ordering::Relaxed);
                let mut task = speed_state.task.lock().await;
                task.speed = prev as f64;
                if task.status != DownloadStatus::Downloading {
                    break;
                }
            }
        });

        // 多线程下载每个分块
        let mut handles = Vec::new();
        for chunk in chunks {
            let client = client.clone();
            let url = url.clone();
            let temp_path = temp_dir.join(format!("chunk_{}", chunk.index));
            let state = state.clone();

            let handle = tokio::spawn(async move {
                Self::download_chunk(client, &url, chunk, &temp_path, state).await
            });
            handles.push(handle);
        }

        // 等待所有分块下载完成
        let mut has_error = false;
        for handle in handles {
            if let Err(e) = handle.await {
                has_error = true;
                eprintln!("分块下载失败: {}", e);
            }
        }

        if state.cancel_flag.load(Ordering::Relaxed) {
            let mut task = state.task.lock().await;
            task.status = DownloadStatus::Failed("下载已取消".to_string());
            return Err("下载已取消".to_string());
        }

        if has_error {
            let mut task = state.task.lock().await;
            task.status = DownloadStatus::Failed("部分分块下载失败".to_string());
            return Err("部分分块下载失败".to_string());
        }

        // 合并分块
        {
            let mut task = state.task.lock().await;
            task.status = DownloadStatus::Merging;
        }

        Self::merge_chunks(&temp_dir, &file_path, thread_count, actual_start).await?;

        // 清理临时文件
        let _ = fs::remove_dir_all(&temp_dir);

        // 更新完成状态
        {
            let mut task = state.task.lock().await;
            task.status = DownloadStatus::Completed;
            task.progress = 100.0;
            task.downloaded_size = task.file_size;
            task.speed = 0.0;
        }

        Ok(())
    }

    /// 下载单个分块
    async fn download_chunk(
        client: reqwest::Client,
        url: &str,
        chunk: ChunkInfo,
        temp_path: &PathBuf,
        state: Arc<DownloadTaskState>,
    ) -> Result<(), String> {
        // 检查是否已有部分下载
        let existing_size = if temp_path.exists() {
            fs::metadata(temp_path).map(|m| m.len()).unwrap_or(0)
        } else {
            0
        };

        let range_start = chunk.start + existing_size;
        let range_end = chunk.end;

        if range_start > range_end {
            return Ok(());
        }

        let range_header = format!("bytes={}-{}", range_start, range_end);

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(temp_path)
            .map_err(|e| format!("创建分块文件失败: {}", e))?;

        let response = client
            .get(url)
            .header("Range", &range_header)
            .send()
            .await
            .map_err(|e| format!("请求失败: {}", e))?;

        if !response.status().is_success() && response.status().as_u16() != 206 {
            return Err(format!("HTTP错误: {}", response.status()));
        }

        let mut stream = response.bytes_stream();
        let mut chunk_downloaded = existing_size;

        while let Some(chunk_data) = stream.next().await {
            // 检查暂停标志
            if state.pause_flag.load(Ordering::Relaxed) {
                // 等待恢复
                while state.pause_flag.load(Ordering::Relaxed) {
                    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                }
            }

            // 检查取消标志
            if state.cancel_flag.load(Ordering::Relaxed) {
                return Err("下载已取消".to_string());
            }

            let data = chunk_data.map_err(|e| format!("读取数据失败: {}", e))?;
            file.write_all(&data).map_err(|e| format!("写入文件失败: {}", e))?;
            chunk_downloaded += data.len() as u64;

            // 更新进度
            let total = state.total_downloaded.fetch_add(data.len() as u64, Ordering::Relaxed);
            state.speed_counter.fetch_add(data.len() as u64, Ordering::Relaxed);

            // 更新任务进度
            let mut task = state.task.lock().await;
            task.downloaded_size = total + data.len() as u64;
            if task.file_size > 0 {
                task.progress = (task.downloaded_size as f64 / task.file_size as f64) * 100.0;
            }
        }

        Ok(())
    }

    /// 合并所有分块文件
    async fn merge_chunks(
        temp_dir: &PathBuf,
        output_path: &PathBuf,
        thread_count: u32,
        skip_bytes: u64,
    ) -> Result<(), String> {
        let mut output = if skip_bytes > 0 && output_path.exists() {
            OpenOptions::new()
                .append(true)
                .open(output_path)
                .map_err(|e| format!("打开输出文件失败: {}", e))?
        } else {
            File::create(output_path).map_err(|e| format!("创建输出文件失败: {}", e))?
        };

        for i in 0..thread_count {
            let chunk_path = temp_dir.join(format!("chunk_{}", i));
            if chunk_path.exists() {
                let mut chunk_file = File::open(&chunk_path)
                    .map_err(|e| format!("打开分块文件失败: {}", e))?;
                io::copy(&mut chunk_file, &mut output)
                    .map_err(|e| format!("合并分块失败: {}", e))?;
            }
        }

        output.flush().map_err(|e| format!("刷新文件失败: {}", e))?;
        Ok(())
    }

    /// 暂停下载
    pub async fn pause_download(&self, task_id: &str) -> Result<(), String> {
        let tasks = self.tasks.lock().await;
        let state = tasks.get(task_id).ok_or("任务不存在")?;
        state.pause_flag.store(true, Ordering::Relaxed);
        let mut task = state.task.lock().await;
        task.status = DownloadStatus::Paused;
        Ok(())
    }

    /// 恢复下载
    pub async fn resume_download(&self, task_id: &str) -> Result<(), String> {
        let tasks = self.tasks.lock().await;
        let state = tasks.get(task_id).ok_or("任务不存在")?;
        state.pause_flag.store(false, Ordering::Relaxed);
        let mut task = state.task.lock().await;
        task.status = DownloadStatus::Downloading;
        Ok(())
    }

    /// 取消下载
    pub async fn cancel_download(&self, task_id: &str) -> Result<(), String> {
        let tasks = self.tasks.lock().await;
        let state = tasks.get(task_id).ok_or("任务不存在")?;
        state.cancel_flag.store(true, Ordering::Relaxed);
        state.pause_flag.store(false, Ordering::Relaxed);
        Ok(())
    }

    /// 获取任务状态
    pub async fn get_task_status(&self, task_id: &str) -> Result<DownloadTask, String> {
        let tasks = self.tasks.lock().await;
        let state = tasks.get(task_id).ok_or("任务不存在")?;
        let task = state.task.lock().await;
        Ok(task.clone())
    }

    /// 获取所有任务
    pub async fn get_all_tasks(&self) -> Vec<DownloadTask> {
        let tasks = self.tasks.lock().await;
        let mut result = Vec::new();
        for state in tasks.values() {
            let task = state.task.lock().await;
            result.push(task.clone());
        }
        result
    }

    /// 删除任务
    pub async fn remove_task(&self, task_id: &str) -> Result<(), String> {
        let mut tasks = self.tasks.lock().await;
        tasks.remove(task_id).ok_or("任务不存在")?;
        Ok(())
    }
}

/// 解析后的文件信息
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ParsedFileInfo {
    pub file_name: String,
    pub file_size: u64,
    pub file_path: String,
    pub fs_id: u64,
    pub is_dir: bool,
    pub md5: String,
    pub download_url: String,
}

/// 格式化文件大小
pub fn format_file_size(size: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;

    if size >= GB {
        format!("{:.2} GB", size as f64 / GB as f64)
    } else if size >= MB {
        format!("{:.2} MB", size as f64 / MB as f64)
    } else if size >= KB {
        format!("{:.2} KB", size as f64 / KB as f64)
    } else {
        format!("{} B", size)
    }
}

/// 格式化下载速度
pub fn format_speed(speed: f64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * KB;

    if speed >= MB {
        format!("{:.2} MB/s", speed / MB)
    } else if speed >= KB {
        format!("{:.2} KB/s", speed / KB)
    } else {
        format!("{:.0} B/s", speed)
    }
}
