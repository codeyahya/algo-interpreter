# Algo Language Specification

This file is a concise index and syntax summary. The implementation-audited reference lives in [`docs/language/`](docs/language/README.md). Read the [Language Reference](docs/language/LANGUAGE_REFERENCE.md) for programming details, [AI Guide](docs/language/AI_GUIDE.md) for source generation, and [Syntax Grammar](docs/language/SYNTAX_GRAMMAR.md) for parser forms.

## Program form

```text
Algorithme Name
Importer "modules/shared.algo"
Constantes
    Max = 10
Types
    Tableau = tableau[1..10] de entier
Variables
    x: entier
Debut
    x = 2
    Ecrire(x)
Fin
```

The `Algorithme Name` header is optional for both standalone programs and imported modules. `Importer` declarations are optional and precede other declarations. `Constantes`, `Types`, and `Variables` are optional; constants infer immutable scalar values from expressions. Procedure and function declarations appear before main `Debut`. Keywords are case-insensitive; variable and procedure/function names are case-sensitive; structure field/type lookup is case-insensitive. Statements are separated by newlines or semicolons. Imported files contribute declarations; their executable bodies are ignored.

## Core syntax

Types: `entier`, `reel`, `chaine`, `booleen`, `caractere`; fixed arrays `tableau[lower..upper, ...] de element`; declared structures; `Fichier texte`; `Fichier binaire de StructName`.

Assignment: `x = expression`. Comparisons: `==`, `#`, `<`, `>`, `<=`, `>=`. Arithmetic: `+ - * ^ / div % mod`; `/` and `div` are integer division, `%` and `mod` integer remainder. Boolean operators: `et`, `ou`, `non`. `<>` is not supported.

Control flow: `Si ... Alors ... [Sinon ...] FinSi`; `Selon selector Faire value[, value] : statements [Sinon ...] FinSelon`; ascending/descending inclusive `Pour i de start a end [(pas = step)] faire ... FinPour`; `TantQue ... faire ... FinTantQue`; `Repeter ... Jusqu'a condition` (also `Jusqua`). Console I/O uses `Ecrire(...)` and `Lire(mutable_value)`.

Runtime handlers use `Essayer ... [Attraper ...] [Finalement ...] FinEssayer`; runtime and runtime type diagnostics are catchable. Front-end diagnostics are not.

Functions return by assigning to their exact name. `var` parameters alias a caller variable. Array bounds are inclusive and array indexing is bounds-checked. Nested structure field paths are supported. File modes are uppercase `W`, `L`, `A`.

## Support and maintenance

Current features, edge behavior, built-in signatures, limitations, and verified runnable examples are catalogued in the [expanded language docs](docs/language/README.md). Documentation statuses are defined there. Update the affected pages and examples in the same change as any syntax, type, built-in, runtime, diagnostics, or file I/O change. Do not treat planned work as supported behavior.
