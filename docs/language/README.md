# Algo language documentation

This documentation describes the implemented Algo interpreter in this repository. A feature is **Implemented and verified** when code and passing tests (or a checked example) support the statement. Other support labels are defined in [AI_GUIDE.md](AI_GUIDE.md).

## Start here

- Learners: read [Language Reference](LANGUAGE_REFERENCE.md), then [Examples](EXAMPLES.md).
- AI code generators: begin with [AI Guide](AI_GUIDE.md); consult [Syntax Grammar](SYNTAX_GRAMMAR.md), [Types and Semantics](TYPES_AND_SEMANTICS.md), [Built-ins](BUILTINS_REFERENCE.md), and [File I/O](FILE_IO.md) for details.
- Runnable source examples are in [`examples/`](examples/), including new [`Constantes`](examples/constants.algo) and [`Selon`](examples/selon_months.algo), [`calculator`](examples/selon_calculator.algo) examples.

## Documents

| Document | Contents |
|---|---|
| [Language Reference](LANGUAGE_REFERENCE.md) | Programmer-facing overview and usage of all implemented constructs |
| [Syntax Grammar](SYNTAX_GRAMMAR.md) | Parser-oriented grammar and accepted forms |
| [Types and Semantics](TYPES_AND_SEMANTICS.md) | Types, conversions, scopes, calls, arrays, structs, and errors |
| [Built-ins Reference](BUILTINS_REFERENCE.md) | Current built-in names, argument forms, behavior, and limitations |
| [File I/O](FILE_IO.md) | Text and typed binary files |
| [Examples](EXAMPLES.md) | Runnable patterns and expected output |
| [AI Guide](AI_GUIDE.md) | Operational rules for generating valid Algo programs |

[`LANGUAGE_SPEC.md`](../../LANGUAGE_SPEC.md) remains the concise historical specification at the repository root and links here for the expanded reference.

## Status labels

- **Implemented and verified** — present and confirmed by tests or an executed example.
- **Implemented, insufficiently tested** — code exists, but confidence from tests is incomplete.
- **Partially implemented** — a documented subset works and restrictions remain.
- **Unsupported** — not implemented by this interpreter.
- **Planned** — explicitly proposed for future work, not available now.

## Maintenance

Language changes must update the affected reference, grammar, semantic, built-in, or file I/O pages in the same change. Add or update executable examples when useful, and verify them with `algo check` and the interpreter. See [AGENTS.md](../../AGENTS.md) for repository agent routing.
