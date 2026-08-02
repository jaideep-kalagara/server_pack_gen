use std::path::PathBuf;

use crate::{
    modrinth::get_mods_info,
    pack::{create_server_pack, filter_files, get_mod_ids, read_index},
};

mod index;
mod modrinth;
mod pack;

#[tokio::main]
async fn main() {
    let args = std::env::args().collect::<Vec<String>>();
    if args.len() != 2 {
        eprintln!("Usage: {} MRPACK", args[0]);
        std::process::exit(1);
    }

    let filename = PathBuf::from(&args[1]);

    if !filename.exists() {
        eprintln!("file {} does not exist", filename.to_string_lossy());
        std::process::exit(1);
    }

    // Firstly, read the pack
    let mut index = match read_index(&filename) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to read modrinth.json.index: {}", e);
            std::process::exit(1);
        }
    };

    // Parse the ids
    let ids = get_mod_ids(&index.files);

    // Check mods using recieved ids
    let mods = match get_mods_info(ids).await {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to check mods: {}", e);
            std::process::exit(1);
        }
    };

    // filter the mods
    index.files = filter_files(index.files, mods);

    // create the server pack
    match create_server_pack(filename, &mut index) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("Failed to create server pack: {}", e)
        }
    };
}
