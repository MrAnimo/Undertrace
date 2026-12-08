use serde::{Deserialize, Serialize};

use super::ids::{ArtifactId, TargetId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetCategory {
    Unclassified,
    Device,
    System,
    Process,
    Component,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Target {
    pub id: TargetId,
    pub name: String,
    pub description: Option<String>,
    pub category: TargetCategory,
    pub artifacts: Vec<ArtifactId>,
}

impl Target {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: TargetId::new(),
            name: name.into(),
            description: None,
            category: TargetCategory::Unclassified,
            artifacts: Vec::new(),
        }
    }

    pub fn attach_artifact(&mut self, artifact_id: ArtifactId) {
        if !self.artifacts.contains(&artifact_id) {
            self.artifacts.push(artifact_id);
        }
    }
    pub fn detach_artifact(&mut self, artifact_id: ArtifactId) {
        self.artifacts.retain(|id| *id != artifact_id);
    }

    pub fn update(
        &mut self,
        name: impl Into<String>,
        description: Option<String>,
        category: TargetCategory,
    ) {
        self.name = name.into();
        self.description = description;
        self.category = category;
    }
}
