# 网盘高速下载器

基于 Tauri 2 + Rust + Vue 3 构建的桌面多线程下载管理器应用。

## 技术栈

| 层级 | 技术 | 版本 | 说明 |
|------|------|------|------|
| **桌面框架** | Tauri | 2.x | 轻量级跨平台桌面应用框架，替代 Electron |
| **后端语言** | Rust | 2021 Edition | 高性能系统级语言，负责核心下载引擎 |
| **前端框架** | Vue 3 | 3.4+ | 渐进式 JavaScript 框架，Composition API |
| **UI 组件库** | Naive UI | 2.38+ | Vue 3 全量 TypeScript 组件库 |
| **状态管理** | Pinia | 2.1+ | Vue 官方推荐的状态管理方案 |
| **构建工具** | Vite | 5.x | 下一代前端构建工具 |
| **HTTP 客户端** | reqwest | 0.12+ | Rust 异步 HTTP 客户端（支持流式传输） |
| **异步运行时** | Tokio | 1.x | Rust 异步运行时，多线程调度 |
| **序列化** | serde / serde_json | 1.x | Rust 序列化/反序列化框架 |

## 功能特性

- ✅ 分享链接解析（支持提取码）
- ✅ 多核多线程分块下载
- ✅ 实时下载进度条 + 速度显示
- ✅ 暂停 / 恢复 / 取消下载
- ✅ 断点续传
- ✅ 自动合并分块文件
- ✅ 深色主题 UI
- ✅ 跨平台支持（Windows / macOS / Linux）

## 项目结构

```
baidu-pan-downloader/
├── src/                          # Vue 前端源码
│   ├── main.js                   # 应用入口
│   ├── App.vue                   # 根组件（布局 + 主题）
│   ├── components/
│   │   ├── LinkInput.vue         # 链接输入 + 密码 + 解析
│   │   └── DownloadList.vue      # 下载任务列表 + 进度条
│   └── stores/
│       └── app.js                # Pinia 全局状态管理
├── src-tauri/                    # Rust 后端源码
│   ├── Cargo.toml                # Rust 依赖配置
│   ├── tauri.conf.json           # Tauri 应用配置
│   ├── build.rs                  # 构建脚本
│   └── src/
│       ├── main.rs               # Tauri 入口 + 命令注册
│       └── downloader.rs         # 多线程下载引擎核心
├── index.html                    # HTML 入口
├── package.json                  # Node.js 依赖
└── vite.config.js                # Vite 配置
```

## 架构设计

### 前端 (Vue 3 + Naive UI)
- **LinkInput 组件**: 负责分享链接输入、提取码输入、线程数配置、保存路径设置
- **DownloadList 组件**: 展示下载任务列表，每个任务包含进度条、速度、操作按钮
- **Pinia Store**: 管理全局状态（任务列表、解析结果、系统信息），封装所有 Tauri IPC 调用

### 后端 (Rust + Tauri)
- **DownloadEngine**: 核心下载引擎
  - 分块策略: 根据文件大小和线程数均分下载区间
  - 每个分块独立 HTTP Range 请求
  - 临时文件存储分块，完成后合并
  - 原子计数器追踪总进度和速度
- **Tauri Commands**: 通过 IPC 暴露给前端调用的命令接口

### 下载流程
```
用户输入链接 → 解析链接 → 获取文件信息 → 创建下载任务
→ 分块计算 → 多线程并发下载 → 进度实时上报 → 合并分块 → 完成
```

## 快速开始

### 环境要求
- Node.js >= 18
- Rust >= 1.70
- Tauri CLI 2.x

### 安装依赖

```bash
# 安装前端依赖
npm install

# 安装 Tauri CLI（如未安装）
cargo install tauri-cli --version "^2.0"
```

### 开发模式

```bash
npm run tauri dev
```

### 构建发布

```bash
npm run tauri build
```

## 注意事项

1. **链接解析**: `parse_share_link` 函数目前返回模拟数据，实际使用需要对接百度网盘 API（需要自行实现具体的 API 调用逻辑）
2. **下载限速**: 百度网盘对非会员用户有速度限制，本工具通过多线程分块下载来最大化利用带宽
3. **Cookie 管理**: 如需下载需要登录的资源，需要额外实现 Cookie/Token 管理