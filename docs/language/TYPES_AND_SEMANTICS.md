# Types and semantics

All supported core behavior in this page is **Implemented and verified** unless a subsection states a narrower status. Tests live in `tests/interpreter_tests.rs`.

## Names and scopes

- Keywords and simple type names are case-insensitive.
- Variables are case-sensitive; `x` and `X` are distinct. Structure field lookup is case-insensitive in the analyzer/runtime (**Implemented, insufficiently tested** for casing specifically); structure and named array type lookup is also case-insensitive.
- Procedure/function declarations and calls are case-sensitive. Exact duplicate procedure/function names are rejected; differently cased names can coexist.
- Built-ins are case-insensitive. An exact-case user function takes precedence over a built-in of the same name; otherwise a built-in is resolved before user functions.
- Main variables form the global scope. A call receives an invocation-local scope; locals shadow globals. Calls can read/write globals when no local shadows them. Locals are recreated for each invocation.

## Values and conversions

`Constantes` appears before `Types` and `Variables`. Each `name = expression` initializer infers a scalar type and can refer to earlier constants. Constants are visible globally and immutable; assignment, aggregate mutation, or passing one to a `var` parameter is rejected.

`Selon selector Faire` compares its selector once against case expressions in order. The first matching case runs, with no fall-through; optional `Sinon` runs when none match. Case labels must have the selector's exact scalar type and must be unique within the selection.

`entier` is signed 64-bit integer; `reel` is 64-bit floating point; `booleen` has `vrai`/`faux`; `chaine` is a Unicode string; `caractere` is one Unicode scalar value. Empty and multi-character quoted literals are strings; exactly one scalar is a character, regardless of quote style.

Variables initialize to `0`, `0.0`, `faux`, empty string, NUL character, or recursively initialized aggregate values. Array primitive elements are the exception: they are uninitialized until assigned, and reading one is a runtime error.

Assignment allows `entier` to `reel`, and `caractere` to `chaine`; reverse conversions are not implicit. `entier(reel)` truncates toward zero. Function return values follow the same assignment compatibility. File variables accept a string path assignment.

Numeric comparisons permit integer/real mixing. Equality supports compatible assignment types. Relational comparisons are supported for numeric pairs and string pairs (lexicographic string order). `+` supports numeric addition and string/character concatenation. `et` and `ou` require booleans. `^` accepts numeric operands; integer bases with nonnegative integer exponents produce checked integer results, while mixed/real powers produce real results. Negative integer exponents and integer overflow are errors. `/` and `div` truncate integer division toward zero. Integer overflow, invalid numeric domains, division by zero, and non-finite results are diagnosed at runtime where guarded.

## Arrays

Array dimensions have fixed inclusive integer bounds, including negative or non-one lower bounds. Index count must equal dimension count; indexes must evaluate to integers and each is bounds checked. Storage is row-major. Primitive elements begin uninitialized; structure elements are separately allocated. Array assignment requires equal element types, dimension count, and per-dimension lengths; destination bounds are retained while values are rebound/copied.

Arrays may contain simple types or declared structures. Array helpers generally flatten the complete storage for length/aggregation/reordering. See built-in restrictions for each operation.

## Structures

Structures are declared in `Types`, with fields using simple types, earlier declared structures, and named arrays. Fields are initialized according to their declared type. Structure assignment copies values. Field names are case-sensitive. Nested structures and chains such as `person.adresse.ville` are supported and tested. Arrays of structures provide independent records; indexed fields use `records[i].field` (and nested paths are accepted).

## Procedures and functions

Parameters are passed by value by default. A `var` parameter aliases the caller's mutable variable and can be forwarded to another `var` parameter. The current parser/runtime accepts a variable expression for `var` parameters; array elements and fields are not accepted as `var` actual arguments. Parameter and local identifiers cannot collide in a scope.

Procedures perform statements and return no value. Functions have a declared simple, structure, or array return type and return by assigning to the exact declared function name inside the body. Return-name matching is case-sensitive. There is no `Retourner` statement. Semantic checking detects a function with no assignment to its return name in its body, but this is not a full all-path control-flow proof. Recursion is supported with a 64-call limit.

## Imports and runtime error handling

`Importer "path.algo"` is allowed after the entry algorithm name or at the start of a declaration-only module. Modules are parsed separately; imported declarations are merged before semantic analysis and module bodies are not executed. Relative paths resolve from the importing file, paths are canonicalized for deduplication, and circular imports are rejected with an import diagnostic. The CLI supports imports in standalone and project execution.

`Essayer` catches runtime diagnostics with category `Runtime error` or runtime `Type error`; parser, semantic, and import errors occur before execution and are not catchable. `Attraper` handles a failure from the try body only. `Finalement` runs exactly once after normal, caught, or propagating execution. Errors raised in `Attraper` propagate after cleanup. If cleanup also fails while another error is propagating, the original error remains primary and the cleanup message is appended.

## File types

`Fichier texte` stores a path and supports text operations. `Fichier binaire de Type` is tied to a declared structure record type. File operations and path behavior are described in [File I/O](FILE_IO.md).

## Unsupported / partial

- **Partially implemented:** Structures permit earlier-declared structures and arrays in fields; forward type references and recursive structures are not available because declarations are resolved in order.
- **Unsupported:** aggregate constants, catch variables/custom exception types, dynamic arrays, hash maps, user-defined operators, class inheritance, reference parameters beyond `var` variables, `Retourner`, and standard-library APIs beyond the documented built-ins and file subsystem.
- **Unsupported:** `<>` inequality. Use `#`.
