#[cfg(test)]
mod tests {
    use super::*;
    use rust_bt_lib::SimpleBtClient;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_client_creation() {
        let temp_dir = TempDir::new().unwrap();
        let result = SimpleBtClient::new(temp_dir.path()).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_health_check() {
        let temp_dir = TempDir::new().unwrap();
        let client = SimpleBtClient::new(temp_dir.path()).await.unwrap();
        
        // 测试客户端健康检查
        let health = client.health_check().await;
        assert!(health.is_ok());
    }

    #[tokio::test]
    async fn test_get_tasks() {
        let temp_dir = TempDir::new().unwrap();
        let client = SimpleBtClient::new(temp_dir.path()).await.unwrap();
        
        // 测试获取任务列表
        let tasks = client.get_all_tasks().await;
        assert!(tasks.is_ok());
    }

    #[tokio::test]
    async fn test_download_dir() {
        let temp_dir = TempDir::new().unwrap();
        let client = SimpleBtClient::new(temp_dir.path()).await.unwrap();
        
        // 测试下载目录设置
        assert_eq!(client.download_dir(), temp_dir.path());
    }
}