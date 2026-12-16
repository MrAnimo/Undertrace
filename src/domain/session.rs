use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{
    analysis::{Analysis, AnalysisMode, AnalysisStatus},
    artifact::Artifact,
    evidence::Evidence,
    hypothesis::Hypothesis,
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

    #[error("Observation is referenced by evidence")]
    ObservationInUseByEvidence,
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

    pub fn update_observation(
        &mut self,
        observation_id: ObservationId,
        artifact_id: Option<ArtifactId>,
        target_id: Option<TargetId>,
        payload: super::observation::ObservationPayload,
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

        let observation = self
            .observations
            .iter_mut()
            .find(|o| o.id == observation_id)
            .ok_or(SessionError::ObservationNotFound)?;

        observation.artifact_id = artifact_id;
        observation.target_id = target_id;
        observation.payload = payload;

        Ok(())
    }

    pub fn remove_observation(
        &mut self,
        observation_id: ObservationId,
    ) -> Result<(), SessionError> {
        let index = self
            .observations
            .iter()
            .position(|o| o.id == observation_id)
            .ok_or(SessionError::ObservationNotFound)?;

        if self
            .evidence
            .iter()
            .any(|e| e.observation_id == Some(observation_id))
        {
            return Err(SessionError::ObservationInUseByEvidence);
        }

        self.observations.remove(index);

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
        if let Some(observation_id) = evidence.observation_id {
            if !self
                .observations
                .iter()
                .any(|o| o.id == observation_id)
            {
                return Err(SessionError::ObservationNotFound);
            }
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

    pub fn update_evidence(
        &mut self,
        evidence_id: EvidenceId,
        observation_id: Option<ObservationId>,
        interpretation: Option<String>,
    ) -> Result<(), SessionError> {
        if let Some(observation_id) = observation_id {
            if !self
                .observations
                .iter()
                .any(|o| o.id == observation_id)
            {
                return Err(SessionError::ObservationNotFound);
            }
        }

        let evidence = self
            .evidence
            .iter_mut()
            .find(|e| e.id == evidence_id)
            .ok_or(SessionError::EvidenceNotFound)?;

        evidence.update(observation_id, interpretation);

        Ok(())
    }

    pub fn detach_observation(
        &mut self,
        evidence_id: EvidenceId,
    ) -> Result<(), SessionError> {
        let evidence = self
            .evidence
            .iter_mut()
            .find(|e| e.id == evidence_id)
            .ok_or(SessionError::EvidenceNotFound)?;

        evidence.observation_id = None;

        Ok(())
    }

    pub fn remove_evidence(
        &mut self,
        evidence_id: EvidenceId,
    ) -> Result<(), SessionError> {
        let index = self.evidence
            .iter()
            .position(|e| e.id == evidence_id)
            .ok_or(SessionError::EvidenceNotFound)?;

        self.evidence.remove(index);

        for hypothesis in &mut self.hypotheses {
            hypothesis.detach_evidence(evidence_id);
        }

        Ok(())
    }

    pub fn detach_evidence(
        &mut self,
        hypothesis_id: HypothesisId,
        evidence_id: EvidenceId,
    ) -> Result<(), SessionError> {
        if !self.evidence.iter().any(|e| e.id == evidence_id) {
            return Err(SessionError::EvidenceNotFound);
        }

        let hypothesis = self.hypotheses
            .iter_mut()
            .find(|h| h.id == hypothesis_id)
            .ok_or(SessionError::HypothesisNotFound)?;

        hypothesis.detach_evidence(evidence_id);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::analysis::AnalysisMode;
    use crate::domain::observation::{
        ObservationPayload,
        ObservationSource,
    };

    fn add_test_observation(
        session: &mut InvestigationSession,
    ) -> ObservationId {
        let observation = Observation::new(
            ObservationSource::UserInput,
            ObservationPayload::Custom {
                kind: "test".into(),
                data: "test observation".into(),
            },
        );

        let observation_id = observation.id;

        session.add_observation(observation).unwrap();

        observation_id
    }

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

    #[test]
    fn update_evidence_preserves_id_and_updates_fields() {
        let mut session = InvestigationSession::new("Test");

        let observation_id = add_test_observation(&mut session);
        let updated_observation_id = add_test_observation(&mut session);

        let evidence = Evidence::new(Some(observation_id));
        let evidence_id = evidence.id;

        session.add_evidence(evidence).unwrap();

        session
            .update_evidence(
                evidence_id,
                Some(updated_observation_id),
                Some("Updated interpretation".into()),
            )
            .unwrap();

        let updated_evidence = session
            .evidence
            .iter()
            .find(|e| e.id == evidence_id)
            .unwrap();

        assert_eq!(updated_evidence.id, evidence_id);
        assert_eq!(
            updated_evidence.observation_id,
            Some(updated_observation_id)
        );
        assert_eq!(
            updated_evidence.interpretation.as_deref(),
            Some("Updated interpretation")
        );
    }

    #[test]
    fn update_evidence_rejects_nonexistent_observation() {
        let mut session = InvestigationSession::new("Test");

        let observation_id = add_test_observation(&mut session);

        let evidence = Evidence::new(Some(observation_id));
        let evidence_id = evidence.id;

        session.add_evidence(evidence).unwrap();

        let result = session.update_evidence(
            evidence_id,
            Some(ObservationId::new()),
            Some("Invalid update".into()),
        );

        assert!(matches!(
            result,
            Err(SessionError::ObservationNotFound)
        ));

        let evidence = &session.evidence[0];

        assert_eq!(evidence.id, evidence_id);
        assert_eq!(evidence.observation_id, Some(observation_id));
        assert!(evidence.interpretation.is_none());
    }

    #[test]
    fn remove_evidence_clears_hypothesis_references() {
        let mut session = InvestigationSession::new("Test");

        let observation_id = add_test_observation(&mut session);

        let evidence = Evidence::new(Some(observation_id));
        let evidence_id = evidence.id;

        session.add_evidence(evidence).unwrap();

        let mut first_hypothesis = Hypothesis::new(
            "First hypothesis",
            "First explanation",
        );

        let first_hypothesis_id = first_hypothesis.id;

        first_hypothesis.attach_evidence(evidence_id);

        let mut second_hypothesis = Hypothesis::new(
            "Second hypothesis",
            "Second explanation",
        );

        let second_hypothesis_id = second_hypothesis.id;

        second_hypothesis.attach_evidence(evidence_id);

        session.add_hypothesis(first_hypothesis).unwrap();
        session.add_hypothesis(second_hypothesis).unwrap();

        session.remove_evidence(evidence_id).unwrap();

        assert!(session.evidence.is_empty());

        assert!(
            session.hypotheses
                .iter()
                .all(|h| !h.evidence.contains(&evidence_id))
        );

        assert_eq!(session.hypotheses.len(), 2);
        assert!(session.hypotheses.iter().any(|h| h.id == first_hypothesis_id));
        assert!(session.hypotheses.iter().any(|h| h.id == second_hypothesis_id));
    }

    #[test]
    fn detach_evidence_preserves_other_relationships() {
        let mut session = InvestigationSession::new("Test");

        let observation_id = add_test_observation(&mut session);

        let evidence = Evidence::new(Some(observation_id));
        let evidence_id = evidence.id;

        session.add_evidence(evidence).unwrap();

        let mut first_hypothesis = Hypothesis::new(
            "First hypothesis",
            "First explanation",
        );

        let first_hypothesis_id = first_hypothesis.id;

        first_hypothesis.attach_evidence(evidence_id);

        let mut second_hypothesis = Hypothesis::new(
            "Second hypothesis",
            "Second explanation",
        );

        let second_hypothesis_id = second_hypothesis.id;

        second_hypothesis.attach_evidence(evidence_id);

        session.add_hypothesis(first_hypothesis).unwrap();
        session.add_hypothesis(second_hypothesis).unwrap();

        session
            .detach_evidence(first_hypothesis_id, evidence_id)
            .unwrap();

        assert_eq!(session.evidence.len(), 1);

        let first = session.hypotheses
            .iter()
            .find(|h| h.id == first_hypothesis_id)
            .unwrap();

        let second = session.hypotheses
            .iter()
            .find(|h| h.id == second_hypothesis_id)
            .unwrap();

        assert!(!first.evidence.contains(&evidence_id));
        assert!(second.evidence.contains(&evidence_id));
    }

    #[test]
    fn detach_evidence_validates_references() {
        let mut session = InvestigationSession::new("Test");

        let observation_id = add_test_observation(&mut session);

        let evidence = Evidence::new(Some(observation_id));
        let evidence_id = evidence.id;

        session.add_evidence(evidence).unwrap();

        let nonexistent_hypothesis_id = HypothesisId::new();

        let result = session.detach_evidence(
            nonexistent_hypothesis_id,
            evidence_id,
        );

        assert!(matches!(
            result,
            Err(SessionError::HypothesisNotFound)
        ));

        let hypothesis = Hypothesis::new(
            "Test hypothesis",
            "Test explanation",
        );

        let hypothesis_id = hypothesis.id;

        session.add_hypothesis(hypothesis).unwrap();

        let result = session.detach_evidence(
            hypothesis_id,
            EvidenceId::new(),
        );

        assert!(matches!(
            result,
            Err(SessionError::EvidenceNotFound)
        ));
    }

    #[test]
    fn cannot_remove_observation_referenced_by_evidence() {
        let mut session = InvestigationSession::new("Test");

        let observation_id = add_test_observation(&mut session);

        let evidence = Evidence::new(Some(observation_id));
        session.add_evidence(evidence).unwrap();

        let result = session.remove_observation(observation_id);

        assert!(matches!(
            result,
            Err(SessionError::ObservationInUseByEvidence)
        ));

        assert_eq!(session.observations.len(), 1);
        assert_eq!(session.evidence.len(), 1);
    }

    #[test]
    fn can_remove_observation_after_detaching_evidence() {
        let mut session = InvestigationSession::new("Test");

        let observation_id = add_test_observation(&mut session);

        let evidence = Evidence::new(Some(observation_id));
        let evidence_id = evidence.id;

        session.add_evidence(evidence).unwrap();
        session.detach_observation(evidence_id).unwrap();

        session.remove_observation(observation_id).unwrap();

        assert!(session.observations.is_empty());
        assert_eq!(session.evidence.len(), 1);
        assert_eq!(session.evidence[0].observation_id, None);
    }

    #[test]
    fn can_create_evidence_without_observation() {
        let mut session = InvestigationSession::new("Test");

        let evidence = Evidence::new(None);
        let evidence_id = evidence.id;

        session.add_evidence(evidence).unwrap();

        assert_eq!(session.evidence.len(), 1);
        assert_eq!(session.evidence[0].id, evidence_id);
        assert_eq!(session.evidence[0].observation_id, None);
    }
}
