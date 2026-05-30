#![allow(dead_code)]

use crate::utils;
use anyhow::{Result, bail};
use std::fs;

#[derive(Debug)]
pub struct VocabNote {
    pub expression: String,
    // pub reading: String,
    // pub meaning: String,
    // pub part_of_speech: String,
    // pub source: String,
    // pub section: String,
}

fn parse_vocab_file(contents: &str) -> Result<VocabNote> {
    let lines: Vec<&str> = contents.lines().collect();

    const MIN_LINES: usize = 8;
    if lines.len() < MIN_LINES {
        bail!("Not enough lines in file");
    }

    if lines[0] != "---" {
        bail!("Expected --- as the first line of the file");
    }

    let parse_field = |line: &str, prefix: &str| -> Result<String> {
        line.strip_prefix(prefix)
            .map(|s| s.to_string())
            .ok_or_else(|| anyhow::anyhow!("{prefix} not found"))
    };

    let expression = parse_field(lines[1], "expression: ")?;
    // let reading = parse_field(lines[2], "reading: ")?;
    // let meaning = parse_field(lines[3], "meaning: ")?;
    // let part_of_speech = parse_field(lines[4], "part-of-speech: ")?;
    // let source = parse_field(lines[5], "source: ")?;
    // let section = parse_field(lines[6], "section: ")?;

    if lines[7] != "---" {
        bail!("Expected --- after the end of properties");
    }

    Ok(VocabNote {
        expression,
        // reading,
        // meaning,
        // part_of_speech,
        // source,
        // section,
    })
}

pub fn get_all_notes() -> Result<Vec<VocabNote>> {
    let mut notes: Vec<VocabNote> = Vec::new();

    let directory = utils::expect_env_var("TANGO_OBSIDIAN_VOCAB_FOLDER_PATH");
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_file() {
            let contents = fs::read_to_string(path)?;
            let note = parse_vocab_file(&contents)?;
            notes.push(note);
        }
    }

    Ok(notes)
}
