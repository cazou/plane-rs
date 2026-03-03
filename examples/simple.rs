use std::str::FromStr;

use anyhow::Result;
use plane_rs::Client;
use reqwest::Url;

#[tokio::main]
async fn main() -> Result<()> {
    let token = "plane_api_<token>";
    let url = "https://plane.so/";
    let workspace = "test";

    let client = Client::new(&Url::from_str(url)?, token, workspace)?;

    for project in client.projects().await? {
        println!("{project:?}");
    }

    println!("{:?}", client.task("EVENTS", "102").await?);

    Ok(())
}
