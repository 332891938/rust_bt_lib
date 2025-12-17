## rust_bt_lib

一个基于高性能BT客户端 [rqbit](https://github.com/ikatson/rqbit) 的Rust封装库，提供简单易用的API接口，支持.torrent文件和磁力链接下载。

## 特性

- 🚀 基于成熟的rqbit BT客户端
- 🦀 纯Rust实现，性能优秀
- 📦 支持.torrent文件和磁力链接
- 🎯 简单易用的API接口
- ⚡ 异步非阻塞IO
- 📊 实时下载进度监控
- 🔄 支持暂停/恢复/停止下载
- 📈 详细的统计信息
- 🔍 自动DHT网络发现

## 安装

在`Cargo.toml`中添加：

```toml
[dependencies]
rust_bt_lib = "0.1.0"
```

## 使用要求

- Rust 1.70+
- 无需安装外部BT客户端

## 快速开始

### 基本用法

```rust
use rust_bt_lib::SimpleBtClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 创建BT客户端，指定下载目录
    let client = SimpleBtClient::new("./downloads").await?;

    // 从.torrent文件添加下载
    let task_id = client.add_torrent_from_file("ubuntu.torrent", None::<&str>).await?;

    // 监控下载进度
    let monitor = rust_bt_lib::rqbit_client::ProgressMonitor::new(std::sync::Arc::new(client));
    monitor.monitor_task(&task_id).await?;

    Ok(())
}
```

### 磁力链接下载

```rust
use rust_bt_lib::SimpleBtClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = SimpleBtClient::new("./downloads").await?;

    // 从磁力链接下载
    let task_id = client.add_torrent_from_magnet(
        "magnet:?xt=urn:btih:08ada5a7a6183aae1e09d75df15b6da4f6f46d8f&dn=ubuntu-22.04.3-desktop-amd64.iso",
        None::<&str>
    ).await?;

    // 监控下载进度
    let monitor = rust_bt_lib::rqbit_client::ProgressMonitor::new(std::sync::Arc::new(client));
    monitor.monitor_task(&task_id).await?;

    Ok(())
}
```

### 批量下载和监控

```rust
use rust_bt_lib::SimpleBtClient;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Arc::new(SimpleBtClient::new("./downloads").await?);

    // 添加多个种子
    let task1 = client.add_torrent_from_file("file1.torrent", None::<&str>).await?;
    let task2 = client.add_torrent_from_magnet("magnet:?xt=urn:btih:...", None::<&str>).await?;

    // 监控所有任务
    let monitor = rust_bt_lib::rqbit_client::ProgressMonitor::new(client.clone());
    monitor.monitor_all().await?;

    Ok(())
}
```

## API文档

### SimpleBtClient

#### 创建客户端

##### 使用默认配置
```rust
let client = SimpleBtClient::new(download_dir: impl AsRef<Path>).await?;
```

##### 使用自定义配置
```rust
use rust_bt_lib::RqbitConfig;

let config = RqbitConfig {
    initial_nodes: vec![
        "router.bittorrent.com:6881".to_string(),
        "dht.transmissionbt.com:6881".to_string(),
        "router.utorrent.com:6881".to_string(),
    ],
    max_connections: 200,
    enable_dht: true,
    download_rate_limit: None,
    upload_rate_limit: Some(1024 * 1024), // 1MB/s
    ..Default::default()
};

let client = SimpleBtClient::with_config(download_dir, config).await?;
```

### RqbitConfig

```rust
pub struct RqbitConfig {
    pub initial_nodes: Vec<String>,     // 初始DHT节点列表
    pub max_connections: usize,       // 最大连接数
    pub download_rate_limit: Option<u64>, // 下载速度限制
    pub upload_rate_limit: Option<u64>,   // 上传速度限制
    pub enable_dht: bool,             // 启用DHT
    pub dht_port: Option<u16>,        // DHT端口
}
```

**默认DHT节点：**
- `router.bittorrent.com:6881`
- `dht.transmissionbt.com:6881`
- `router.utorrent.com:6881`

**额外推荐节点：**
- `dht.aelitis.com:6881`
- `dht.libtorrent.org:25401`
- `dht.openbittorrent.com:6881`
- `dht.publicbt.com:6881`

#### 使用默认配置
```rust
let client = SimpleBtClient::new(download_dir: impl AsRef<Path>).await?;
```

#### 使用自定义配置
```rust
use rust_bt_lib::RqbitConfig;

let config = RqbitConfig {
    // 添加多个初始DHT节点，加快网络发现
    initial_nodes: vec![
        "router.bittorrent.com:6881".to_string(),
        "dht.transmissionbt.com:6881".to_string(),
        "router.utorrent.com:6881".to_string(),
    ],
    max_connections: 200,
    enable_dht: true,
    download_rate_limit: None, // 不限制下载速度
    upload_rate_limit: Some(1024 * 1024), // 限制上传速度为1MB/s
    ..Default::default()
};

let client = SimpleBtClient::with_config(download_dir, config).await?;
```

#### 添加种子

```rust
// 从.torrent文件
let task_id = client.add_torrent_from_file(
    torrent_path: impl AsRef<Path>,
    download_dir: Option<impl AsRef<Path>>
).await?;

// 从磁力链接
let task_id = client.add_torrent_from_magnet(
    magnet_link: &str,
    download_dir: Option<impl AsRef<Path>>
).await?;
```

#### 任务管理

```rust
// 获取所有任务
let tasks = client.get_all_tasks().await?;

// 获取单个任务
let task = client.get_task(task_id: &str).await?;

// 暂停任务
client.pause_task(task_id: &str).await?;

// 恢复任务
client.resume_task(task_id: &str).await?;

// 移除任务
client.remove_task(task_id: &str, delete_files: bool).await?;
```

### DownloadTask

```rust
pub struct DownloadTask {
    pub id: String,           // 任务ID
    pub name: String,         // 任务名称
    pub status: TorrentStatus, // 任务状态
    pub progress: f64,        // 下载进度 (0.0-1.0)
    pub download_speed: u64,  // 下载速度 (bytes/sec)
    pub upload_speed: u64,    // 上传速度 (bytes/sec)
    pub total_size: u64,      // 总大小 (bytes)
    pub downloaded: u64,      // 已下载 (bytes)
    pub uploaded: u64,        // 已上传 (bytes)
    pub peers: u32,           // 对等节点数量
    pub save_path: PathBuf,   // 保存路径
}
```

### TorrentStatus

```rust
pub enum TorrentStatus {
    Downloading,  // 下载中
    Seeding,      // 做种中
    Paused,       // 已暂停
    Stopped,      // 已停止
    Error,        // 错误状态
    Checking,     // 检查中
}
```

### ProgressMonitor

```rust
let monitor = ProgressMonitor::new(client.clone());

// 监控单个任务
monitor.monitor_task(task_id: &str).await?;

// 监控所有任务
monitor.monitor_all().await?;
```

## 运行示例

1. 直接运行示例（无需额外配置）：

```bash
cd rust_bt_lib
cargo run --example rqbit_download
```

2. 运行自定义配置示例：

```bash
cargo run --example config_example
```

## 注意事项

1. **网络环境**：某些网络可能限制BT流量
2. **种子健康度**：确保种子有足够多的做种者
3. **防火墙设置**：确保BT端口开放
4. **权限问题**：确保下载目录有写入权限
5. **DHT网络**：磁力链接需要DHT网络支持，可能需要一些时间获取元数据

## 技术实现

本库基于高性能的rqbit BT客户端：

- **成熟稳定**：rqbit是功能完整的BT客户端，支持所有标准BT协议
- **性能优秀**：使用Rust异步IO，性能优异
- **DHT支持**：自动DHT网络发现，支持磁力链接
- **WebUI支持**：rqbit自带Web管理界面（http://localhost:3030）
- **种子管理**：完整的种子生命周期管理

## 许可证

MIT License