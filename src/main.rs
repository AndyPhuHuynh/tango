mod anki;
mod utils;

use crate::anki::connect;
use crate::anki::connect::NotesInfo;

fn main() {
    dotenvy::dotenv().ok();

    match connect::notes_info(NotesInfo::new("deck:Japanese")) {
        Ok(res) => {
            println!("Notes found: {:#?}", res);
            println!("Size: {}", res.result.len());
        }
        Err(err) => {
            eprintln!("Error: {err}");
        }
    }
}
