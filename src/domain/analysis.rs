use serde::{Deserialize, Serialize};

use super::ids::{AnalysisId, ArtifactId, TargetId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnalysisMode {
    Static,
    ExecutionFlow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnalysisStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analysis {
    pub id: AnalysisId,
    pub mode: AnalysisMode,
    pub status: AnalysisStatus,
    pub artifact_id: Option<ArtifactId>,
    pub target_id: Option<TargetId>,
}

impl Analysis {
    pub fn new(
        mode: AnalysisMode,
        artifact_id: Option<ArtifactId>,
        target_id: Option<TargetId>,
    ) -> Self {
        Self {
            id: AnalysisId::new(),
            mode,
            status: AnalysisStatus::Pending,
            artifact_id,
            target_id,
        }
    }

    pub fn update(
        &mut self,
        mode: AnalysisMode,
        artifact_id: Option<ArtifactId>,
        target_id: Option<TargetId>,
    ) {
        self.mode = mode;
        self.artifact_id = artifact_id;
        self.target_id = target_id;
    }

    pub fn set_status(&mut self, status: AnalysisStatus) {
        self.status = status;
    }
}
