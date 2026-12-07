use serde::{Deserialize, Serialize};

use super::ids::{ArtifactId, TargetId};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Target {
    pub id: TargetId,
    pub name: String,
    pub description: Option<String>,
    pub artifacts: Vec<ArtifactId>,
}

impl Target {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: TargetId::new(),
            name: name.into(),
            description: None,
            artifacts: Vec::new(),
        }
    }

    pub fn attach_artifact(&mut self, artifact_id: ArtifactId) {
        if !self.artifacts.contains(&artifact_id) {
            self.artifacts.push(artifact_id);
        }
    }

    pub fn update(
        &mut self,
        name: impl Into<String>,
        description: Option<String>,
    ) {
        self.name = name.into();
        self.description = description;
    }
}
