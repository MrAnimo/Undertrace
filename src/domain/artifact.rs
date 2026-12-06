use serde::{Deserialize, Serialize};

use super::ids::ArtifactId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub id: ArtifactId,
    pub name: String,
    pub format: Option<String>,
    pub architecture: Option<String>,
    pub source: Option<String>,
}

impl Artifact {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: ArtifactId::new(),
            name: name.into(),
            format: None,
            architecture: None,
            source: None,
        }
    }
}
