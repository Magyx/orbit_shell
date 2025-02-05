use config::ParseResult;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, RwLock};
use tokio_util::sync::CancellationToken;

mod config_helper;
pub mod ipc;

pub struct DesktopShell {
    config_file: PathBuf,
    config: Arc<RwLock<ParseResult>>,
}

impl DesktopShell {
    pub fn new(config_path: Option<PathBuf>) -> Self {
        let (path, data) = config::init_data(&config_path);
        Self {
            config_file: path,
            config: data,
        }
    }

    pub async fn run(&mut self) {
        let token = Arc::new(CancellationToken::new());
        let config = Arc::clone(&self.config);
        let (tx, rx) = mpsc::channel(10);

        let config_task = tokio::spawn(config_helper::run_watcher(
            Arc::clone(&config),
            self.config_file.clone(),
            (tx.clone(), rx),
            Arc::clone(&token),
        ));
        let ipc_task = tokio::spawn(ipc::run(tx.clone(), Arc::clone(&token)));

        println!("Orbit started");

        while !token.is_cancelled() {
            {
                self.handle_compositor_events();
                self.update_ui(Arc::clone(&self.config));
            }
            tokio::time::sleep(Duration::from_millis(16)).await;
        }

        config_task.await.unwrap();
        ipc_task.await.unwrap();

        println!("Orbit shut down")
    }

    fn handle_compositor_events(&self) {
        // TODO: Implement any monitor disconnects
    }

    fn update_ui(&self, _data: Arc<RwLock<ParseResult>>) {
        // TODO: Call every ui draw from plugins
    }
}
