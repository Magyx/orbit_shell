use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use std::{env, io::Write, path::PathBuf, sync::Arc};

#[derive(Debug, Clone)]
pub enum Message {
    Config,
}

#[derive(Debug, Clone)]
pub enum Command {
    Reload,
    Exit,
}

impl std::str::FromStr for Command {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "reload" => Ok(Command::Reload),
            "exit" => Ok(Command::Exit),
            _ => Err(format!("Unknown command: {}", s)),
        }
    }
}

impl std::string::ToString for Command {
    fn to_string(&self) -> String {
        match self {
            Command::Reload => "reload".to_string(),
            Command::Exit => "exit".to_string(),
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Data {
    theme: String,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            theme: "Default".to_string(),
        }
    }
}

pub struct ParseResult {
    pub config: Data,
    pub error: Option<String>,
}

macro_rules! parse_result {
    ($config:expr) => {
        ParseResult {
            config: $config,
            error: None,
        }
    };
    ($config:expr, $err:expr) => {
        ParseResult {
            config: $config,
            error: Some($err.to_string()),
        }
    };
}

pub fn init_data(path: &Option<PathBuf>) -> (PathBuf, Arc<RwLock<ParseResult>>) {
    let path = match path {
        Some(path) => path.clone(),
        None => {
            let home_dir = env::var("HOME").expect("HOME environment variable is not set");
            PathBuf::from(home_dir).join(".config/orbit/config.yml")
        }
    };
    let data = if path.exists() {
        let content = std::fs::read_to_string(&path).unwrap();
        pase_config(&content)
    } else {
        const FILE_ERROR: &str = "Failed to create initial config file";
        let data = Data::default();

        if let Some(parent) = path.parent() {
            _ = std::fs::create_dir_all(parent);
        }
        write_config(&path, &data).expect(FILE_ERROR);

        parse_result!(data)
    };
    (path, Arc::new(RwLock::new(data)))
}

pub fn write_config(path: &PathBuf, data: &Data) -> Result<(), String> {
    const FILE_ERROR: &str = "Failed to write config file";
    let mut file = std::fs::File::create(path).map_err(|_| FILE_ERROR)?;
    let data_string = serde_yml::to_string(&data).map_err(|_| FILE_ERROR)?;
    println!("{}", data_string);
    file.write_all(data_string.as_bytes())
        .map_err(|_| FILE_ERROR)?;
    Ok(())
}

pub fn pase_config(content: &str) -> ParseResult {
    match serde_yml::from_str(&content) {
        Ok(data) => {
            parse_result!(data)
        }
        Err(e) => {
            // TODO: Parse all correct values and create data, construct error message with locations of errors
            parse_result!(Data::default(), e)
        }
    }
}

pub async fn load_config(path: &PathBuf) -> ParseResult {
    if path.exists() {
        let content = tokio::fs::read_to_string(path).await.unwrap();
        pase_config(&content)
    } else {
        parse_result!(Data::default())
    }
}
