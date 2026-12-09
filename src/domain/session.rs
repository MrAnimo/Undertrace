use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{
    analysis::{Analysis, AnalysisMode, AnalysisStatus},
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

    #[error("Analysis not found")]
    AnalysisNotFound,

    #[error("Artifact is referenced by an analysis")]
    ArtifactInUseByAnalysis,

    #[error("Target is referenced by an analysis")]
    TargetInUseByAnalysis,

    #[error("Static analysis requires an artifact")]
    StaticAnalysisRequiresArtifact,

    #[error("Execution flow requires a target")]
    ExecutionFlowRequiresTarget,

    #[error("Analysis requires at least one reference")]
    AnalysisRequiresReference,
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

    #[serde(default)]
    pub analyses: Vec<Analysis>,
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
            analyses: Vec::new(),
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

        if self
            .analyses
            .iter()
            .any(|analysis| analysis.artifact_id == Some(artifact_id))
        {
            return Err(SessionError::ArtifactInUseByAnalysis);
        }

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

        if self
            .analyses
            .iter()
            .any(|analysis| analysis.target_id == Some(target_id))
        {
            return Err(SessionError::TargetInUseByAnalysis);
        }

        self.targets.remove(index);

        for observation in &mut self.observations {
            if observation.target_id == Some(target_id) {
                observation.target_id = None;
            }
        }

        Ok(())
    }

    pub fn add_analysis(
        &mut self,
        mode: AnalysisMode,
        artifact_id: Option<ArtifactId>,
        target_id: Option<TargetId>,
    ) -> Result<AnalysisId, SessionError> {
        self.validate_analysis(mode, artifact_id, target_id)?;

        let analysis = Analysis::new(mode, artifact_id, target_id);
        let analysis_id = analysis.id;

        self.analyses.push(analysis);

        Ok(analysis_id)
    }

    pub fn update_analysis(
        &mut self,
        analysis_id: AnalysisId,
        mode: AnalysisMode,
        artifact_id: Option<ArtifactId>,
        target_id: Option<TargetId>,
    ) -> Result<(), SessionError> {
        self.validate_analysis(mode, artifact_id, target_id)?;

        let analysis = self
            .analyses
            .iter_mut()
            .find(|a| a.id == analysis_id)
            .ok_or(SessionError::AnalysisNotFound)?;

        analysis.update(mode, artifact_id, target_id);

        Ok(())
    }

    pub fn set_analysis_status(
        &mut self,
        analysis_id: AnalysisId,
        status: AnalysisStatus,
    ) -> Result<(), SessionError> {
        let analysis = self
            .analyses
            .iter_mut()
            .find(|a| a.id == analysis_id)
            .ok_or(SessionError::AnalysisNotFound)?;

        analysis.set_status(status);

        Ok(())
    }

    pub fn remove_analysis(
        &mut self,
        analysis_id: AnalysisId,
    ) -> Result<(), SessionError> {
        let index = self
            .analyses
            .iter()
            .position(|a| a.id == analysis_id)
            .ok_or(SessionError::AnalysisNotFound)?;

        self.analyses.remove(index);

        Ok(())
    }

    fn validate_analysis(
        &self,
        mode: AnalysisMode,
        artifact_id: Option<ArtifactId>,
        target_id: Option<TargetId>,
    ) -> Result<(), SessionError> {
        if let Some(id) = artifact_id {
            if !self.artifacts.iter().any(|a| a.id == id) {
                return Err(SessionError::ArtifactNotFound);
            }
        }

        if let Some(id) = target_id {
            if !self.targets.iter().any(|t| t.id == id) {
                return Err(SessionError::TargetNotFound);
            }
        }

        match mode {
            AnalysisMode::Static if artifact_id.is_none() => {
                return Err(SessionError::StaticAnalysisRequiresArtifact);
            }

            AnalysisMode::ExecutionFlow if target_id.is_none() => {
                return Err(SessionError::ExecutionFlowRequiresTarget);
            }

            _ => {}
        }

        if artifact_id.is_none() && target_id.is_none() {
            return Err(SessionError::AnalysisRequiresReference);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::analysis::AnalysisMode;

    #[test]
    fn create_static_analysis_for_artifact() {
        let mut session = InvestigationSession::new("Test");

        let artifact = Artifact::new(
            "Firmware",
            "/tmp/firmware.bin",
        );

        let artifact_id = artifact.id;

        session.add_artifact(artifact);

        let analysis_id = session
            .add_analysis(
                AnalysisMode::Static,
                Some(artifact_id),
                None,
            )
            .unwrap();

        assert_eq!(session.analyses.len(), 1);
        assert_eq!(session.analyses[0].id, analysis_id);
        assert_eq!(
            session.analyses[0].artifact_id,
            Some(artifact_id)
        );
        assert_eq!(
            session.analyses[0].mode,
            AnalysisMode::Static
        );
    }

    #[test]
    fn static_analysis_requires_artifact() {
        let mut session = InvestigationSession::new("Test");

        let result = session.add_analysis(
            AnalysisMode::Static,
            None,
            None,
        );

        assert!(matches!(
            result,
            Err(SessionError::StaticAnalysisRequiresArtifact)
        ));

        assert!(session.analyses.is_empty());
    }

    #[test]
    fn static_analysis_rejects_nonexistent_artifact() {
        let mut session = InvestigationSession::new("Test");

        let artifact = Artifact::new(
            "Firmware",
            "/tmp/firmware.bin",
        );

        let result = session.add_analysis(
            AnalysisMode::Static,
            Some(artifact.id),
            None,
        );

        assert!(matches!(
            result,
            Err(SessionError::ArtifactNotFound)
        ));

        assert!(session.analyses.is_empty());
    }

    #[test]
    fn cannot_remove_artifact_used_by_analysis() {
        let mut session = InvestigationSession::new("Test");

        let artifact = Artifact::new(
            "Firmware",
            "/tmp/firmware.bin",
        );

        let artifact_id = artifact.id;

        session.add_artifact(artifact);

        session
            .add_analysis(
                AnalysisMode::Static,
                Some(artifact_id),
                None,
            )
            .unwrap();

        let result = session.remove_artifact(artifact_id);

        assert!(matches!(
            result,
            Err(SessionError::ArtifactInUseByAnalysis)
        ));

        assert_eq!(session.artifacts.len(), 1);
        assert_eq!(session.analyses.len(), 1);
    }
}
