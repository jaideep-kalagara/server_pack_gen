use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
pub struct ModrinthIndexJson {
    game: String,
    #[serde(rename = "formatVersion")]
    format_version: u8,
    #[serde(rename = "versionId")]
    version_id: String,
    pub name: String,
    summary: String,
    pub files: Vec<File>,
    dependencies: HashMap<String, String>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct File {
    path: String,
    hashes: HashMap<String, String>,
    env: HashMap<String, String>,
    pub downloads: Vec<String>,
    #[serde(rename = "fileSize")]
    file_size: u64,
}
