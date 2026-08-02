use indexmap::IndexMap;

use crate::{
    collections::{invocation::CollectionInvocation, models::CollectionCommand},
    http::{interpolate::interpolate, models::Request},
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
        Ok(Request {
            method: command.method.clone(),
            url: format!("{base_url}{path}"),
            headers,
            body: command.body.clone(),
        })
    }

    fn build_path(path: &str, invocation: &CollectionInvocation) -> String {
        let mut path = path.to_string();

        for (key, value) in &invocation.params {
            let placeholder = format!("{{{}}}", key);
            path = path.replace(&placeholder, value);
        }

        path
    }

    fn build_headers(
        headers: &IndexMap<String, String>,
        invocation: &CollectionInvocation,
    ) -> anyhow::Result<IndexMap<String, String>> {
        let mut result = IndexMap::new();

        for (key, value) in headers {
            let value = interpolate(value, invocation)?;
            result.insert(key.clone(), value);
        }

        Ok(result)
    }
}
