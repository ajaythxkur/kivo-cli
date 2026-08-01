use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub current_environment: String,
    pub default_output: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Environment {
    pub url: String,
}

pub type Environments = HashMap<String, Environment>;
