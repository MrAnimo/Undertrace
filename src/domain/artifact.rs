use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use super::ids::ArtifactId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub id: ArtifactId,
    pub name: String,
    pub description: Option<String>,
    pub path: PathBuf,
    pub format: Option<String>,
    pub architecture: Option<String>,
    pub source: Option<String>,
}

impl Artifact {
    pub fn new(
        name: impl Into<String>,
        path: impl Into<PathBuf>,
    ) -> Self {
        Self {
            id: ArtifactId::new(),
            name: name.into(),
            description: None,
            path: path.into(),
            format: None,
            architecture: None,
            source: None,
        }
    }

    pub fn update(
        &mut self,
        name: impl Into<String>,
        description: Option<String>,
        path: impl Into<PathBuf>,
        format: Option<String>,
        architecture: Option<String>,
        source: Option<String>,
    ) {
        self.name = name.into();
        self.description = description;
        self.path = path.into();
        self.format = format;
        self.architecture = architecture;
        self.source = source;
    }
}
