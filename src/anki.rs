pub mod client;
pub mod endpoints;
pub mod note;
mod params;
mod request;
mod response;

use crate::utils;
use chrono::Local;
use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::path::Path;
use std::{fs, io};
use sysinfo::System;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

pub fn is_anki_running() -> bool {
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
            return true;
        }
    }

    false
}

pub fn backup_database() -> io::Result<()> {
    if is_anki_running() {
        return Err(io::Error::new(
            ErrorKind::Other,
            "Unable to backup database. Please close Anki and try again.",
        ));
    }

    let db_path = utils::expect_env_var("TANGO_ANKI_DB_PATH");
    let db_path = Path::new(&db_path);

    let backup_folder_path = utils::expect_env_var("TANGO_ANKI_BACKUP_FOLDER_PATH");
    let backup_folder_path = Path::new(&backup_folder_path);

    let timestamp = Local::now().format("%Y-%m-%d_%H-%M-%S");
    let backup_path = backup_folder_path.join(format!("backup-{}.anki2", timestamp.to_string()));
    let zip_path = backup_folder_path.join(format!("backup-anki-{}.zip", timestamp.to_string()));

    fs::copy(&db_path, &backup_path)?;

    let zip_file = File::create(&zip_path)?;
    let mut zip = ZipWriter::new(zip_file);

    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    zip.start_file(backup_path.file_name().unwrap().to_string_lossy(), options)?;

    let mut source_file = File::open(&backup_path)?;
    let mut buffer = Vec::new();
    source_file.read_to_end(&mut buffer)?;
    zip.write_all(&buffer)?;

    zip.finish()?;
    fs::remove_file(&backup_path)?;

    println!("Backup created at {}", zip_path.display());
    Ok(())
}
