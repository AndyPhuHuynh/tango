use chrono::Local;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::{env, fs, io};
use sysinfo::System;
use zip::ZipWriter;
use zip::write::{FileOptions, SimpleFileOptions};

#[derive(Serialize)]
struct Request {
    action: String,
    version: i32,
    params: Params,
}

#[derive(Serialize)]
struct Params {
    note: Note,
}

#[derive(Serialize)]
struct Note {
    #[serde(rename = "deckName")]
    deck_name: String,

    #[serde(rename = "modelName")]
    model_name: String,

    fields: HashMap<String, String>,
    tags: Vec<String>,
}

#[derive(Deserialize)]
struct Response {
    result: Option<i64>,
    error: Option<String>,
}

fn is_anki_running() -> bool {
    let mut sys = System::new_all();
    sys.refresh_all();

    for process in sys.processes().values() {
        let name = process.name();
        let cmd = process
            .cmd()
            .iter()
            .map(|x| x.clone().into_string().unwrap())
            .collect::<Vec<String>>()
            .join(" ");

        if name == "python" && cmd.to_lowercase().contains("anki") {
            println!("name={}, cmd={cmd}", name.to_string_lossy());
            return true;
        }
    }

    false
}

fn send_test_post() {
    let client = Client::new();

    let req = Request {
        action: "addNote".to_string(),
        version: 6,
        params: Params {
            note: Note {
                deck_name: "Test".to_string(),
                model_name: "Japanese".to_string(),
                fields: HashMap::from([
                    ("Expression".to_string(), "Canada".to_string()),
                    ("Reading".to_string(), "Canada".to_string()),
                    ("English".to_string(), "Canada".to_string()),
                ]),
                tags: vec!["testing_rust".to_string()],
            },
        },
    };

    match client.post("http://localhost:8765").json(&req).send() {
        Ok(result) => {
            let res: Response = result.json().unwrap();

            if res.error.is_some() {
                println!("Error: {}", res.error.unwrap());
            } else {
                println!("Success: {}", res.result.unwrap());
            }
        }
        Err(error) => {
            println!("Error: {error}");
        }
    };
}

fn expect_env_var(name: &str) -> String {
    env::var(name).expect(format!("{name} not set in .env file").as_str())
}

fn anki_backup_database() -> io::Result<()> {
    let db_path = expect_env_var("TANGO_ANKI_DB_PATH");
    let db_path = Path::new(&db_path);

    let backup_folder_path = expect_env_var("TANGO_ANKI_BACKUP_FOLDER_PATH");
    let backup_folder_path = Path::new(&backup_folder_path);

    let timestamp = Local::now().format("%Y-%m-%d_%H-%M-%S");
    let backup_path = backup_folder_path.join(format!("backup-{}.anki2", timestamp.to_string()));
    let zip_path = backup_folder_path.join(format!("backup-anki-{}.zip", timestamp.to_string()));

    println!("db_path={}", db_path.display());
    println!("backup_path={}", backup_path.display());
    println!("zip_path={}", zip_path.display());

    fs::copy(&db_path, &backup_path)?;

    let zip_file = File::create(zip_path)?;
    let mut zip = ZipWriter::new(zip_file);

    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    zip.start_file(backup_path.file_name().unwrap().to_string_lossy(), options)?;
    let mut source_file = File::open(&backup_path)?;
    let mut buffer = Vec::new();
    source_file.read_to_end(&mut buffer)?;
    zip.write_all(&buffer)?;
    zip.finish()?;

    Ok(())
}

fn main() {
    dotenvy::dotenv().ok();
    send_test_post();
    println!("Is Anki running: {}", is_anki_running());
    anki_backup_database().unwrap();
}
