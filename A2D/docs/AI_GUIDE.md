# A2D guide for AI coding agents

## Identity and design

A2D is an optional 2D game-development framework for Algo, implemented in Rust and connected to the interpreter through typed native functions. It is intended to support complete 2D games while keeping common operations function-oriented and direct. It is an independent framework crate, not a monolithic editor/engine and not an interpreter feature every program must load. Its usability target is Raylib-like directness with selected SDL-level capabilities. Subsystems are opt-in where practical; a mandatory ECS or project manifest is not required by the current runner. M11 offers optional lightweight entities and game organization; it does not make an ECS mandatory.

Established conventions: public names use English PascalCase; Algo-facing signatures live in `A2D.algoxh`; Rust registrations and implementations must match them. Resource values are typed generational handles, not public raw pointers. `Run()` owns the loop. The separation into optional subsystems is a design goal, but some resources are advanced/experimental and lifecycle behavior differs by subsystem; verify source before extending.

## Algo rules relevant to A2D

Algo is its own language. Read the canonical [language AI guide](../../docs/language/AI_GUIDE.md), [syntax grammar](../../docs/language/SYNTAX_GRAMMAR.md), and [language reference](../../docs/language/LANGUAGE_REFERENCE.md). A2D examples use `Importer "A2D.algoxh"` before declarations, `Algorithme Name`, `Variables`, `Procedure ... Debut ... Fin`, `Si ... Alors ... FinSi`, `TantQue ... Faire ... FinTantQue`, and `Pour ... faire ... FinPour`. Comments use `//`; `#` is the inequality operator, not a comment. Assignment is `=`, equality is `==`. Algo keywords are case-insensitive, identifiers and procedure names are case-sensitive. `reel` is the callback type; the declaration file uses `float` for native real parameters. Functions assign their own name to return a value. Imports resolve relative to the importing file then configured roots; A2D runner adds bundled declarations.

## Lifecycle

The current runner requires exactly `Init()`, `Update(deltaTime: reel)`, and `Draw()` procedures. Call `CreateWindow` and then `Run()` once from the main `Debut` block. A2D creates the window/GPU, calls `Init`, then handles events, invokes `Update`, advances built-in game systems, calls `Draw`, submits and presents. Callback execution is synchronous on the event thread. Close events end the loop; callback failures return a runtime diagnostic. There is no user cleanup callback. `Update` receives real frame seconds; the value is clamped after long stalls. Optional M11 game callbacks are separate hooks registered by name.

## API use and safe changes

1. Read repository `AGENTS.md`, this guide, and relevant topic/reference pages.
2. Inspect exact declarations in `A2D.algoxh`; do not infer signatures from names or roadmaps.
3. Inspect matching Rust implementation and registration, existing examples and tests.
4. Use declared handle types, validate dimensions/ranges/finite values, and follow owner/lifetime rules. Catchable runtime errors are Algo runtime diagnostics; do not invent exception APIs.
5. For an API change, update declaration, implementation, native registration, validation/tests, examples, reference docs, and status/roadmap together. Never implement only one boundary. Keep compatibility and avoid unnecessary abstractions/dependencies.
6. Run relevant examples/tests/build checks. Report implemented, tested, and unverified behavior separately.

Do not invent APIs, add mandatory dependencies without a reason, duplicate existing capability, break examples, make unrelated changes, or mark unfinished work complete. A declaration by itself is not proof of working behavior.

## Extension checklist

Add an exact typed `.algoxh` declaration, implement and register the same name/arity/types/result in Rust, validate inputs and stale handles, define ownership and shutdown behavior, test success and failure cases, add a complete Algo example, and update API/topic docs plus roadmap/status. Check both the standalone runner and generic registry path where relevant.

## Agent workflow

Read `AGENTS.md` → this guide → relevant API reference → declaration → Rust implementation → examples/tests → smallest coherent change → tests → synchronized declaration/docs → build checks. Do not claim tests or runtime verification that were not performed.
