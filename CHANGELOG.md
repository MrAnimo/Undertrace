
# Changelog

All notable changes to Undertrace are documented in this file.

The format follows Keep a Changelog conventions. Versioning follows Semantic Versioning.

## [Unreleased]

## [0.2.0] - 2026-12-13

### Added

- Analysis management subsystem.
- Analysis modes and lifecycle statuses.
- Radare2 backend integration.
- Radare2 session manager with worker-oriented execution.
- Interactive Radare2 desktop console.
- ANSI output parsing and rendering.
- Binary information and section inspection.
- Artifact creation, editing, and removal through the GUI.
- Target creation, editing, and removal through the GUI.
- Target–Artifact association management.
- Compute API with typed operations, results, and execution metadata.
- CPU computation backend.
- GPU computation backend using wgpu.
- GPU adapter discovery and capability inspection.
- Compute execution policies: `Auto`, `CpuOnly`, and `GpuOnly`.
- Compute manager.
- Asynchronous Compute Runtime.
- Request identifiers and runtime execution events.
- Compute desktop interface.
- Analysis, Compute, and Radare2 desktop views.
- Investigation views for observations, hypotheses, and evidence.
- Expanded domain support for analyses and targets.

### Changed

- Expanded the initial investigation-oriented domain foundation into a multi-subsystem application.
- Integrated analysis and compute capabilities into the desktop application.
- Improved application lifecycle management for compute and Radare2 sessions.

### Fixed

- Corrected Radare2 backend shutdown lifecycle to ensure sessions are closed through the appropriate backend implementation.

## [0.1.0] - 2026-12-06

### Added

- Initial Rust project foundation.
- Typed identifiers for investigation entities.
- Initial investigation session model.
- Artifact and observation domain entities.
- Hypothesis and evidence domain entities.
- Serde serialization and deserialization support.
- Initial project structure and documentation.

[Unreleased]: https://github.com/MrAnimo/Undertrace/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/MrAnimo/Undertrace/releases/tag/v0.2.0
[0.1.0]: https://github.com/MrAnimo/Undertrace/releases/tag/v0.1.0
