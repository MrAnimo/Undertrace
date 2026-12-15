use serde::{Deserialize, Serialize};

use super::ids::{EvidenceId, HypothesisId, ObservationId};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HypothesisStatus {
    Open,
    Supported,
    Challenged,
    Rejected,
    Archived,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evidence {
    pub id: EvidenceId,
    pub observation_id: ObservationId,
    pub interpretation: Option<String>,
}

impl Evidence {
    pub fn new(observation_id: ObservationId) -> Self {
        Self {
            id: EvidenceId::new(),
            observation_id,
            interpretation: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hypothesis {
    pub id: HypothesisId,
    pub title: String,
    pub explanation: String,
    pub status: HypothesisStatus,
    pub evidence: Vec<EvidenceId>,
}

impl Hypothesis {
    pub fn new(title: impl Into<String>, explanation: impl Into<String>) -> Self {
        Self {
            id: HypothesisId::new(),
            title: title.into(),
            explanation: explanation.into(),
            status: HypothesisStatus::Open,
            evidence: Vec::new(),
        }
    }

    pub fn attach_evidence(&mut self, evidence_id: EvidenceId) {
        if !self.evidence.contains(&evidence_id) {
            self.evidence.push(evidence_id);
        }
    }

    pub fn detach_evidence(&mut self, evidence_id: EvidenceId) {
        self.evidence.retain(|id| *id != evidence_id);
    }
}
