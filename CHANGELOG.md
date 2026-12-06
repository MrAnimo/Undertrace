# Changelog

All notable changes to Undertrace will be documented in this file.

The project currently follows a simplified Keep a Changelog structure.

## [0.1.0] - 2026-12-06

### Added

- Initial Rust project.
- Domain module structure.
- Typed identifiers:
  - `SessionId`
  - `ArtifactId`
  - `ObservationId`
  - `HypothesisId`
  - `EvidenceId`
- Artifact representation.
- Observation sources:
  - Static analysis
  - Trace import
  - Live capture
  - User input
- Observation payload types:
  - Instructions
  - Register changes
  - Memory changes
  - Custom observations
- Hypothesis representation and status.
- Evidence representation and association with hypotheses.
- Initial `InvestigationSession` model.
- Basic session operations:
  - Add artifacts
  - Add observations
  - Add hypotheses
  - Add evidence
  - Attach evidence to hypotheses
- Serde serialization and deserialization support.
- Initial executable entry point.

### Notes

This release establishes the initial domain foundation.

Disassembly, runtime instrumentation, trace replay, persistent storage, export, GUI, and TUI functionality have not yet been implemented.