# Native interoperability

The interpreter library can register synchronous Rust functions for one execution. Native
functions receive validated-at-runtime `Value` arguments, the call span, and a `NativeContext`.
They return a `Value` or the regular runtime `Diagnostic` type. A runtime diagnostic raised by a
native function participates in Algo `Essayer` / `Attraper` handling.

```rust
use algo::{
    Diagnostic, ExecutionOutput, NativeRegistry, execute_with_native_registry, parse_source,
};
use algo::interpreter::Value;
use std::path::Path;

let program = parse_source(
    "Algorithme NativeExample\nDebut\nEcrire(Increment(4))\nFin",
).unwrap();
let mut natives = NativeRegistry::new();
natives.register("Increment", |_context, arguments, span| {
    match arguments {
        [Value::Integer(value)] => value
            .checked_add(1)
            .map(Value::Integer)
            .ok_or_else(|| Diagnostic::runtime("Increment overflow", span)),
        _ => Err(Diagnostic::runtime("Increment expects one entier", span)),
    }
}).unwrap();

let mut output = ExecutionOutput::default();
execute_with_native_registry(&program, &mut output, Path::new("."), &natives).unwrap();
assert_eq!(output.lines, ["5"]);
```

Native names are case-insensitive like built-in names. Registration rejects blank names and
built-in collisions. A user-defined Algo function takes precedence over a native function with
the same name. Values cross the boundary explicitly through `Value`; argument count and type
checks belong to the native function and should return a runtime diagnostic when invalid.

## Algo callbacks and lifecycle

A native function can invoke an Algo function by its exact, case-sensitive name while the
execution is active:

```rust
natives.register("Dispatch", |context, arguments, span| {
    context.invoke_callback("OnEvent", arguments, span)
}).unwrap();
```

Callbacks execute synchronously in the current runtime. A callback with `var` parameters is
rejected because native values are not assignable Algo variables. A callback name must refer to
an Algo function in the current program; errors and type mismatches return normal runtime
diagnostics.

`NativeContext::run_application` provides initialization, repeated event processing, and
shutdown. The event closure returns `true` to continue and `false` to stop cleanly. Shutdown runs
even when initialization or event processing fails, and the first error is kept. Framework
resources should use Rust ownership/RAII in the native function's captured state. Captured state
lives as long as the registry (or an execution's registry clone) retains the function.

## Threading boundary

The registry uses `Rc` and is intentionally neither `Send` nor `Sync`. Native components may do
concurrent I/O independently, but they must marshal events to the thread currently executing the
Algo runtime and invoke callbacks there. Algo execution itself is synchronous; this API does not
add async syntax, suspend an Algo call, or make interpreter state safe for shared-thread access.

The standalone CLI does not load native extensions. Hosts can use `register_typed` to expose a
`NativeSignature`. For imported `.algoxh` libraries, load the program with `modules::load_program`,
derive declarations with `modules::native_signatures`, and call `registry.for_signatures` to
validate implementations and obtain a registry scoped to imported declarations. Pass those
signatures to `semantic::analyze_with_native_signatures` for static checking; execute using the
scoped registry and `execute_with_native_registry`.
