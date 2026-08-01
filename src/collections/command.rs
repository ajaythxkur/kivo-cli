use crate::{collections::models::{CollectionCommand, HttpMethod, Response}, http::client::HttpClient};

impl CollectionCommand {
    pub async fn execute(&self, base_url: &str) -> anyhow::Result<Response> {
        let url = format!("{}{}", base_url, self.path);

        let http_client = HttpClient::new();

        let builder = match self.method {
            HttpMethod::Get => http_client.client.get(url),
            HttpMethod::Post => http_client.client.post(url),
            HttpMethod::Put => http_client.client.put(url),
            HttpMethod::Patch => http_client.client.patch(url),
            HttpMethod::Delete => http_client.client.delete(url),
        };

        let builder = if let Some(body) = &self.body {
            builder.json(body)
        } else {
            builder
        };

        let response = builder.send().await?;

        let status = response.status().as_u16();
        let body = response.text().await?;

        Ok(Response {
            status,
            body
        })
    }
}