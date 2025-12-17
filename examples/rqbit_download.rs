use std::path::Path;
use std::sync::Arc;
use rust_bt_lib::SimpleBtClient;
use tracing::{info, error};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 初始化日志
    tracing_subscriber::fmt::init();

    // 创建自定义配置
    let config = rust_bt_lib::RqbitConfig {
        initial_nodes: vec![
            "router.bittorrent.com:6881".to_string(),
            "dht.transmissionbt.com:6881".to_string(),
            "router.utorrent.com:6881".to_string(),
            "dht.aelitis.com:6881".to_string(),
            "dht.libtorrent.org:25401".to_string(),
        ],
        max_connections: 200,
        enable_dht: true,
        dht_port: Some(6881),
        ..Default::default()
    };

    // 创建BT客户端
    let download_dir = "./downloads";
    let client = Arc::new(SimpleBtClient::with_config(download_dir, config).await?);

    println!("🚀 Rqbit BT客户端已启动");
    println!("下载目录: {}", client.download_dir().display());

    // 示例：从.torrent文件下载
    if let Err(e) = download_from_torrent_file(&client).await {
        error!("下载失败: {}", e);
    }

    // 示例：从磁力链接下载
    if let Err(e) = download_from_magnet(&client).await {
        error!("磁力链接下载失败: {}", e);
    }

    // 示例：监控所有任务
    if let Err(e) = monitor_all_tasks(&client).await {
        error!("监控失败: {}", e);
    }

    Ok(())
}

/// 从.torrent文件下载的示例
async fn download_from_torrent_file(client: &Arc<SimpleBtClient>) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n📁 从.torrent文件下载示例");
    
    // 注意：请替换为实际的.torrent文件路径
    let torrent_file = "example.torrent";
    
    if !Path::new(torrent_file).exists() {
        println!("跳过.torrent文件下载示例 - 文件不存在: {}", torrent_file);
        return Ok(());
    }

    match client.add_torrent_from_file(torrent_file, None::<&str>).await {
        Ok(task_id) => {
            info!("成功添加种子任务: {}", task_id);
            
            // 监控下载进度
            let monitor = rust_bt_lib::rqbit_client::ProgressMonitor::new(client.clone());
            monitor.monitor_task(&task_id).await?;
        }
        Err(e) => error!("添加种子失败: {}", e),
    }

    Ok(())
}

/// 从磁力链接下载的示例
async fn download_from_magnet(client: &Arc<SimpleBtClient>) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n🧲 从磁力链接下载示例");
    
    // 这是一个Ubuntu 22.04的磁力链接作为示例
    let magnet_link = "magnet:?xt=urn:btih:08ada5a7a6183aae1e09d75df15b6da4f6f46d8f&dn=ubuntu-22.04.3-desktop-amd64.iso";
    
    println!("使用磁力链接: {}", magnet_link);

    match client.add_torrent_from_magnet(magnet_link, None::<&str>).await {
        Ok(task_id) => {
            info!("成功添加磁力链接任务: {}", task_id);
            
            // 监控下载进度
            let monitor = rust_bt_lib::rqbit_client::ProgressMonitor::new(client.clone());
            monitor.monitor_task(&task_id).await?;
        }
        Err(e) => error!("添加磁力链接失败: {}", e),
    }

    Ok(())
}

/// 监控所有任务的示例
async fn monitor_all_tasks(client: &Arc<SimpleBtClient>) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n📊 监控所有任务");

    match client.get_all_tasks().await {
        Ok(tasks) => {
            if tasks.is_empty() {
                println!("当前没有活动的下载任务");
            } else {
                println!("当前有 {} 个任务:", tasks.len());
                for task in tasks {
                    println!("  - {}: {:.2}% - {:?}", 
                        task.name, 
                        task.progress * 100.0, 
                        task.status
                    );
                }
            }
        }
        Err(e) => error!("获取任务列表失败: {}", e),
    }

    Ok(())
}

/// 批量下载示例
async fn batch_download_example(client: &Arc<SimpleBtClient>) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n📦 批量下载示例");

    let torrents = vec![
        ("file1.torrent", None::<&str>),
        ("file2.torrent", None::<&str>),
    ];

    let mut task_ids = Vec::new();

    // 添加所有种子
    for (torrent_file, download_dir) in torrents {
        if Path::new(torrent_file).exists() {
            match client.add_torrent_from_file(torrent_file, download_dir).await {
                Ok(task_id) => {
                    task_ids.push(task_id);
                    info!("添加成功: {}", torrent_file);
                }
                Err(e) => error!("添加失败 {}: {}", torrent_file, e),
            }
        } else {
            println!("跳过不存在的文件: {}", torrent_file);
        }
    }

    // 添加磁力链接
    let magnets = vec![
        "magnet:?xt=urn:btih:example1",
        "magnet:?xt=urn:btih:example2",
    ];

    for magnet in magnets {
        match client.add_torrent_from_magnet(magnet, None::<&str>).await {
            Ok(task_id) => {
                task_ids.push(task_id);
                info!("添加磁力链接成功");
            }
            Err(e) => error!("添加磁力链接失败: {}", e),
        }
    }

    if !task_ids.is_empty() {
        println!("开始监控所有任务...");
        let monitor = rust_bt_lib::rqbit_client::ProgressMonitor::new(client.clone());
        monitor.monitor_all().await?;
    }

    Ok(())
}

/// 任务管理示例
async fn task_management_example(client: &Arc<SimpleBtClient>) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n⚙️ 任务管理示例");

    // 获取所有任务
    let tasks = client.get_all_tasks().await?;
    if tasks.is_empty() {
        println!("没有任务可供管理");
        return Ok(());
    }

    let first_task = &tasks[0];
    let task_id = &first_task.id;

    println!("管理任务: {} ({})", first_task.name, task_id);

    // 暂停任务
    client.pause_task(task_id).await?;
    println!("已暂停任务");
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

    // 恢复任务
    client.resume_task(task_id).await?;
    println!("已恢复任务");
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

    // 获取任务详情
    if let Some(task) = client.get_task(task_id).await? {
        println!("当前状态: {:?}", task.status);
        println!("进度: {:.2}%", task.progress * 100.0);
    }

    Ok(())
}