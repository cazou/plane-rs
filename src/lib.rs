use crate::types::*;
use anyhow::Result;
use reqwest::Url;

pub mod types;

struct Config {
    url: Url,
    token: String,
    workspace: String,
}

pub struct Client {
    config: Config,
}

impl Client {
    pub fn new(url: &Url, token: &str, workspace: &str) -> Result<Client> {
        let workspace_dir = workspace.to_string() + "/";
        let url = url.join("api/v1/workspaces/")?.join(&workspace_dir)?;

        Ok(Client {
            config: Config {
                token: token.into(),
                url,
                workspace: workspace.into(),
            },
        })
    }

    pub fn url(&self) -> &Url {
        &self.config.url
    }

    pub fn workspace(&self) -> &str {
        &self.config.workspace
    }

    pub async fn projects(&self) -> Result<Vec<Project>> {
        let client = reqwest::Client::new();
        let url = self.config.url.join("projects/")?;
        let response = client
            .get(url)
            .header("X-API-Key", &self.config.token)
            .send()
            .await?
            .json::<ProjectList>()
            .await?;

        Ok(response.results)
    }

    pub async fn task(&self, project_identifier: &str, sequence_id: &str) -> Result<Task> {
        let client = reqwest::Client::new();
        let identifier = project_identifier.to_string() + "-" + sequence_id;
        let url = self.config.url.join("work-items/")?.join(&identifier)?;

        let response = client
            .get(url)
            .header("X-API-Key", &self.config.token)
            .send()
            .await?
            .json::<Task>()
            .await?;

        Ok(response)
    }
}

/*
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
*/
