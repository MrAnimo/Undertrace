# Undertrace

**Runtime Investigation Environment**

Undertrace is an experimental environment for investigating and reconstructing software behavior through low-level observations, execution traces, and evolving hypotheses.

The project aims to provide a unified workspace for examining runtime behavior, exploring program structures, connecting evidence, and maintaining multiple interpretations of an observed system.

## Vision

Understanding an unfamiliar system often requires moving between different levels of abstraction.

Undertrace aims to bridge that gap by combining:

- Low-level observation and disassembly.
- Runtime trace exploration.
- Structural and behavioral analysis.
- Hypothesis-driven investigation.
- Evidence management and provenance.
- Persistent, exportable investigation sessions.

Rather than enforcing a single interpretation, Undertrace is designed to preserve the distinction between observed data and inferred meaning.

## Core Concepts

| Concept | Description |
|---|---|
| Investigation Session | A persistent workspace containing an investigation and its evolving state. |
| Artifact | A binary, executable, library, memory dump, or other analyzed resource. |
| Observation | A recorded fact obtained from an analysis or observation source. |
| Structure | An organization of related elements, potentially including provisional abstractions. |
| Hypothesis | An interpretation or explanation that can coexist with alternatives. |
| Evidence | An observation associated with a hypothesis and its interpretation. |

## Investigation Workflow

Undertrace supports two complementary investigation approaches.

### Runtime-first

Begin with execution observations and progressively reconstruct structures and behavior.

### Investigation-first

Begin with a question, locate relevant structures, and gather observations to investigate it.

Neither approach is mandatory. Both operate on the same investigation model.

## Project Status

**Current version: 0.1.0 — Initial foundation**

The project is in its early development stage.

### Implemented

- Initial Rust project structure.
- Typed identifiers for investigation entities.
- Investigation session model.
- Artifact representation.
- Observation model.
- Hypothesis and evidence representation.
- JSON serialization support through Serde.

### Planned

- ARM64 binary analysis and disassembly.
- Execution trace representation and replay.
- Runtime state inspection.
- Structural exploration and provisional naming.
- Evidence and hypothesis management.
- Session persistence and recovery.
- JSON and Markdown export.
- GUI and TUI interfaces.
- Live runtime observation.

These are development goals, not implemented capabilities yet.

## Architecture

Undertrace is being developed in Rust.

The initial implementation uses a shared domain model intended to support multiple interfaces and analysis sources.

The architecture will evolve as the responsibilities of each subsystem become clearer.

## Development

### Requirements

- Rust toolchain
- Cargo

### Build

```bash
cargo build
```

### Run

```bash
cargo run
```

### Check

```bash
cargo check
```

### Tests

```bash
cargo test
```

## Design Principles

1. **Observation before interpretation.** Recorded facts and inferred explanations must remain distinguishable.
2. **Multiple hypotheses.** Competing explanations should be able to coexist.
3. **Traceable evidence.** Hypotheses should retain their relationships with supporting or challenging observations.
4. **Progressive abstraction.** Structures and semantic names can emerge during investigation without being treated as ground truth.
5. **Persistent investigations.** Investigation state should be preservable, exportable, and recoverable.
6. **Interface independence.** GUI and TUI should operate over the same underlying model.


## License

Undertrace is licensed under the
[GNU Affero General Public License v3.0](LICENSE).