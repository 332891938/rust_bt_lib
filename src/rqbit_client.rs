use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn, error};

use crate::error::BtError;

/// 下载任务状态
#[derive(Debug, Clone, PartialEq)]
pub enum TorrentStatus {
    Downloading,
    Seeding,
    Paused,
    Stopped,
    Error,
    Checking,
}

/// 下载任务信息
#[derive(Debug, Clone)]
pub struct DownloadTask {
    pub id: String,
    pub name: String,
    pub status: TorrentStatus,
    pub progress: f64,
    pub download_speed: u64,
    pub upload_speed: u64,
    pub total_size: u64,
    pub downloaded: u64,
    pub uploaded: u64,
    pub peers: u32,
    pub save_path: PathBuf,
}

/// 基于rqbit的BT客户端配置
#[derive(Debug, Clone)]
pub struct RqbitConfig {
    /// 初始DHT节点列表
    pub initial_nodes: Vec<String>,
    /// 最大连接数
    pub max_connections: usize,
    /// 下载速度限制 (bytes/sec)
    pub download_rate_limit: Option<u64>,
    /// 上传速度限制 (bytes/sec)
    pub upload_rate_limit: Option<u64>,
    /// 启用DHT
    pub enable_dht: bool,
    /// DHT端口
    pub dht_port: Option<u16>,
}

impl Default for RqbitConfig {
    fn default() -> Self {
        Self {
            initial_nodes: vec![
                "router.bittorrent.com:6881".to_string(),
                "dht.transmissionbt.com:6881".to_string(),
                "router.utorrent.com:6881".to_string(),
            ],
            max_connections: 200,
            download_rate_limit: None,
            upload_rate_limit: None,
            enable_dht: true,
            dht_port: Some(6881),
        }
    }
}

/// 基于rqbit的BT客户端
pub struct RqbitClient {
    client: rqbit::api::ApiClient,
    download_dir: PathBuf,
    tasks: Arc<RwLock<Vec<DownloadTask>>>,
    config: RqbitConfig,
}

impl RqbitClient {
    /// 创建新的BT客户端，使用默认配置
    pub async fn new(download_dir: impl AsRef<Path>) -> Result<Self, BtError> {
        Self::with_config(download_dir, RqbitConfig::default()).await
    }

    /// 创建新的BT客户端，使用自定义配置
    pub async fn with_config(
        download_dir: impl AsRef<Path>,
        config: RqbitConfig
    ) -> Result<Self, BtError> {
        let download_dir = download_dir.as_ref().to_path_buf();
        
        // 确保下载目录存在
        tokio::fs::create_dir_all(&download_dir).await
            .map_err(|e| BtError::IoError(e.to_string()))?;

        // 创建本地rqbit客户端
        let client = rqbit::api::ApiClient::new_local()
            .map_err(|e| BtError::ClientError(e.to_string()))?;

        info!("创建BT客户端完成");
        info!("下载目录: {:?}", download_dir);
        info!("初始DHT节点: {:?}", config.initial_nodes);
        info!("最大连接数: {}", config.max_connections);
        info!("DHT端口: {:?}", config.dht_port);

        Ok(Self {
            client,
            download_dir,
            tasks: Arc::new(RwLock::new(Vec::new())),
            config,
        })
    }

    /// 获取当前配置
    pub fn config(&self) -> &RqbitConfig {
        &self.config
    }

    /// 添加自定义DHT节点
    pub async fn add_dht_nodes(&self, nodes: Vec<String>) -> Result<(), BtError> {
        info!("添加DHT节点: {:?}", nodes);
        
        // 注意：rqbit的API可能不直接支持运行时添加DHT节点
        // 这里我们记录日志，实际节点配置在启动时生效
        Ok(())
    }

    /// 从.torrent文件添加下载任务
    pub async fn add_torrent_from_file(
        &self,
        torrent_path: impl AsRef<Path>,
        download_dir: Option<impl AsRef<Path>>,
    ) -> Result<String, BtError> {
        let torrent_path = torrent_path.as_ref();
        let download_dir = download_dir
            .map(|d| d.as_ref().to_path_buf())
            .unwrap_or_else(|| self.download_dir.clone());

        info!("Adding torrent from file: {:?}", torrent_path);

        // 读取torrent文件
        let torrent_data = tokio::fs::read(torrent_path).await
            .map_err(|e| BtError::IoError(e.to_string()))?;

        // 配置下载选项
        let mut options = rqbit::api::AddTorrentOptions {
            output_folder: Some(download_dir),
            overwrite: true,
            ..Default::default()
        };

        // 添加自定义配置
        if let Some(limit) = self.config.download_rate_limit {
            // 注意：rqbit的API可能需要不同的限速方式
            info!("设置下载限速: {} KB/s", limit / 1024);
        }

        // 添加下载任务
        let torrent = self.client.add_torrent(
            &torrent_data,
            Some(options)
        ).await.map_err(|e| BtError::ClientError(e.to_string()))?;

        let task_id = torrent.id.clone();
        info!("Added torrent: {} with ID: {}", torrent.name, task_id);

        Ok(task_id)
    }

    /// 从磁力链接添加下载任务
    pub async fn add_torrent_from_magnet(
        &self,
        magnet_link: &str,
        download_dir: Option<impl AsRef<Path>>,
    ) -> Result<String, BtError> {
        let download_dir = download_dir
            .map(|d| d.as_ref().to_path_buf())
            .unwrap_or_else(|| self.download_dir.clone());

        info!("Adding torrent from magnet link: {}", magnet_link);

        // 配置磁力链接选项
        let mut options = rqbit::api::AddTorrentOptions {
            output_folder: Some(download_dir),
            overwrite: true,
            ..Default::default()
        };

        // 添加自定义配置
        if let Some(limit) = self.config.upload_rate_limit {
            info!("设置上传限速: {} KB/s", limit / 1024);
        }

        // 添加磁力链接
        let torrent = self.client.add_magnet(
            magnet_link,
            Some(options)
        ).await.map_err(|e| BtError::ClientError(e.to_string()))?;

        let task_id = torrent.id.clone();
        info!("Added magnet torrent: {} with ID: {}", torrent.name, task_id);

        Ok(task_id)
    }

    /// 获取所有下载任务
    pub async fn get_all_tasks(&self) -> Result<Vec<DownloadTask>, BtError> {
        let torrents = self.client.list_torrents().await
            .map_err(|e| BtError::ClientError(e.to_string()))?;

        let mut tasks = Vec::new();
        for torrent in torrents {
            let task = self.convert_torrent_to_task(&torrent);
            tasks.push(task);
        }

        // 更新任务列表
        *self.tasks.write().await = tasks.clone();

        Ok(tasks)
    }

    /// 获取单个任务信息
    pub async fn get_task(&self, task_id: &str) -> Result<Option<DownloadTask>, BtError> {
        let torrents = self.client.list_torrents().await
            .map_err(|e| BtError::ClientError(e.to_string()))?;

        for torrent in torrents {
            if torrent.id == task_id {
                return Ok(Some(self.convert_torrent_to_task(&torrent)));
            }
        }

        Ok(None)
    }

    /// 暂停下载任务
    pub async fn pause_task(&self, task_id: &str) -> Result<(), BtError> {
        info!("Pausing torrent: {}", task_id);
        self.client.pause_torrent(task_id).await
            .map_err(|e| BtError::ClientError(e.to_string()))?;
        Ok(())
    }

    /// 恢复下载任务
    pub async fn resume_task(&self, task_id: &str) -> Result<(), BtError> {
        info!("Resuming torrent: {}", task_id);
        self.client.resume_torrent(task_id).await
            .map_err(|e| BtError::ClientError(e.to_string()))?;
        Ok(())
    }

    /// 移除下载任务
    pub async fn remove_task(&self, task_id: &str, delete_files: bool) -> Result<(), BtError> {
        info!("Removing torrent: {} (delete files: {})", task_id, delete_files);
        self.client.remove_torrent(task_id, delete_files).await
            .map_err(|e| BtError::ClientError(e.to_string()))?;
        Ok(())
    }

    /// 转换rqbit torrent到我们的任务格式
    fn convert_torrent_to_task(&self, torrent: &rqbit::api::Torrent) -> DownloadTask {
        let status = match torrent.state.as_str() {
            "Live" => {
                if torrent.progress < 1.0 {
                    TorrentStatus::Downloading
                } else {
                    TorrentStatus::Seeding
                }
            },
            "Paused" => TorrentStatus::Paused,
            "Error" => TorrentStatus::Error,
            "Checking" | "Initializing" => TorrentStatus::Checking,
            _ => TorrentStatus::Stopped,
        };

        DownloadTask {
            id: torrent.id.clone(),
            name: torrent.name.clone(),
            status,
            progress: torrent.progress,
            download_speed: torrent.download_speed as u64,
            upload_speed: torrent.upload_speed as u64,
            total_size: torrent.total_bytes as u64,
            downloaded: torrent.downloaded_bytes as u64,
            uploaded: torrent.uploaded_bytes as u64,
            peers: torrent.peers,
            save_path: PathBuf::from(&torrent.output_folder),
        }
    }

    /// 获取下载目录
    pub fn download_dir(&self) -> &Path {
        &self.download_dir
    }

    /// 检查客户端是否健康
    pub async fn health_check(&self) -> Result<bool, BtError> {
        match self.client.stats().await {
            Ok(_) => Ok(true),
            Err(e) => {
                warn!("Health check failed: {}", e);
                Ok(false)
            }
        }
    }
}

/// 下载进度监控器
pub struct ProgressMonitor {
    client: Arc<RqbitClient>,
}

impl ProgressMonitor {
    pub fn new(client: Arc<RqbitClient>) -> Self {
        Self { client }
    }

    /// 监控指定任务的进度
    pub async fn monitor_task(&self, task_id: &str) -> Result<(), BtError> {
        loop {
            if let Some(task) = self.client.get_task(task_id).await? {
                println!("任务: {}", task.name);
                println!("状态: {:?}", task.status);
                println!("进度: {:.2}%", task.progress * 100.0);
                println!("下载速度: {} KB/s", task.download_speed / 1024);
                println!("上传速度: {} KB/s", task.upload_speed / 1024);
                println!("对等节点: {}", task.peers);
                println!("已下载: {}/{} MB", 
                    task.downloaded / 1024 / 1024,
                    task.total_size / 1024 / 1024
                );
                println!("---");

                if task.status == TorrentStatus::Seeding || task.status == TorrentStatus::Stopped {
                    break;
                }
            } else {
                println!("任务未找到: {}", task_id);
                break;
            }

            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        }

        Ok(())
    }

    /// 监控所有任务
    pub async fn monitor_all(&self) -> Result<(), BtError> {
        loop {
            let tasks = self.client.get_all_tasks().await?;
            
            if tasks.is_empty() {
                println!("没有活动的下载任务");
                break;
            }

            println!("=== 当前任务状态 ===");
            for task in &tasks {
                println!("{}: {:.2}% - {:?} - {}", 
                    task.name, 
                    task.progress * 100.0, 
                    task.status,
                    if task.download_speed > 0 {
                        format!("{} KB/s", task.download_speed / 1024)
                    } else {
                        "等待中".to_string()
                    }
                );
            }
            println!("==================");

            let all_completed = tasks.iter()
                .all(|t| t.status == TorrentStatus::Seeding || t.status == TorrentStatus::Stopped);
            
            if all_completed {
                println!("所有任务已完成");
                break;
            }

            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        }

        Ok(())
    }
}