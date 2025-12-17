use thiserror::Error;

#[derive(Error, Debug)]
pub enum BtError {
    #[error("IO error: {0}")]
    IoError(String),
    
    #[error("Client error: {0}")]
    ClientError(String),
    
    #[error("Invalid torrent file: {0}")]
    InvalidTorrent(String),
    
    #[error("Invalid magnet link: {0}")]
    InvalidMagnetLink(String),
    
    #[error("Task not found: {0}")]
    TaskNotFound(String),
    
    #[error("Url encoding error: {0}")]
    UrlEncoding(#[from] urlencoding::FromUrlEncodingError),
    
    #[error("UTF-8 error: {0}")]
    Utf8Error(#[from] std::str::Utf8Error),
    
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),
    
    #[error("HTTP error: {0}")]
    HttpError(#[from] reqwest::Error),
}