use indexmap::IndexMap;

use crate::{
    collections::{invocation::CollectionInvocation, models::CollectionCommand}, http::{interpolate::{interpolate, interpolate_body}, models::Request},
};

pub struct RequestBuilder;

impl RequestBuilder {
    pub fn build(
        command: &CollectionCommand,
        invocation: &CollectionInvocation,
        base_url: &str,
    ) -> anyhow::Result<Request> {
        let path = Self::build_path(&command.path, invocation);
        let headers = Self::build_headers(&command.headers, invocation)?;
        let query = Self::build_query(&command.query, invocation)?;
        let url = Self::build_url(&format!("{base_url}{path}"), &query);

        let body = command
            .body
            .as_ref()
            .map(|b| interpolate_body(b, invocation))
            .transpose()?;

        Ok(Request {
            method: command.method.clone(),
            url,
            headers,
            body,
        })
    }

    fn build_path(path: &str, invocation: &CollectionInvocation) -> String {
        let mut path = path.to_string();
        for (key, value) in &invocation.params {
            path = path.replace(&format!("{{{}}}", key), value);
        }
        path
    }

    fn build_headers(
        headers: &IndexMap<String, String>,
        invocation: &CollectionInvocation,
    ) -> anyhow::Result<IndexMap<String, String>> {
        let mut result = IndexMap::new();
        for (key, value) in headers {
            result.insert(key.clone(), interpolate(value, invocation)?);
        }
        Ok(result)
    }

    fn build_query(
        query: &IndexMap<String, String>,
        invocation: &CollectionInvocation,
    ) -> anyhow::Result<IndexMap<String, String>> {
        let mut result = IndexMap::new();
        for (key, value) in query {
            result.insert(key.clone(), interpolate(value, invocation)?);
        }
        Ok(result)
    }

    fn build_url(url: &str, query: &IndexMap<String, String>) -> String {
        if query.is_empty() {
            return url.to_string();
        }
        let qs: String = query
            .iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("&");
        format!("{}?{}", url, qs)
    }
}
