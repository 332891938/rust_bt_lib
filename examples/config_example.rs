use std::sync::Arc;
use rust_bt_lib::{SimpleBtClient, RqbitConfig};
use tracing::{info, error};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 初始化日志
    tracing_subscriber::fmt::init();

    println!("🚀 自定义配置BT客户端示例");

    // 创建增强配置
    let config = RqbitConfig {
        // 添加多个初始DHT节点，加快网络发现
        initial_nodes: vec![
            // 官方DHT路由器
            "router.bittorrent.com:6881".to_string(),
            "dht.transmissionbt.com:6881".to_string(),
            "router.utorrent.com:6881".to_string(),
            
            // 备用DHT节点
            "dht.aelitis.com:6881".to_string(),
            "dht.libtorrent.org:25401".to_string(),
            "dht.openbittorrent.com:6881".to_string(),
            "dht.publicbt.com:6881".to_string(),
            
            // 公共DHT节点
            "router.silotis.us:6881".to_string(),
            "dht.anacrolix.link:42069".to_string(),
            "router.utorrent.com:6881".to_string(),
        ],
        
        // 连接优化
        max_connections: 300,
        
        // 网络设置
        enable_dht: true,
        dht_port: Some(6881),
        
        // 速度限制（可选）
        download_rate_limit: None,  // 不限制下载速度
        upload_rate_limit: Some(1024 * 1024), // 限制上传速度为1MB/s
    };

    // 创建BT客户端
    let download_dir = "./downloads";
    let client = Arc::new(SimpleBtClient::with_config(download_dir, config).await?);

    println!("✅ BT客户端已启动，配置如下：");
    println!("📁 下载目录: {}", client.download_dir().display());
    println!("🔗 初始DHT节点: {}个", client.config().initial_nodes.len());
    println!("⚡ 最大连接数: {}", client.config().max_connections);
    println!("🌐 DHT端口: {:?}", client.config().dht_port);
    
    if let Some(upload_limit) = client.config().upload_rate_limit {
        println!("⬆️  上传限速: {} KB/s", upload_limit / 1024);
    }

    // 示例：批量添加测试种子
    let test_magnet = "magnet:?xt=urn:btih:08ada5a7a6183aae1e09d75df15b6da4f6f46d8f&dn=ubuntu-22.04.3-desktop-amd64.iso";
    
    match client.add_torrent_from_magnet(test_magnet, None::<&str>).await {
        Ok(task_id) => {
            info!("成功添加测试任务: {}", task_id);
            
            // 监控下载进度
            let monitor = rust_bt_lib::rqbit_client::ProgressMonitor::new(client.clone());
            
            // 同时添加更多DHT节点
            let additional_nodes = vec![
                "208.67.16.113:6881".to_string(),
                "208.67.16.113:6882".to_string(),
                "208.67.16.113:6883".to_string(),
            ];
            
            if let Err(e) = client.add_dht_nodes(additional_nodes).await {
                error!("添加DHT节点失败: {}", e);
            }
            
            // 监控任务
            monitor.monitor_task(&task_id).await?;
        }
        Err(e) => {
            error!("添加测试任务失败: {}", e);
            
            // 显示当前网络状态
            println!("📊 网络诊断:");
            println!("- 检查网络连接");
            println!("- 确保BT端口开放");
            println!("- 尝试使用不同的DHT节点");
        }
    }

    Ok(())
}

/// 演示如何创建不同配置的客户端
async fn create_optimized_client() -> Result<SimpleBtClient, Box<dyn std::error::Error>> {
    // 高速下载配置
    let high_speed_config = RqbitConfig {
        initial_nodes: vec![
            "router.bittorrent.com:6881".to_string(),
            "dht.transmissionbt.com:6881".to_string(),
            "router.utorrent.com:6881".to_string(),
            "208.67.16.113:6881".to_string(),
            "208.67.16.113:6882".to_string(),
            "208.67.16.113:6883".to_string(),
            "208.67.16.113:6884".to_string(),
            "208.67.16.113:6885".to_string(),
        ],
        max_connections: 500,
        enable_dht: true,
        dht_port: Some(6881),
        download_rate_limit: None,
        upload_rate_limit: None,
    };

    SimpleBtClient::with_config("./high_speed_downloads", high_speed_config).await
}

/// 演示如何创建限速客户端
async fn create_limited_client() -> Result<SimpleBtClient, Box<dyn std::error::Error>> {
    // 限速配置（适合共享网络）
    let limited_config = RqbitConfig {
        initial_nodes: vec![
            "router.bittorrent.com:6881".to_string(),
            "dht.transmissionbt.com:6881".to_string(),
        ],
        max_connections: 50,
        enable_dht: true,
        dht_port: Some(6881),
        download_rate_limit: Some(5 * 1024 * 1024), // 5MB/s
        upload_rate_limit: Some(1 * 1024 * 1024),  // 1MB/s
    };

    SimpleBtClient::with_config("./limited_downloads", limited_config).await
}