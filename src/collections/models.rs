use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Collection {
    pub name: String,
    pub commands: HashMap<String, CollectionCommand>,
}

#[derive(Debug, Deserialize)]
pub struct CollectionCommand {
    pub method: HttpMethod,
    pub path: String,
    pub body: Option<CollectionBody>
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CollectionBody {
    pub file: String
}

pub struct CollectionInvocation {
    pub collection: String,
    pub command: String,
    pub args: Vec<String>
}

pub struct Response {
    pub status: u16,
    pub body: String
}