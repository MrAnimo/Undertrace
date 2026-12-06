use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{
    artifact::Artifact,
    hypothesis::{Evidence, Hypothesis},
    ids::*,
    observation::Observation,
};

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("Artifact not found")]
    ArtifactNotFound,

    #[error("Observation not found")]
    ObservationNotFound,

    #[error("Evidence not found")]
    EvidenceNotFound,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestigationSession {
    pub id: SessionId,
    pub name: String,

    pub artifacts: Vec<Artifact>,
    pub observations: Vec<Observation>,
    pub hypotheses: Vec<Hypothesis>,
    pub evidence: Vec<Evidence>,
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
        }
    }

    pub fn add_artifact(&mut self, artifact: Artifact) {
        self.artifacts.push(artifact);
    }

    pub fn add_observation(&mut self, observation: Observation) -> Result<(), SessionError> {
        if let Some(id) = observation.artifact_id {
            if !self.artifacts.iter().any(|a| a.id == id) {
                return Err(SessionError::ArtifactNotFound);
            }
        }

        self.observations.push(observation);
        Ok(())
    }

    pub fn add_hypothesis(&mut self, hypothesis: Hypothesis) {
        self.hypotheses.push(hypothesis);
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
        if !self.evidence.iter().any(|e| e.id == evidence_id) {
            return Err(SessionError::EvidenceNotFound);
        }

        let hypothesis = self
            .hypotheses
            .iter_mut()
            .find(|h| h.id == hypothesis_id)
            .ok_or(SessionError::EvidenceNotFound)?;

        hypothesis.attach_evidence(evidence_id);

        Ok(())
    }
}
