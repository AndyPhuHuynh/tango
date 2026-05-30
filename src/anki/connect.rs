use crate::anki::is_anki_running;
use anyhow::{Result, anyhow, bail};
use reqwest::blocking::{Client, RequestBuilder};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const URL: &'static str = "http:localhost:8765";

trait Params: Serialize {
    const ACTION: &'static str;
    const VERSION: i32;

    fn into_request(self) -> Request<Self>
    where
        Self: Sized,
    {
        Request::new(self)
    }
}

#[derive(Serialize)]
struct Request<P: Params> {
    action: String,
    version: i32,
    params: P,
}

impl<P: Params> Request<P> {
    fn new(params: P) -> Self {
        Self {
            action: P::ACTION.to_string(),
            version: P::VERSION,
            params,
        }
    }
}

#[derive(Serialize)]
pub struct NotesInfo {
    query: String,
}

impl Params for NotesInfo {
    const ACTION: &'static str = "notesInfo";
    const VERSION: i32 = 6;
}

impl NotesInfo {
    pub fn new(query: &str) -> Self {
        Self {
            query: query.to_string(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct NotesInfoField {
    pub value: String,
    // pub order: i32,
}

#[derive(Debug, Deserialize)]
pub struct NoteInfoResult {
    // #[serde(rename = "noteId")]
    // pub note_id: i64,
    // pub profile: String,
    // #[serde(rename = "modelName")]
    // pub model_name: String,
    pub tags: Vec<String>,
    pub fields: HashMap<String, NotesInfoField>,
    // pub r#mod: i64,
    // pub cards: Vec<i64>,
}

#[derive(Debug, Deserialize)]
pub struct NotesInfoResponse {
    pub result: Vec<NoteInfoResult>,
    pub error: Option<String>,
}

impl TryFrom<NotesInfoResponse> for Vec<NoteInfoResult> {
    type Error = anyhow::Error;

    fn try_from(response: NotesInfoResponse) -> Result<Self> {
        match response.error {
            None => Ok(response.result),
            Some(err) => Err(anyhow!(err)),
        }
    }
}

fn connect_client() -> Result<RequestBuilder> {
    if !is_anki_running() {
        bail!("Unable to connect to anki server. Please ensure that Anki is open");
    }
    Ok(Client::new().post(URL))
}

pub fn notes_info(request: NotesInfo) -> Result<Vec<NoteInfoResult>> {
    let response: NotesInfoResponse = connect_client()?
        .json(&request.into_request())
        .send()?
        .json()?;
    response.try_into()
}
