use serde::{Deserialize, Serialize};

use super::ids::{EvidenceId, ObservationId};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evidence {
    pub id: EvidenceId,
    pub observation_id: Option<ObservationId>,
    pub interpretation: Option<String>,
}

impl Evidence {
    pub fn new(observation_id: Option<ObservationId>) -> Self {
        Self {
            id: EvidenceId::new(),
            observation_id,
            interpretation: None,
        }
    }

    pub fn update(
        &mut self,
        observation_id: Option<ObservationId>,
        interpretation: Option<String>,
    ) {
        self.observation_id = observation_id;
        self.interpretation = interpretation;
    }
}
