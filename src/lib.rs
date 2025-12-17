mod error;
mod rqbit_client;

pub use error::BtError;
pub use rqbit_client::{DownloadTask, RqbitClient as SimpleBtClient, RqbitConfig, TorrentStatus};