# Undertrace

**Runtime Investigation Environment**

Undertrace is a Rust-based environment for investigating software artifacts, managing analysis sessions, interacting with Radare2, and executing computational workloads across CPU and GPU backends.

It combines an investigation-oriented domain model with a native desktop interface and specialized subsystems for binary analysis and hardware-accelerated computation.

**Current version:** `0.2.0`

## Overview

Undertrace is organized around an investigation session.

An investigation can contain targets, artifacts, analyses, observations, hypotheses, and evidence. These entities provide a structured context in which technical findings can be recorded and related to the subjects being investigated.

The application currently integrates two specialized technical subsystems:

- **Radare2:** provides binary analysis sessions and an interactive command console.
- **Compute:** provides CPU/GPU execution through a unified API, backend selection policies, and an asynchronous runtime.

## Project direction

Undertrace aims to provide an extensible environment for structured
runtime investigation.

Its central objective is to connect technical execution and analysis
with an explicit investigation context, allowing artifacts, targets,
observations, hypotheses, and evidence to be managed as related
entities rather than isolated records.

The project is being developed around three complementary capabilities:

- **Investigation context:** represent the subjects, artifacts,
  observations, hypotheses, and evidence involved in an investigation.
- **Technical analysis:** integrate specialized tools and backends
  capable of examining software artifacts and their execution.
- **Computational execution:** provide a unified infrastructure for
  executing workloads across different hardware backends.

The long-term direction is to develop these capabilities into a
coherent investigation environment where technical operations,
observations, and investigative reasoning can be connected and
examined together.

## Features

### Investigation management

- Investigation sessions and typed entity identifiers.
- Artifact creation, editing, and removal.
- Target creation, editing, and removal.
- Many-to-many associations between targets and artifacts.
- Analysis creation, status management, and removal.
- Observation, hypothesis, and evidence domain models.

### Artifact management

Artifacts represent files or other technical inputs associated with an investigation.

The desktop interface supports:

- Creating and editing artifact metadata.
- Selecting an artifact file.
- Managing artifact format, architecture, and source metadata.
- Associating artifacts with investigation targets.
- Removing associations and deleting artifacts.

### Target management

Targets represent subjects within an investigation.

The interface supports:

- Creating and editing targets.
- Categorizing targets.
- Associating multiple artifacts with targets.
- Removing associations and deleting targets.

### Analysis management

Undertrace includes an analysis domain with the following modes:

- Static analysis.
- Execution-flow analysis.

Analysis records have explicit lifecycle states:

- Pending.
- Running.
- Completed.
- Failed.
- Cancelled.

The desktop interface currently supports creating static analyses, changing their status, opening them through Radare2, and removing them.

The existence of an execution-flow analysis mode does not imply that an execution-flow analysis engine is already implemented.

### Radare2 integration

Undertrace integrates Radare2 through an analysis backend and session manager.

Current capabilities include:

- Opening analysis sessions for artifacts.
- Executing Radare2 commands.
- Retrieving binary information.
- Retrieving binary sections.
- Managing multiple analysis sessions.
- Closing analysis sessions.
- Interactive console output with ANSI formatting.
- Command history and configurable output history.

### Compute subsystem

Undertrace provides a unified computation interface with:

- CPU execution backend.
- GPU execution backend using wgpu.
- GPU adapter discovery and capability inspection.
- Backend selection and execution metadata.
- Explicit execution policies.

Available policies:

| Policy | Behavior |
|---|---|
| `Auto` | Selects an available backend according to the compute manager's selection and fallback logic. |
| `CpuOnly` | Requires CPU execution. |
| `GpuOnly` | Requires GPU execution. |

The currently implemented operation is vector addition (`VectorAdd`), returning a vector result.

Execution metadata includes the selected backend, adapter information, and fallback information when applicable.

### Asynchronous Compute Runtime

The compute runtime provides an asynchronous execution interface.

Current capabilities include:

- Runtime initialization.
- Asynchronous request submission.
- Request identifiers for correlating results.
- Execution completion and failure events.
- Runtime state inspection.
- Explicit shutdown.

The desktop interface integrates runtime initialization, execution status, pending requests, results, errors, and shutdown.

### Investigation records

The domain and desktop views include:

- Observations describing instructions, register changes, memory changes, and custom data.
- Hypotheses with explicit statuses.
- Evidence entries referencing observations.
- Relationships between evidence and hypotheses.

The current GUI provides read-only views for observations, hypotheses, and evidence. Their presence in the domain model should not be confused with complete editing workflows.

## Architecture

The project is organized into four primary modules:

- `domain`: investigation entities and relationships.
- `analysis`: analysis management and specialized analysis backends.
- `compute`: computation APIs, backends, policies, capabilities, and runtime.
- `gui`: desktop application, views, helpers, and visual theme.

See [ARCHITECTURE.md](ARCHITECTURE.md) for a more detailed description.

## Current development status

Version `0.2.0` represents a substantial expansion beyond the initial domain foundation.

The project currently has a working desktop application, artifact and target management, analysis lifecycle management, Radare2 integration, and CPU/GPU computation infrastructure.

Some areas remain intentionally incomplete:

- Persistent investigation storage and session recovery.
- Export and import workflows.
- Full editing workflows for observations, hypotheses, and evidence.
- A complete execution-flow analysis engine.
- Additional computation operations.
- Broader runtime investigation capabilities.
- Automated integration between analysis results and investigation records.

These are development directions, not claims about existing functionality.

## Scope and limitations

Undertrace is under active development.

Its current capabilities should be understood in terms of the
implemented subsystems and workflows described in this document.

The project does not yet provide a complete runtime instrumentation
environment, a comprehensive dynamic analysis engine, or a persistent
investigation management workflow.

Architectural components and domain models may exist before their
corresponding user-facing workflows or specialized execution engines
are fully implemented.

Future capabilities described in this repository represent development
objectives, not guarantees of current functionality.

## Running

Build the project:

```bash
cargo build
```

Run the desktop application:

```bash
cargo run --bin desktop
```

The project also contains dedicated executables for exercising the compute manager, compute runtime, and Radare2 integration.

For example:

```bash
cargo run --bin compute_test
cargo run --bin compute_runtime_test
```

Radare2 must be available in the execution environment for the Radare2 integration to operate.

## Technology

- Rust, edition 2024.
- egui / eframe.
- Serde and serde_json.
- UUID.
- thiserror.
- r2pipe.
- wgpu.
- pollster.
- rfd.

## License

Undertrace is distributed under the GNU Affero General Public License v3.0.

See [LICENSE](LICENSE) for the full license text.
