pub mod downloader;

use downloader::{DownloadEngine, DownloadStatus, ParsedFileInfo};
use std::sync::Arc;
use tauri::State;
use tokio::sync::Mutex;

/// 应用全局状态
pub struct AppState {
    pub engine: Arc<Mutex<DownloadEngine>>,
}

/// 初始化应用状态
pub fn init_state() -> AppState {
    AppState {
        engine: Arc::new(Mutex::new(DownloadEngine::new())),
    }
}

// ============ Tauri 命令 ============

/// 解析百度网盘分享链接
#[tauri::command]
async fn parse_share_link(
    state: State<'_, AppState>,
    share_url: String,
    password: Option<String>,
) -> Result<Vec<ParsedFileInfo>, String> {
    let engine = state.engine.lock().await;
    engine.parse_share_link(&share_url, password.as_deref()).await
}

/// 创建下载任务
#[tauri::command]
async fn create_download_task(
    state: State<'_, AppState>,
    url: String,
    filename: String,
    save_path: String,
    file_size: u64,
    thread_count: Option<u32>,
    share_password: Option<String>,
) -> Result<String, String> {
    let engine = state.engine.lock().await;
    let threads = thread_count.unwrap_or(8); // 默认8线程
    engine.create_task(url, filename, save_path, file_size, threads, share_password).await
}

/// 启动下载
#[tauri::command]
async fn start_download(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), String> {
    let engine = state.engine.lock().await;
    engine.start_download(&task_id).await
}

/// 暂停下载
#[tauri::command]
async fn pause_download(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), String> {
    let engine = state.engine.lock().await;
    engine.pause_download(&task_id).await
}

/// 恢复下载
#[tauri::command]
async fn resume_download(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), String> {
    let engine = state.engine.lock().await;
    engine.resume_download(&task_id).await
}

/// 取消下载
#[tauri::command]
async fn cancel_download(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), String> {
    let engine = state.engine.lock().await;
    engine.cancel_download(&task_id).await
}

/// 获取任务状态
#[tauri::command]
async fn get_task_status(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<downloader::DownloadTask, String> {
    let engine = state.engine.lock().await;
    engine.get_task_status(&task_id).await
}

/// 获取所有任务
#[tauri::command]
async fn get_all_tasks(
    state: State<'_, AppState>,
) -> Result<Vec<downloader::DownloadTask>, String> {
    let engine = state.engine.lock().await;
    Ok(engine.get_all_tasks().await)
}

/// 删除任务
#[tauri::command]
async fn remove_task(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), String> {
    let engine = state.engine.lock().await;
    engine.remove_task(&task_id).await
}

/// 选择保存目录
#[tauri::command]
async fn select_save_dir() -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    // 返回默认下载目录
    let home = dirs::download_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_default();
    Ok(Some(home.to_string_lossy().to_string()))
}

/// 获取系统信息（CPU核心数等）
#[tauri::command]
async fn get_system_info() -> Result<SystemInfo, String> {
    Ok(SystemInfo {
        cpu_cores: num_cpus::get(),
        os: std::env::consts::OS.to_string(),
    })
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SystemInfo {
    pub cpu_cores: usize,
    pub os: String,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(init_state())
        .invoke_handler(tauri::generate_handler![
            parse_share_link,
            create_download_task,
            start_download,
            pause_download,
            resume_download,
            cancel_download,
            get_task_status,
            get_all_tasks,
            remove_task,
            select_save_dir,
            get_system_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
