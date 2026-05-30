use crate::anki::params::Params;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize)]
pub struct NotesInfo {
    query: String,
}

impl Params for NotesInfo {
    type ResponseResult = Vec<NoteInfoResult>;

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