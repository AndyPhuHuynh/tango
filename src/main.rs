use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use sysinfo::System;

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
        let cmd = process.cmd()
            .iter()
            .map(|x| x.clone().into_string().unwrap())
            .collect::<Vec<String>>()
            .join(" ");

        if name == "python" && cmd.to_lowercase().contains("anki") {
            println!("name={}, cmd={cmd}", name.to_string_lossy());
            return true
        }
    }

    false
}

fn main() {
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

    let process_name = "anki";
    println!("Is {process_name} running: {}", is_anki_running());
}
