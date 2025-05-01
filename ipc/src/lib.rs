use serde::{Deserialize, Serialize};
use tokio::{
    fs,
    io::{AsyncReadExt, AsyncWriteExt},
    net::{UnixListener, UnixStream},
    sync::mpsc::{self, Receiver},
    task::JoinHandle,
};

pub const SOCKET: &str = "/tmp/orbit_shell.sock";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum IpcCommand {
    Reload,
    Toggle { module: String },
    Exit,
}

pub async fn send_ipc_command(cmd: IpcCommand) {
    match UnixStream::connect(SOCKET).await {
        Ok(mut stream) => {
            let payload = serde_json::to_vec(&cmd).unwrap();
            stream.write_all(&payload).await.unwrap();
            println!("Command sent successfully: {:?}", cmd);
        }
        Err(_) => {
            println!("Orbit is not running!\nStart Orbit by running without commands!")
        }
    }
}

pub async fn get_listener() -> Option<UnixListener> {
    let _ = fs::remove_file(SOCKET).await;

    match UnixListener::bind(SOCKET) {
        Ok(l) => Some(l),
        Err(_) => None,
    }
}

pub async fn subscribe_ipc<F, Fut>(mut function: F)
where
    F: FnMut(IpcCommand) -> Fut,
    Fut: std::future::Future<Output = ()> + Send + 'static,
{
    let listener = get_listener().await.unwrap();

    loop {
        match listener.accept().await {
            Ok((mut stream, _)) => {
                let mut buffer = Vec::new();
                match stream.read_to_end(&mut buffer).await {
                    Ok(_) => {
                        if let Ok(cmd) = serde_json::from_slice::<IpcCommand>(&buffer) {
                            function(cmd).await;
                        }
                    }
                    Err(_) => continue,
                }
            }
            Err(_) => continue,
        }
    }
}

pub fn start_ipc_listener() -> (JoinHandle<()>, Receiver<IpcCommand>) {
    let (tx, rx) = mpsc::channel(16);

    (
        tokio::spawn(async move {
            subscribe_ipc(move |cmd| {
                let tx = tx.clone();
                async move {
                    let _ = tx.send(cmd).await;
                }
            })
            .await;
        }),
        rx,
    )
}
