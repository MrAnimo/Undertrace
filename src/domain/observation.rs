use serde::{Deserialize, Serialize};

use super::ids::{ArtifactId, ObservationId, TargetId};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ObservationSource {
    StaticAnalysis,
    TraceImport,
    LiveCapture,
    UserInput,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ObservationPayload {
    Instruction {
        address: u64,
        bytes: Vec<u8>,
        mnemonic: Option<String>,
    },

    RegisterChange {
        register: String,
        previous: Option<u64>,
        current: u64,
    },

    MemoryChange {
        address: u64,
        previous: Option<Vec<u8>>,
        current: Vec<u8>,
    },

    Custom {
        kind: String,
        data: serde_json::Value,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub id: ObservationId,
    pub artifact_id: Option<ArtifactId>,
    pub source: ObservationSource,
    pub timestamp: Option<u64>,
    pub payload: ObservationPayload,
    pub target_id: Option<TargetId>,
}

impl Observation {
    pub fn new(source: ObservationSource, payload: ObservationPayload) -> Self {
        Self {
            id: ObservationId::new(),
            artifact_id: None,
            source,
            timestamp: None,
            payload,
            target_id: None,
        }
    }
}
