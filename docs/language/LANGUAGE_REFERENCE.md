# Algo Language Reference

Algo is a French-style interpreted language. This page documents the current Rust interpreter, not a proposed design. Features are **Implemented and verified** except where a status is stated. See [Syntax Grammar](SYNTAX_GRAMMAR.md) for a formal parser-oriented grammar, [Types and Semantics](TYPES_AND_SEMANTICS.md) for edge behavior, [Built-ins](BUILTINS_REFERENCE.md), and [File I/O](FILE_IO.md).

## Smallest program

```text
Algorithme Bonjour
Debut
    Ecrire("Bonjour!")
Fin
```

Save as `bonjour.algo` and run `algo bonjour.algo`. Standalone programs need no project manifest. Identifiers and variable references must retain their exact spelling; language keywords are case-insensitive.

## Program layout and declarations

**Implemented and verified.** A program may optionally start with `Algorithme` and a name, followed by optional `Constantes`, `Types`, and `Variables` sections in that order, zero or more procedure/function declarations, then `Debut ... Fin`. Declarations occur before the main block. Semicolons or line breaks separate statements. Comments use `//` or a `#` comment at a statement boundary.

`Constantes` declares immutable scalar values with inferred types. Initializers are expressions, evaluated in declaration order, and can use earlier constants.

```algo
Constantes
    Pi = 3.14
    g = 9.80
    MAX_ETUDIANTS = 100
```

`Importer "relative/path.algo"` declarations may follow the optional `Algorithme` header and must precede other declarations. Imported files may be declaration-only fragments with or without `Algorithme` or `Debut`/`Fin`. They can contain nested imports; relative paths are resolved from the file containing the import. Canonical paths prevent duplicate registration, and circular imports are rejected. Only the explicitly run entry file executes its main body. Import loading happens before semantic analysis, so import errors cannot be caught by `Essayer`.

```text
Algorithme Exemple
Types
    Entiers = tableau[1..5] de entier
Variables
    nombre, total: entier
    valeurs: Entiers
Debut
    nombre = 4
    total = nombre ^ 2
    Ecrire(total)
Fin
```

Comma-separated declarations give every name independent storage. Forward type declarations are unsupported.

## Types and values

**Implemented and verified.** Primitive types: `entier`, `reel`, `chaine`, `booleen`, `caractere`. Booleans are `vrai` and `faux`. A one-scalar quoted literal is a character; empty or longer literals are strings. Single and double quotes both work. A character converts to a string in string assignment/concatenation contexts. Integers widen implicitly to reals; `entier(x)` truncates a real toward zero. Other conversions are not implicit.

See [Types and Semantics](TYPES_AND_SEMANTICS.md) for defaults, precise compatibility, aggregate behavior, and runtime errors.

## Expressions and operators

**Implemented and verified.** Assignment uses `=`; equality uses `==`; inequality uses `#`. `<>` is rejected. Arithmetic: `+ - * ^ / div % mod`; `/` and `div` are integer division aliases; `%` and `mod` are integer remainder aliases. Comparisons: `== # < > <= >=`. Boolean logic: `et ou non`. `+` also concatenates string and character values. Precedence is listed in [Syntax Grammar](SYNTAX_GRAMMAR.md). Division/remainder by zero is an error.

```text
Variables
    resultat: entier
Debut
    resultat = (2 + 3) * 4
    Si resultat == 20 et non faux Alors
        Ecrire("ok")
    FinSi
Fin
```

## Input and output

**Implemented and verified.** `Ecrire(expr, ...)` evaluates arguments and prints one line separated by spaces. `Lire(variable)` reads one console line into a mutable primitive variable, array element, or structure field. Integer, real, boolean, character and string values are parsed by destination type; booleans accept `vrai`, `faux`, `true`, `false` case-insensitively. Invalid input and EOF are errors.

## Multiple selection

**Implemented and verified.** `Selon` evaluates its scalar selector once, checks case values in order, executes the first matching body, and never falls through. A case accepts comma-separated values; `Sinon` is optional.

```algo
Selon n Faire
    1 : Ecrire("janvier")
    2 : Ecrire("fevrier")
    3, 4 : Ecrire("mars ou avril")
Sinon
    Ecrire("numero de mois errone")
FinSelon
```

Character selectors use the same form, for example `Selon operation Faire` with `"+" : Ecrire("Addition")` and `"/" : Ecrire("Division")`. Case label types must exactly match the selector, and duplicate labels are rejected.

## Structured runtime error handling

**Implemented and verified.** `Essayer` executes its body until completion or a catchable runtime diagnostic. Optional `Attraper` handles errors from the try body only, and optional `Finalement` always runs once after an entered try block.

```algo
Essayer
    resultat = 10 / diviseur
Attraper
    Ecrire("Une erreur est survenue")
Finalement
    Ecrire("Nettoyage")
FinEssayer
```

All four combinations of optional `Attraper` and `Finalement` are supported, in that order. Errors in a catch body propagate outward after `Finalement`. If both the try body and cleanup fail, the original error remains primary and the cleanup message is appended. Runtime and runtime type diagnostics are catchable; parser, semantic, and import diagnostics are not. Rust panics are not converted into Algo errors.

## Conditions and loops

**Implemented and verified.** Conditions must be boolean.

```text
Si score >= 50 Alors
    Ecrire("reussi")
Sinon
    Ecrire("a refaire")
FinSi

Pour i de 1 a 3 faire
    Ecrire(i)
FinPour

TantQue continuer faire
    continuer = faux
FinTantQue

Repeter
    compteur = compteur + 1
Jusqua compteur == 3
```

`Pour` uses inclusive bounds and evaluates its start, end, and optional step once. Its optional step syntax is `(pas = expression)`; parentheses are required. The default step is `1`; positive steps count upward and negative steps count downward. A zero step is an error, and a step pointing away from the endpoint produces zero iterations. The loop variable must be declared `entier`; integer overflow stops with an error. `TantQue` tests before the body; `Repeter` tests after, so it runs at least once. `Jusqua` and `Jusqu'a` are accepted.

```algo
Pour i de 10 a 1 (pas = -1) faire
    Ecrire(i)
FinPour
```

## Arrays

**Implemented and verified.** Fixed-size arrays can have arbitrary inclusive integer bounds and multiple dimensions. Syntax is `tableau[lower..upper, ...] de type`; array element type is a primitive or declared structure.

```text
Variables
    matrice: tableau[1..2, -1..1] de entier
Debut
    matrice[1, -1] = 42
    Ecrire(matrice[1, -1])
Fin
```

Index expressions must be integers; count and bounds are checked at runtime. Primitive array elements must be assigned before reading. See array built-ins for aggregate and reorder operations.

## Structures and nested fields

**Implemented and verified.** Structure types appear in `Types`. Fields can use primitive, previously declared structure, or named array types. Structure field lookup is case-insensitive. Structures and array elements copy by value. Nested structures are supported, including dotted field chains.

```text
Types
    Adresse = Struct
        ville: chaine
    FinStruct
    Personne = Struct
        adresse: Adresse
    FinStruct
Variables
    p: Personne
Debut
    p.adresse.ville = "Lyon"
    Ecrire(p.adresse.ville)
Fin
```

Forward/circular type references are unavailable; declare a referenced type first.

## Procedures and functions

**Implemented and verified.** Procedures have no return value. Functions require a declared return type and return by assigning to their exact declaration name. Parameters are value parameters unless prefixed by `var`; `var` aliases a caller variable. Function/procedure names are case-sensitive; parameters, locals and globals follow variable case rules. Recursion is supported to a depth of 64.

```text
Fonction Carre(n: entier): entier
Debut
    Carre = n * n
FinFonction

Procedure Afficher(n: entier)
Debut
    Ecrire(Carre(n))
FinProcedure
```

`Retourner` is unsupported. `var` arguments must be mutable variable names; expressions, indexed elements and fields do not qualify. A function must assign its return name; runtime still errors if no valid assignment occurs.

## Strings and characters

**Implemented and verified.** String indexing is through built-ins rather than bracket syntax. Literal escape sequences and Unicode-aware character operations are supported. `+` concatenates strings and characters. Built-ins include length, substring, search, case mapping, code conversion, comparison, trimming, replacement and editing; see [Built-ins](BUILTINS_REFERENCE.md) for exact signatures and mutation behavior.

## Files

**Implemented and verified.** Text file variables use `Fichier texte`; binary file variables use `Fichier binaire de StructType`. Open with exact uppercase mode `W`, `L`, or `A`; close with `Fermer`. Text and typed binary record operations are described in [File I/O](FILE_IO.md).

## Diagnostics and limits

Lexical, parser, semantic, type, and runtime errors are reported with source location by the CLI when available. `algo check file.algo` validates without execution; project commands are also available when an `algo.toml` is present. CLI usage is in the root [README](../../README.md).

**Unsupported:** aggregate constants, catch variables/custom exception types, `<>`, dynamic arrays, GUI/network/database/graphics/audio frameworks, and native compilation. **Planned:** future work is not a current language guarantee; see [ROADMAP](../../ROADMAP.md).
