use std::time::Duration;

use indexmap::IndexMap;
use reqwest::Method;

use crate::collections::models::HttpMethod;

pub struct Request {
    pub method: HttpMethod,
    pub url: String,
    pub headers: IndexMap<String, String>,
    pub body: Option<serde_json::Value>,
}

pub struct Response {
    pub status: u16,
    pub body: String,
    pub duration: Duration,
    pub size: usize,
}

impl From<HttpMethod> for Method {
    fn from(value: HttpMethod) -> Self {
        match value {
            HttpMethod::Get => Method::GET,
            HttpMethod::Post => Method::POST,
            HttpMethod::Put => Method::PUT,
            HttpMethod::Patch => Method::PATCH,
            HttpMethod::Delete => Method::DELETE,
        }
    }
}
