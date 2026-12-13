# Undertrace Architecture

## 1. Architectural overview

Undertrace is organized into four primary subsystems:

1. Domain
2. Analysis
3. Compute
4. GUI

The domain defines the investigation model. Analysis and Compute provide specialized technical capabilities. The GUI exposes these capabilities through a native desktop application.

```text
                         Undertrace
                              |
             +----------------+----------------+
             |                |                |
           Domain           Analysis          Compute
             |                |                |
       Investigation      Radare2          Compute API
         Session           Manager              |
             |                |          +-----+------+
       +-----+------+         |          |            |
       |     |      |      Radare2       CPU          GPU
    Targets Artifacts       Backend      Backend      Backend
       |     |      |                              |
       +-- Associations                         wgpu
             |
       Analyses, Observations,
       Hypotheses, Evidence

                              |
                             GUI
                              |
                 +------------+------------+
                 |            |            |
               Views        Helpers       Theme
```

The diagram describes the project's major modules and their responsibilities. It does not imply that every domain entity is currently editable through the GUI or that every subsystem automatically produces investigation records.

## 2. Domain

Location: `src/domain/`

The domain defines the entities and relationships used to represent an investigation.

### InvestigationSession

`InvestigationSession` is the central container for investigation data.

It manages:

- Artifacts.
- Targets.
- Analyses.
- Observations.
- Hypotheses.
- Evidence.

It exposes operations for creating, updating, removing, and relating supported entities.

### Artifact

An artifact represents a technical input associated with an investigation.

Artifacts can be associated with multiple targets. The session manages these relationships and provides operations to associate and disassociate artifacts.

### Target

A target represents a subject of investigation.

Targets have categories and can reference multiple artifacts. The relationship between targets and artifacts is many-to-many.

### Analysis

An analysis represents an analytical activity associated with an artifact and/or target.

Current analysis modes:

- `Static`
- `ExecutionFlow`

Current lifecycle states:

- `Pending`
- `Running`
- `Completed`
- `Failed`
- `Cancelled`

The domain supports analysis records and status changes. The existence of a mode does not necessarily indicate the existence of its corresponding execution engine.

### Observation

Observations represent recorded technical information.

Current payload variants include:

- `Instruction`
- `RegisterChange`
- `MemoryChange`
- `Custom`

Observations also contain source information and an optional timestamp.

### Hypothesis

Hypotheses represent explanatory propositions within an investigation.

Current statuses:

- `Open`
- `Supported`
- `Challenged`
- `Rejected`
- `Archived`

Hypotheses can reference evidence entries.

### Evidence

Evidence entries reference observations and may contain an interpretation.

Evidence can be linked to hypotheses, allowing recorded observations to support or challenge investigative explanations.

## 3. Analysis subsystem

Location: `src/analysis/`

The analysis subsystem provides management and backend integration for analysis activities.

### Analysis manager

`Radare2Manager` manages Radare2 analysis sessions.

Its public operations include:

- `open_session`
- `execute`
- `close_session`
- `has_session`
- `session_count`
- `try_recv_event`

The manager provides a worker-oriented interface and exposes events to its consumers.

### Static analysis backend

Location: `src/analysis/static_analysis/radare2.rs`

`Radare2Backend` provides the direct interface to Radare2.

Current operations include:

- Opening an artifact.
- Executing commands.
- Retrieving binary information.
- Retrieving binary sections.
- Closing the backend.

The manager and backend separate session management from direct backend interaction.

## 4. Compute subsystem

Location: `src/compute/`

The compute subsystem provides a backend-independent interface for executing computational operations.

### Compute API

Location: `src/compute/api/`

The API defines:

- `ComputeOperation`
- `ComputeResult`
- `ComputeExecution`
- `ComputeBackendKind`
- `ComputeFallbackReason`
- `ComputeError`

The currently implemented operation is `VectorAdd`.

### Backends

Location: `src/compute/backend/`

#### CPU

`CpuBackend` provides CPU execution.

#### GPU

The GPU implementation uses wgpu.

Its supporting components include:

- GPU adapter discovery.
- Adapter capability inspection.
- GPU backend initialization.
- Device information retrieval.

### Capabilities

`ComputeCapabilities` describes the available computation environment.

It includes CPU availability and GPU adapter information.

### Compute policy

`ComputePolicy` controls backend selection:

- `Auto`
- `CpuOnly`
- `GpuOnly`

The policy makes backend requirements explicit rather than hiding them inside individual operations.

### Compute manager

`ComputeManager` provides the synchronous execution interface.

Its responsibilities include:

- Exposing compute capabilities.
- Reporting available GPU backends.
- Executing operations under a selected policy.

### Compute runtime

Location: `src/compute/runtime/`

`ComputeRuntime` provides asynchronous execution.

Its public interface includes:

- Runtime initialization.
- Request submission.
- Event retrieval.
- Completion inspection.
- Timed event retrieval.
- Shutdown.

Requests have identifiers, allowing results and errors to be correlated with their original submissions.

The runtime exposes lifecycle and execution events, including initialization, readiness, completion, failure, and shutdown.

## 5. GUI subsystem

Location: `src/gui/`

The GUI is implemented using egui and eframe.

### Application

`UndertraceApp` maintains the application state, including:

- Current investigation session.
- Selected view.
- Theme configuration.
- Radare2 manager and console state.
- Compute runtime and execution state.
- Artifact and target editing state.

The application initializes a default in-memory investigation session.

### Views

The current desktop application exposes:

| View | Responsibility |
|---|---|
| Overview | Investigation overview. |
| Targets | Target management and artifact associations. |
| Artifacts | Artifact management and target associations. |
| Analyses | Analysis creation, status management, and Radare2 integration. |
| Radare2 | Interactive Radare2 console. |
| Compute | Compute configuration and execution. |
| Observations | Observation inspection. |
| Hypotheses | Hypothesis inspection. |
| Evidence | Evidence inspection. |

Observations, hypotheses, and evidence currently have read-oriented GUI views. The presence of their domain entities does not imply complete GUI authoring workflows.

### Theme

Location: `src/gui/theme/`

The theme subsystem separates visual configuration from the application and its views.

It includes configuration, palette, motion, and styling components.

## 6. Data representation and persistence

The domain entities use Serde serialization and deserialization support.

However, serialization support is not equivalent to an implemented persistence system.

The current desktop application initializes an in-memory investigation session. A complete workflow for saving, loading, exporting, and recovering investigations remains outside the current implemented scope.

## 7. Current architectural boundaries

The following distinctions are important when describing the current implementation:

- Analysis records are domain entities; their existence does not mean every analysis mode has an execution engine.
- Radare2 provides an integrated analysis backend, but its output is not automatically equivalent to a complete investigation record.
- Compute provides an execution infrastructure, but its current operation set is limited.
- Observations, hypotheses, and evidence exist in the domain and can be inspected through the GUI, but their full authoring workflows are not yet exposed.
- Serialization support exists, but persistent session management is not yet implemented.

## 8. Development directions

Potential extensions include:

- Persistent session storage and recovery.
- Investigation import and export.
- Additional compute operations.
- Expanded static and execution-flow analysis.
- More complete observation, hypothesis, and evidence workflows.
- Stronger integration between analysis outputs and investigation records.
- Expanded runtime investigation capabilities.

These directions describe possible future development, not existing functionality.
