use std::time::Instant;

use crate::http::models::{Request, Response};

pub struct HttpClient {
    pub client: reqwest::Client,
}

impl HttpClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }

    pub async fn execute(&self, request: &Request) -> anyhow::Result<Response> {
        let start = Instant::now();
        let mut builder = self.client.request(request.method.into(), &request.url);

        for (k, v) in &request.headers {
            builder = builder.header(k, v);
        }

        if let Some(body) = &request.body {
            builder = builder.json(body);
        }

        let response = builder.send().await?;

        let status = response.status().as_u16();

        let body = response.text().await?;

        let duration = start.elapsed();
        let size = body.len();

        Ok(Response {
            status,
            body,
            duration,
            size,
        })
    }
}
