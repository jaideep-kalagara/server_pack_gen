use std::{
    ffi::OsStr,
    fs,
    io::{Read, Write},
    path::PathBuf,
};

use anyhow::anyhow;
use zip::{ZipArchive, ZipWriter};

use crate::{
    index::{File, ModrinthIndexJson},
    modrinth::ModrinthProject,
};

pub fn read_index(filename: &PathBuf) -> anyhow::Result<ModrinthIndexJson> {
    let input = fs::File::open(filename)?;
    let mut archive = ZipArchive::new(input)?;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;

        if file.name() == "modrinth.index.json" {
            let mut contents = String::new();
            file.read_to_string(&mut contents)?;

            let index: ModrinthIndexJson = serde_json::from_str(&contents)?;

            return Ok(index);
        }
    }

    Err(anyhow!("Could not find modrinth.index.json in pack"))
}

pub fn filter_files(files: Vec<File>, mods: Vec<ModrinthProject>) -> Vec<File> {
    assert_eq!(files.len(), mods.len());

    let mut filtered: Vec<File> = Vec::new();
    for m in mods.iter().enumerate() {
        if m.1.server_side != "unsupported" {
            filtered.push(files[m.0].clone());
        }
    }

    filtered
}

pub fn create_server_pack(filename: PathBuf, index: &mut ModrinthIndexJson) -> anyhow::Result<()> {
    println!("Making server pack from \"{}\"", filename.to_string_lossy());

    let input = fs::File::open(&filename)?;
    let mut archive = ZipArchive::new(input)?;

    let server_pack_name = filename
        .file_stem()
        .unwrap_or(OsStr::new(""))
        .to_string_lossy()
        + " Server Pack";

    let output = fs::File::create(format!("{}.mrpack", server_pack_name))?;
    let mut writer = ZipWriter::new(output);

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let name = file.name().to_string();

        if name == "modrinth.index.json" {
            index.name = index.name.to_owned() + " Server Pack";
            let updated = serde_json::to_string_pretty(index)?;

            writer.start_file(name, zip::write::SimpleFileOptions::default())?;

            writer.write_all(updated.as_bytes())?;
        } else {
            writer.start_file(name, zip::write::SimpleFileOptions::default())?;

            let mut buffer = Vec::new();
            file.read_to_end(&mut buffer)?;

            writer.write_all(&buffer)?;
        }
    }

    writer.finish()?;

    Ok(())
}

pub fn get_mod_ids(files: &Vec<File>) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    files.iter().for_each(|f| {
        let url = match f.downloads.get(0) {
            Some(u) => u,
            None => {
                unimplemented!()
            }
        };
        ids.push(url.split("/").collect::<Vec<&str>>()[4].to_owned());
    });
    ids
}
