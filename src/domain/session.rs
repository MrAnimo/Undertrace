use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{
    artifact::Artifact,
    hypothesis::{Evidence, Hypothesis},
    ids::*,
    observation::Observation,
    target::{Target, TargetCategory},
};

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("Artifact not found")]
    ArtifactNotFound,

    #[error("Observation not found")]
    ObservationNotFound,

    #[error("Evidence not found")]
    EvidenceNotFound,

    #[error("Hypothesis not found")]
    HypothesisNotFound,

    #[error("Target not found")]
    TargetNotFound,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestigationSession {
    pub id: SessionId,
    pub name: String,

    pub artifacts: Vec<Artifact>,
    pub observations: Vec<Observation>,
    pub hypotheses: Vec<Hypothesis>,
    pub evidence: Vec<Evidence>,
    pub targets: Vec<Target>,
}

impl InvestigationSession {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: SessionId::new(),
            name: name.into(),
            artifacts: Vec::new(),
            observations: Vec::new(),
            hypotheses: Vec::new(),
            evidence: Vec::new(),
            targets: Vec::new(),
        }
    }

    pub fn add_artifact(&mut self, artifact: Artifact) {
        self.artifacts.push(artifact);
    }

    pub fn update_artifact(
        &mut self,
        artifact_id: ArtifactId,
        name: impl Into<String>,
        description: Option<String>,
        path: impl Into<std::path::PathBuf>,
        format: Option<String>,
        architecture: Option<String>,
        source: Option<String>,
    ) -> Result<(), SessionError> {
        let artifact = self
            .artifacts
            .iter_mut()
            .find(|a| a.id == artifact_id)
            .ok_or(SessionError::ArtifactNotFound)?;

        artifact.update(
            name,
            description,
            path,
            format,
            architecture,
            source,
        );

        Ok(())
    }

    pub fn remove_artifact(
        &mut self,
        artifact_id: ArtifactId,
    ) -> Result<(), SessionError> {
        let index = self
            .artifacts
            .iter()
            .position(|a| a.id == artifact_id)
            .ok_or(SessionError::ArtifactNotFound)?;

        self.artifacts.remove(index);

        for target in &mut self.targets {
            target.artifacts.retain(|id| *id != artifact_id);
        }

        for observation in &mut self.observations {
            if observation.artifact_id == Some(artifact_id) {
                observation.artifact_id = None;
            }
        }

        Ok(())
    }

    pub fn add_observation(&mut self, observation: Observation) -> Result<(), SessionError> {
        if let Some(id) = observation.artifact_id {
            if !self.artifacts.iter().any(|a| a.id == id) {
                return Err(SessionError::ArtifactNotFound);
            }
        }

        if let Some(id) = observation.target_id {
            if !self.targets.iter().any(|t| t.id == id) {
                return Err(SessionError::TargetNotFound);
            }
        }

        self.observations.push(observation);
        Ok(())
    }

    pub fn add_hypothesis(&mut self, hypothesis: Hypothesis) -> Result<(), SessionError> {
        for evidence_id in &hypothesis.evidence {
            if !self.evidence.iter().any(|e| e.id == *evidence_id) {
                return Err(SessionError::EvidenceNotFound);
            }
        }

        self.hypotheses.push(hypothesis);
        Ok(())
    }

    pub fn add_evidence(&mut self, evidence: Evidence) -> Result<(), SessionError> {
        if !self
            .observations
            .iter()
            .any(|o| o.id == evidence.observation_id)
        {
            return Err(SessionError::ObservationNotFound);
        }

        self.evidence.push(evidence);
        Ok(())
    }

    pub fn attach_evidence(
        &mut self,
        hypothesis_id: HypothesisId,
        evidence_id: EvidenceId,
    ) -> Result<(), SessionError> {
        let hypothesis = self
            .hypotheses
            .iter_mut()
            .find(|h| h.id == hypothesis_id)
            .ok_or(SessionError::HypothesisNotFound)?;

        if !self.evidence.iter().any(|e| e.id == evidence_id) {
            return Err(SessionError::EvidenceNotFound);
        }

        hypothesis.attach_evidence(evidence_id);

        Ok(())
    }

    pub fn add_target(&mut self, target: Target) {
        self.targets.push(target);
    }

    pub fn associate_artifact(
        &mut self,
        target_id: TargetId,
        artifact_id: ArtifactId,
    ) -> Result<(), SessionError> {
        if !self.artifacts.iter().any(|a| a.id == artifact_id) {
            return Err(SessionError::ArtifactNotFound);
        }

        let target = self
            .targets
            .iter_mut()
            .find(|t| t.id == target_id)
            .ok_or(SessionError::TargetNotFound)?;

        target.attach_artifact(artifact_id);

        Ok(())
    }

    pub fn disassociate_artifact(
        &mut self,
        target_id: TargetId,
        artifact_id: ArtifactId,
    ) -> Result<(), SessionError> {
        if !self.artifacts.iter().any(|a| a.id == artifact_id) {
            return Err(SessionError::ArtifactNotFound);
        }

        let target = self
            .targets
            .iter_mut()
            .find(|t| t.id == target_id)
            .ok_or(SessionError::TargetNotFound)?;

        target.detach_artifact(artifact_id);

        Ok(())
    }

    pub fn update_target(
        &mut self,
        target_id: TargetId,
        name: impl Into<String>,
        description: Option<String>,
        category: TargetCategory,
    ) -> Result<(), SessionError> {
        let target = self
            .targets
            .iter_mut()
            .find(|t| t.id == target_id)
            .ok_or(SessionError::TargetNotFound)?;

        target.update(name, description, category);

        Ok(())
    }

    pub fn remove_target(&mut self, target_id: TargetId) -> Result<(), SessionError> {
        let index = self
            .targets
            .iter()
            .position(|t| t.id == target_id)
            .ok_or(SessionError::TargetNotFound)?;

        self.targets.remove(index);

        for observation in &mut self.observations {
            if observation.target_id == Some(target_id) {
                observation.target_id = None;
            }
        }

        Ok(())
    }
}
