# Undertrace — Architecture

**Runtime Investigation Environment**

## 1. Overview

Undertrace is designed as an extensible environment for investigating software behavior through low-level observations, execution traces, structural analysis, and hypothesis-driven exploration.

Its architecture is centered around an investigation model that preserves the relationship between:

- Analyzed artifacts.
- Recorded observations.
- Reconstructed structures.
- Hypotheses and alternative interpretations.
- Evidence and its provenance.

The architecture must support multiple analysis sources and presentation interfaces without coupling the investigation model to a specific disassembler, runtime instrumentation engine, or UI framework.

## 2. Architectural Principles

### 2.1 Observation and interpretation are separate

An observation represents information obtained from an analysis or observation source.

An interpretation represents a possible explanation of that information.

These must remain distinguishable throughout the system.

### 2.2 Progressive abstraction

Undertrace must support the progressive organization of low-level information into higher-level structures.

Structures and semantic names may be provisional, automatically inferred, or user-defined.

Their identity must not depend on a single interpretation.

### 2.3 Multiple interpretations

The investigation model must allow multiple hypotheses to coexist.

Evidence can be associated with multiple hypotheses, allowing the same observation to participate in competing explanations.

### 2.4 Source independence

The domain model must not depend on whether an observation originated from:

- Static analysis.
- Imported execution traces.
- Live runtime capture.
- Manual user input.

### 2.5 Interface independence

GUI and TUI are different presentations of the same underlying application capabilities and investigation state.

Neither interface should independently implement investigation logic.

### 2.6 Persistent investigation state

An investigation must be recoverable independently of an active runtime process.

Sessions should eventually support saving, loading, partial export, and complete export.

## 3. Core Domain Model

The initial domain model is organized around the following entities.

### InvestigationSession

The central container for an investigation.

It currently holds:

- A unique identifier.
- A session name.
- Analyzed artifacts.
- Recorded observations.
- Hypotheses.
- Evidence.

The session represents the investigation itself, rather than merely a running process.

### Artifact

An analyzed resource.

Examples include:

- Executables.
- Shared libraries.
- Binary files.
- Memory dumps.
- Other resources relevant to an investigation.

Artifacts provide stable references for observations and analysis results.

### Observation

A recorded element obtained from an analysis source.

The initial implementation supports these observation sources:

| Source | Purpose |
|---|---|
| `StaticAnalysis` | Information obtained through static analysis. |
| `TraceImport` | Information imported from an execution trace. |
| `LiveCapture` | Information obtained through runtime observation. |
| `UserInput` | Manually introduced information. |

The initial payload model includes:

- Instructions.
- Register changes.
- Memory changes.
- Custom observations.

Observations may optionally reference an artifact.

### Hypothesis

A proposed explanation or interpretation of observed behavior.

Hypotheses have independent identities and statuses.

The initial statuses are:

- `Open`
- `Supported`
- `Challenged`
- `Rejected`
- `Archived`

These statuses represent the current investigation state, not automatically calculated probabilities.

### Evidence

A relationship between an observation and an investigation hypothesis.

Evidence references an observation and can include an interpretation describing its relevance.

An observation can support or challenge multiple hypotheses through separate evidence associations.

## 4. Conceptual Architecture

The intended architecture separates the system into several cooperating responsibilities.

```text
                  Applications
                ┌───────────────┐
                │      GUI      │
                ├───────────────┤
                │      TUI      │
                └───────┬───────┘
                        │
                        ▼
                Application Layer
                        │
             ┌──────────┴──────────┐
             ▼                     ▼
       Investigation           Analysis
         Services              Services
             │                     │
             ▼                     ▼
       Domain Model          Analysis Engines
             │                     │
             └──────────┬──────────┘
                        ▼
                 Storage / Export
```

This is a conceptual target architecture. The current implementation has not yet introduced all these layers.

## 5. Planned Subsystems

### Domain

Defines the fundamental entities, identifiers, relationships, and domain invariants.

It should remain independent of UI frameworks and concrete analysis implementations.

### Disassembly

Responsible for translating machine-code bytes into architecture-specific instruction representations.

The initial target architecture is ARM64.

Disassembly results should be usable as observations without requiring the domain model to depend on a specific disassembler library.

### Runtime and Trace

Responsible for receiving, importing, and organizing execution observations.

Its responsibilities are expected to include:

- Trace ingestion.
- Event ordering.
- Execution context.
- Register and memory observations.
- Trace replay.

### State Model

Provides representations of observed state and state transitions.

It must distinguish directly recorded information from reconstructed or inferred state.

### Structures

Organizes observations into navigable structures.

Examples include:

- Instructions and code regions.
- Candidate functions.
- Memory regions.
- Relationships between components.
- Provisional semantic abstractions.

Structural identity and semantic interpretation must remain separate.

### Investigation

Provides operations for managing investigation sessions, hypotheses, evidence, and alternative interpretations.

It is responsible for maintaining relationships between investigation entities.

### Storage

Responsible for serializing and recovering investigation sessions.

The initial implementation uses Serde-compatible domain structures. A dedicated persistence layer has not yet been implemented.

### Export

Responsible for producing portable investigation representations.

Planned formats include:

- Complete investigation bundles.
- Structured JSON exchange.
- Markdown research reports.

### Application

Coordinates domain operations and analysis services for presentation interfaces.

It should expose application capabilities without embedding business logic into GUI or TUI components.

## 6. Investigation Models

Undertrace must support two complementary investigation directions.

### Runtime-first

```text
Execution Observations
        │
        ▼
Patterns and Relationships
        │
        ▼
Provisional Structures
        │
        ▼
Hypotheses
        │
        ▼
Further Investigation
```

### Investigation-first

```text
Research Question
        │
        ▼
Locate Relevant Elements
        │
        ▼
Observe Runtime Behavior
        │
        ▼
Collect Evidence
        │
        ▼
Evaluate Hypotheses
```

Both approaches operate over the same domain model.

Investigation-first must not assume that semantic names or familiar abstractions already exist. Undertrace must provide ways to navigate and query low-level structures before their meaning is understood.

## 7. Data Flow

A typical investigation is expected to follow this flow:

1. An artifact is added to an investigation session.
2. An analysis source produces observations.
3. Observations are associated with their source and, when applicable, their artifact.
4. Analysis services organize related observations into structures.
5. The investigator creates or modifies hypotheses.
6. Evidence associations connect observations to hypotheses.
7. The investigation state is persisted and eventually exported.

The process is iterative. New observations may change structural interpretations and challenge existing hypotheses.

## 8. Presentation Layer

Undertrace is intended to provide two interfaces.

### GUI

The primary interface will support:

- Execution exploration.
- Disassembly navigation.
- Structural visualization.
- Hypothesis management.
- Evidence exploration.
- Investigation history.

### TUI

The terminal interface will expose the same investigation capabilities through a terminal-oriented workflow.

Both interfaces must consume the same application and domain layers.

## 9. Initial Repository Organization

The initial implementation uses a single Rust crate.

The current source organization is:

```text
src/
├── lib.rs
├── main.rs
└── domain/
    ├── mod.rs
    ├── ids.rs
    ├── artifact.rs
    ├── observation.rs
    ├── hypothesis.rs
    └── session.rs
```

The intended architecture may eventually be separated into dedicated crates:

```text
crates/
├── core/
├── domain/
├── arm64/
├── disassembly/
├── trace/
├── state/
├── structures/
├── investigation/
├── storage/
└── export/

apps/
├── desktop/
└── tui/
```

This organization is provisional. Crate boundaries should emerge from actual responsibilities and dependency relationships rather than being introduced prematurely.

## 10. Current Implementation Status

### Implemented

- Rust project foundation.
- Typed domain identifiers.
- Artifact representation.
- Observation representation.
- Hypothesis representation.
- Evidence representation.
- Initial investigation session.
- Basic entity association and validation.
- Serde serialization and deserialization support.

### Not yet implemented

- Binary loading.
- ARM64 disassembly.
- Execution trace ingestion.
- Runtime instrumentation.
- State reconstruction.
- Structural analysis.
- Persistent session storage.
- Import and export workflows.
- GUI and TUI applications.

## 11. Architectural Evolution

The architecture is expected to evolve incrementally.

Initial priorities:

1. Strengthen domain invariants and automated tests.
2. Introduce binary artifacts and ARM64 disassembly.
3. Define a trace and event model.
4. Implement investigation and structural operations.
5. Introduce persistent storage and export.
6. Develop GUI and TUI interfaces.
7. Add live runtime observation.

The guiding principle is to preserve a coherent investigation model while allowing analysis capabilities and observation sources to evolve independently.