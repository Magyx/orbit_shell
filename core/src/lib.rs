use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub const IPC_SOCKET: &str = "/tmp/orbit_shell.sock";

pub struct ShellCore {
    should_exit: Arc<Mutex<bool>>,
}

impl ShellCore {
    pub fn new() -> Self {
        Self {
            should_exit: Arc::new(Mutex::new(false)),
        }
    }

    pub fn run(&self) {
        let should_exit = Arc::clone(&self.should_exit);

        // Spawn IPC server in a separate thread
        let ipc_thread = {
            let should_exit_clone = Arc::clone(&should_exit);
            thread::spawn(move || start_ipc_server(IPC_SOCKET, should_exit_clone))
        };

        while !*should_exit.lock().unwrap() {
            self.handle_compositor_events();
            self.update_ui();
            thread::sleep(Duration::from_millis(16));
        }

        ipc_thread.join().unwrap();
    }

    pub fn handle_compositor_events(&self) {
        // TODO: Implement compositor event processing
    }

    pub fn update_ui(&self) {
        // TODO: Implement UI rendering
    }
}

fn start_ipc_server(socket_path: &str, should_exit: Arc<Mutex<bool>>) {
    let _ = std::fs::remove_file(socket_path);
    let listener = UnixListener::bind(socket_path).expect("Failed to bind IPC socket");

    println!("IPC Server running at {}", socket_path);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let should_exit_clone = Arc::clone(&should_exit);
                thread::spawn(move || handle_client(stream, should_exit_clone));
            }
            Err(e) => eprintln!("IPC connection failed: {}", e),
        }
    }
}

fn handle_client(stream: UnixStream, should_exit: Arc<Mutex<bool>>) {
    let reader = BufReader::new(&stream);
    for line in reader.lines() {
        match line {
            Ok(msg) => {
                let response = process_command(msg, Arc::clone(&should_exit));
                let _ = stream.try_clone().unwrap().write_all(response.as_bytes());
            }
            Err(e) => eprintln!("Failed to read IPC message: {}", e),
        }
    }
}

fn process_command(command: String, should_exit: Arc<Mutex<bool>>) -> String {
    match command.as_str() {
        "reload" => {
            println!("Reloading configuration...");
            "Configuration reloaded\n".to_string()
        }
        "exit" => {
            println!("Exiting shell...");
            *should_exit.lock().unwrap() = true;
            "Exiting...\n".to_string()
        }
        _ => format!("Unknown command: {}\n", command),
    }
}

    
