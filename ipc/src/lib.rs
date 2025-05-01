use bytes::BytesMut;
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use tokio::{
    fs,
    io::{AsyncReadExt, AsyncWriteExt},
    net::{UnixListener, UnixStream},
    sync::{mpsc, oneshot},
    task::JoinHandle,
};

pub const SOCKET: &str = "/tmp/orbit_shell.sock";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum IpcCommand {
    Reload,
    Toggle { module: String },
    Exit,
}

pub struct IpcRequest {
    pub cmd: IpcCommand,
    pub responder: oneshot::Sender<IpcResponse>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum IpcResponse {
    Ok,
    Error(String),
    Message(String),
}

pub async fn send_with_response(cmd: &IpcCommand) -> std::io::Result<IpcResponse> {
    use std::io::Cursor;
    const MAX_MSG: usize = 512;

    let mut stream = UnixStream::connect(SOCKET).await?;

    let mut buf = [0u8; MAX_MSG];
    let mut cursor = Cursor::new(&mut buf[..]);
    serde_json::to_writer(&mut cursor, &cmd)?;
    let used = cursor.position() as usize;

    stream.write_all(&buf[..used]).await?;
    stream.shutdown().await?; // signal EOF to server

    let mut reply = Vec::new();
    stream.read_to_end(&mut reply).await?;
    let resp = serde_json::from_slice::<IpcResponse>(&reply)?;
    Ok(resp)
}

pub fn send_blocking(cmd: &IpcCommand) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::net::UnixStream;

    let mut sock = UnixStream::connect(SOCKET)?;
    serde_json::to_writer(&mut sock, cmd)?;
    sock.flush()?;
    sock.shutdown(std::net::Shutdown::Write)?;
    Ok(())
}

pub async fn get_listener() -> Option<UnixListener> {
    let _ = fs::remove_file(SOCKET).await;

    match UnixListener::bind(SOCKET) {
        Ok(l) => Some(l),
        Err(_) => None,
    }
}

pub fn start_listener() -> (JoinHandle<()>, mpsc::Receiver<IpcRequest>) {
    let (tx, rx) = mpsc::channel(16);

    let handle = tokio::spawn(async move {
        let listener = match get_listener().await {
            Some(l) => l,
            None => {
                eprintln!("Orbit already running? Could not bind {SOCKET}");
                return;
            }
        };

        let mut buffer = BytesMut::with_capacity(4096);

        loop {
            let (mut stream, _) = match listener.accept().await {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("IPC accept error: {e}");
                    continue;
                }
            };

            buffer.clear();

            while stream
                .read_buf(&mut buffer)
                .await
                .expect("IPC: failed to read unix stream")
                != 0
            {}

            let cmd: IpcCommand = match serde_json::from_slice(&buffer) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("IPC: malformed JSON ({e})");
                    continue;
                }
            };

            let (send_resp, recv_resp) = oneshot::channel();
            tx.send(IpcRequest {
                cmd,
                responder: send_resp,
            })
            .await
            .ok();

            let resp = recv_resp
                .await
                .unwrap_or(IpcResponse::Error("no response".into()));
            let resp = match serde_json::to_vec(&resp) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("IPC: response could not be serialized: {e}");
                    continue;
                }
            };
            if let Err(e) = stream.write_all(&resp).await {
                if e.kind() != ErrorKind::BrokenPipe {
                    eprintln!("IPC: write error: {e}");
                }
            }
            let _ = stream.shutdown().await;
        }
    });

    (handle, rx)
}
