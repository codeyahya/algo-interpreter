# Algo examples

The dedicated source files under [`examples/`](examples/) are checked and run against this interpreter. Existing repository examples are linked for additional coverage; the catalog gives their feature and known output notes where appropriate. These are not examples of planned features.

| Topic | Runnable example | Expected/notes |
|---|---|---|
| Hello World | [`examples/hello.algo`](examples/hello.algo) | `Hello from Algo!` |
| Variables and primitive types | [`examples/variables.algo`](examples/variables.algo) | `42 vrai A` |
| Arithmetic and logic | [`examples/arithmetics.algo`](../../examples/arithmetics.algo) | Existing runnable arithmetic sample. |
| Conditions | [`examples/Condition.algo`](../../examples/Condition.algo) | Existing conditional sample. |
| Constants | [`examples/constants.algo`](examples/constants.algo) | Inferred scalar types, expressions, and immutable values. |
| Multiple selection | [`examples/selon_months.algo`](examples/selon_months.algo) | Integer selector, multiple values per case, and `Sinon`. |
| Character selection / calculator | [`examples/selon_calculator.algo`](examples/selon_calculator.algo) | Character cases and division by zero handling. |
| Multi-file imports | [`examples/imports_main.algo`](examples/imports_main.algo) and its imported modules | Nested relative imports, shared structure and constant declarations. Run the main file. |
| Structured runtime errors | [`examples/error_handling.algo`](examples/error_handling.algo) | Catch, cleanup, nesting, and continuation after a runtime failure. |
| Error from an imported procedure | [`examples/imported_error_main.algo`](examples/imported_error_main.algo) and [`examples/imported_error_service.algo`](examples/imported_error_service.algo) | Imported runtime errors are caught by the entry program. |
| Loops | [`examples/loops.algo`](examples/loops.algo) | `1`, `2`, `3`, then repeat result `3`. |
| One and multidimensional arrays | [`examples/arrays.algo`](examples/arrays.algo), [`examples/MatriceTest.algo`](../../examples/MatriceTest.algo) | Fixed bounds; indexes checked. |
| Array operations | [`examples/arrays.algo`](examples/arrays.algo) | Sum and sorted copy. |
| Structures / arrays of structures / nested fields | [`examples/structures.algo`](examples/structures.algo), [`examples/ArrayStructTest.algo`](../../examples/ArrayStructTest.algo) | Nested paths are supported. |
| Procedures, functions, recursion | [`examples/functions.algo`](examples/functions.algo), [`examples/FactorialTest.algo`](../../examples/FactorialTest.algo) | Functions assign their declared name. |
| String and character operations | [`examples/strings.algo`](examples/strings.algo), [`examples/builtins_strings.algo`](../../examples/builtins_strings.algo) | Unicode string indexing/counting is scalar-based. |
| Math and random | [`examples/math.algo`](examples/math.algo), [`examples/builtins_math.algo`](../../examples/builtins_math.algo) | `alea` output varies within the inclusive range. |
| Text and binary I/O | [`examples/file_io.algo`](examples/file_io.algo), [`examples/file_binary_personnes.algo`](../../examples/file_binary_personnes.algo) | Writes output files in the current execution directory. |
| Combined language stress sample | [`examples/stress.algo`](../../examples/stress.algo), [`examples/bibliotheque_builtins.algo`](../../examples/bibliotheque_builtins.algo) | These examples pass `algo --check`; random values vary. |
| Larger existing application samples | [`examples/MissionControlCenter.algo`](../../examples/MissionControlCenter.algo), [`examples/SchoolAnalytics.algo`](../../examples/SchoolAnalytics.algo) | Known stale samples: both fail `algo --check` because `/` is integer-only but used with real values. See the issue notes below. |

## Additional constructs

### Functions and recursion

```text
Algorithme Factoriel
Fonction Fact(n: entier): entier
Debut
    Si n <= 1 Alors
        Fact = 1
    Sinon
        Fact = n * Fact(n - 1)
    FinSi
FinFonction
Debut
    Ecrire(Fact(5))
Fin
```

Expected output: `120`. Recursion is capped at 64 active calls.

### Structures and nested structures

```text
Algorithme LieuImbrique
Types
    Coordonnees = Struct
        x: reel
        y: reel
    FinStruct
    Lieu = Struct
        position: Coordonnees
    FinStruct
Variables
    endroit: Lieu
Debut
    endroit.position.x = 2.5
    endroit.position.y = 4.0
    Ecrire(endroit.position.x, endroit.position.y)
Fin
```

Expected output: `2.5 4`. Declare referenced types first.

### Character and math built-ins

```text
Algorithme CaracteresEtMath
Debut
    Ecrire(ascii('A'), car(66), racine(9), arrondi(-2.5))
Fin
```

Expected output: `65 B 3 -3`. `ascii` and `car` are ASCII-only (0..255).

## Existing example discrepancies found during audit

The repository's `MissionControlCenter.algo` fails `algo --check` at lines 107, 260, 353, and 354 because it uses `/` with real operands. `SchoolAnalytics.algo` fails at lines 41 and 201 for the same reason. The implementation and passing tests establish that `/` is an integer-division alias requiring two `entier` operands; use real arithmetic with supported built-ins or convert the design as appropriate. These samples were not changed because this task documents behavior and does not change example/application code.

## Running and validating

From the repository root, run `cargo run -- docs/language/examples/hello.algo` or validate with `cargo run -- --check docs/language/examples/hello.algo`. File examples may create files in the source file's directory when invoked by the CLI; use a temporary copy of the source when running them.
