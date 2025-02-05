use config::{Message, ParseResult};
use notify::{Config, Event, EventKind, RecommendedWatcher, Watcher};
use std::{path::PathBuf, sync::Arc};
use tokio::sync::{
    mpsc::{Receiver, Sender},
    RwLock,
};
use tokio_util::sync::CancellationToken;

pub async fn run_watcher(
    data: Arc<RwLock<ParseResult>>,
    path: PathBuf,
    (tx, mut rx): (Sender<Message>, Receiver<Message>),
    token: Arc<CancellationToken>,
) {
    let mut watcher = RecommendedWatcher::new(
        move |res: Result<Event, notify::Error>| match res {
            Ok(event) => {
                if matches!(event.kind, EventKind::Modify(_) | EventKind::Create(_)) {
                    _ = tx.try_send(Message::Config);
                }
            }
            Err(e) => eprintln!("Watch error: {:?}", e),
        },
        Config::default(),
    )
    .expect("Failed to create watcher");

    match watcher.watch(&path, notify::RecursiveMode::NonRecursive) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Watcher failed to start: {}", e);
            token.cancel();
            return;
        }
    }

    loop {
        tokio::select! {
            Some(Message::Config) = rx.recv() => {
                println!("Config changed");
                *data.write().await = config::load_config(&path).await;
            }
            _ = token.cancelled() => {
                break;
            }
        }
    }

    _ = watcher.unwatch(&path);
    if let ParseResult {
        config: data,
        error: None,
    } = config::load_config(&path).await
    {
        _ = config::write_config(&path, &data);
    }
}
