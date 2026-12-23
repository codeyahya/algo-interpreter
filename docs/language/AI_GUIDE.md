# AI Guide for Algo

## A. Language identity

Algo is its own French-style programming language with a Rust lexer, parser, semantic analyzer, and interpreter. It is not Python, Pascal, C, Java, or free-form pseudocode. Generate exactly the syntax documented here; do not borrow familiar syntax without checking the grammar.

## B. Mandatory rules

1. Keywords are case-insensitive. Variable identifiers are case-sensitive: preserve exact spelling. Structure field and type lookup are case-insensitive.
2. Procedure and function names are also case-sensitive. Built-in names are case-insensitive. User functions may shadow a built-in only with an exact same-case name.
3. Assignment is `=`; equality is `==`; inequality is `#`. `<>` is rejected.
4. Integer division is `/` or `div`, and both operands must be `entier`. Integer remainder is `%` or `mod`; these operators are not floating-point modulo.
5. A function returns by assigning to its exact name, e.g. `Somme = a + b`. `Retourner` does not exist.
6. Arrays use fixed inclusive bounds and bracket indexing. For `tableau[-2..2]`, valid indexes are -2 through 2. Multidimensional indexes are comma-separated; each dimension needs one integer index.
7. Structures are declared before use. Nested field paths such as `personne.adresse.ville` work. Array-of-structure access is `groupe[i].nom`.
8. Parameters are value-copied by default. `var` takes a mutable variable identifier, aliases it, and is the only reference-like form; do not pass an expression, array element, or field as a `var` argument.
9. File modes are exact uppercase `W`, `L`, and `A` in `Ouvrir(f, MODE)`. Text operations use `ecrire(f, chaine)`, `lire(f, chaineVariable)`, and `lire_ligne(f, chaineVariable)`. Binary I/O is for declared structure records with primitive fields.
10. Consult [Built-ins Reference](BUILTINS_REFERENCE.md) for exact names, arity, types, and mutating procedures. Do not assume a function exists because another language has it.

## C. Feature selection

- Use fixed arrays for indexed collections when bounds and size are known.
- Use structures to group typed fields; declare referenced structure types first.
- Use procedures for actions without a value and functions when an expression result is required.
- Use the existing file subsystem for local text or typed binary persistence.
- Use built-ins for supported math, strings, characters, and arrays.
- Use `Importer "path.algo"` for source modules and `Importer "Library.algoxh"` for native declarations. Paths resolve relative to the importing file, then configured import roots. Imports may appear before `Algorithme` or immediately after its name, and must precede declarations.
- Do not invent package APIs, classes, GUI, networking, database, graphics, audio, or framework APIs. They are outside the implemented language/runtime.

## D. Common unsupported syntax and replacements

| Do not generate | Use instead |
|---|---|
| `x = y` as an equality test | `x == y` |
| `x <> y` | `x # y` |
| `x % 2.0` | `%` is integer-only; use `modulo` for numeric remainder if needed |
| `return value` / `Retourner value` | Assign function's exact name: `Resultat = value` |
| `for i = 1 to n` | `Pour i de 1 a n faire ... FinPour` |
| `try/catch/finally` | `Essayer ... Attraper ... Finalement ... FinEssayer` |
| `array.length` / `array[i]` with host-language methods | `taille(array)` / `array[i]` |
| `if (...) {}` or indentation-defined blocks | `Si condition Alors ... FinSi` |
| variable declarations with `let` or inferred types | Declare under `Variables`, e.g. `x: entier` |
| `class`, dynamic collections | No direct alternative; stay within supported constructs |

`Pour` accepts an optional `(pas = expression)` clause before `faire`. Omit it for step `1`; positive steps ascend, negative steps descend, and zero is an error. Bounds are inclusive. `Constantes` appears before `Types` and `Variables`; constants are immutable scalar expressions. `Selon selector Faire ... FinSelon` accepts scalar case labels and optional `Sinon`; only the first matching case executes. Runtime and runtime type errors can be handled with `Essayer`/`Attraper`; `Finalement` runs on either outcome. Parse, semantic, and import failures happen before runtime and cannot be caught.

```algo
Algorithme SelectionExemple
Constantes
    MAX_MOIS = 12
Variables
    mois: entier
Debut
    mois = 2
    Selon mois Faire
        1 : Ecrire("janvier")
        2, 3 : Ecrire("fevrier ou mars")
    Sinon
        Ecrire("numero errone")
    FinSelon
Fin
```

These examples are verified against parser/semantic behavior or failing tests. Consult [Syntax Grammar](SYNTAX_GRAMMAR.md) for exact full forms.

## E. Required generation workflow

1. Consult [Language Reference](LANGUAGE_REFERENCE.md).
2. Identify every required construct and its support status.
3. Verify exact syntax in [Syntax Grammar](SYNTAX_GRAMMAR.md), semantics, built-ins, and file reference as relevant.
4. Generate the Algo source.
5. Check identifier case and type compatibility.
6. Check function/procedure declarations and exact return-name assignments.
7. Check array bounds, index count, and structure field paths.
8. Run `algo check path.algo` when available.
9. Run the source using the actual interpreter.
10. Fix all parser, semantic, and runtime errors before presenting the result. Never claim execution was tested unless it was.

## F. Correct and incorrect examples

```text
Variables
    total: entier
Debut
    total = 2 + 3       # assignment
    Si total == 5 Alors # equality comparison
        Ecrire("ok")
    FinSi
Fin
```

Invalid `Si total = 5 Alors` uses assignment spelling in a condition. Use `==`. Invalid `Si total <> 5 Alors` uses unsupported inequality; use `#`.

```text
Fonction Double(n: entier): entier
Debut
    Double = n * 2
FinFonction
```

Invalid `return n * 2` has no Algo meaning. Invalid `double = ...` inside `Fonction Double` does not assign the return slot because names are case-sensitive.

```text
Variables
    nombres: tableau[-1..1] de entier
Debut
    nombres[-1] = 7
    Ecrire(nombres[-1])
Fin
```

The declared bounds are inclusive and indexes must be integers. Do not assume zero-based indexing or a dynamic `push` operation.
