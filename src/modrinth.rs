use futures::future::join_all;
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ModrinthProject {
    #[allow(unused)]
    pub client_side: String,
    pub server_side: String,
}

pub async fn get_mod_info(id: String) -> anyhow::Result<ModrinthProject> {
    let client = Client::new();

    let url = format!("https://api.modrinth.com/v2/project/{}", id);

    let project = client
        .get(url)
        .send()
        .await?
        .json::<ModrinthProject>()
        .await?;

    Ok(project)
}

pub async fn get_mods_info(mods: Vec<String>) -> anyhow::Result<Vec<ModrinthProject>> {
    println!("Checking mods... This may take a moment");
    let requests = mods.iter().map(|id| get_mod_info(id.to_string()));

    let results = join_all(requests).await;

    let mut mods = Vec::new();

    for result in results {
        let info = result?;
        mods.push(info);
    }

    Ok(mods)
}
