# Algorithmique Interpreter - Language Specification

## Implementation status

Milestones 1-3 are implemented: program structure, simple types, assignments,
expressions, `Ecrire`, control flow, `Lire`, and typed arrays.

## Program structure

An executable program starts with `Algorithme Name`. The optional `Types` section is
reserved for later milestones and is rejected in Milestone 1. An optional `Variables`
section precedes `Debut`; statements end with `Fin`.

Keywords are case-insensitive. Variable names are case-insensitive. `//` comments are
ignored. Source diagnostics include filename, line, and column when supplied by the CLI.

Variable declarations may name one or more variables sharing the same type:

```text
Variables
    i, j, k: entier
    nom: chaine
```

Each name is declared independently with its own runtime storage. Duplicate names are
checked individually using the existing case-insensitive variable rules. This syntax
applies in global and procedure/function-local `Variables` sections; parameter lists
retain their separate grammar. `texte` is also permitted as a variable name; it is
recognized contextually as a file-type qualifier only in `Fichier texte`.

## Simple types

| Type | Default |
|---|---|
| entier | `0` |
| reel | `0.0` |
| chaine | empty string |
| booleen | `faux` |
| caractere | NUL character (`'\0'`) |

Variables are initialized to these defaults; uninitialized values are not possible.
Assignments require a compatible declared type. An `entier` is implicitly widened to
`reel` when the expected type is real, including variable and structure-field assignments,
array elements, procedure/function parameters, and function return values. A `reel` cannot
be assigned to an `entier`; use `entier(reel)` for explicit truncation toward zero.
Widening uses the runtime's 64-bit floating-point representation, so very large integers
may lose precision when converted to `reel`. The `arrondi` and `entier` built-ins also
accept integer arguments; integer inputs are returned unchanged.

Quoted literals may use either single or double quotes. Their type is determined by the
decoded Unicode scalar count, not by the quote style: exactly one scalar is a `caractere`,
while zero or multiple scalars are a `chaine`. For example, `'A'` and `"A"` are both
character literals, while `'Bonjour'` and `"Bonjour"` are both strings. A character literal
is accepted where a `chaine` is expected and converted to a one-character string; in an
untyped expression it remains a `caractere`.

## Expressions

Arithmetic operators are `+`, `-`, `*`, `/`, `div`, `%`, and `mod`.
`/` and `div` are aliases for integer division and require integer operands. `%` and `mod`
are aliases for integer modulo and require integer operands. Division and modulo by zero are errors.
Comparisons are `==`, `#`, `<`, `>`, `<=`, and `>=`. `=` is reserved for assignment;
`==` means equal and `#` means not equal. `<>` is
not supported. Logical operators are `et`, `ou`, and `non`.

Precedence, from lowest to highest: `ou`, `et`, comparisons, `+`/`-`, `*`/`/`/`div`/`%`/`mod`,
unary `-`/`non`, primary expressions. Assignment statements use `=`; equality expressions
use `==`.

The `+` operator concatenates `chaine` and `caractere` values in either order, producing a
`chaine`. For example, `nom + " " + prenom` inserts a character between two strings.

## Input and output

`Ecrire(expression, ...)` writes one line. Multiple arguments are separated by spaces.
`Lire` is deferred to Milestone 2.

## Deferred features

## Milestone 2 control flow

`Si ... Alors ... Sinon ... FinSi` supports nested conditions. The Sinon block is optional.
Conditions must evaluate to booleen.

Ascending `Pour` loops have inclusive endpoints:

```text
Pour i de start_expression a end_expression faire
    statements
FinPour
```

The boundaries are evaluated once when the loop starts. The loop variable must be declared
as `entier`. If the final value is lower than the initial value, the loop executes zero
times. If the loop body assigns to the loop variable, the loop's internal ascending sequence
overwrites that assignment on the following iteration. Integer overflow terminates with an
error. Descending loop syntax is deferred.

`TantQue condition faire ... FinTantQue` evaluates the condition before each iteration.
`Repeter ... Jusqu'a condition` executes at least once and stops when the condition becomes
true. `Jusqua` is also accepted as an alternate spelling.

Nested control-flow blocks are supported.

## Milestone 2 input

`Lire(variable)` reads one line using the interpreter IO abstraction. Integer, real,
string, boolean, and character values are parsed according to the variable's declared type.
The CLI reads from standard input. Invalid input is a runtime/type error and EOF while
waiting for input is reported explicitly.

Boolean input accepts `vrai`, `faux`, `true`, and `false`, case-insensitively. String input
preserves the input text except for its line ending. Character input requires exactly one
Unicode character.

## Milestone 3 arrays

Named array types use:

```text
Types
    TableauEntiers = tableau[1..10] de entier
    Matrice = tableau[1..3, -2..2] de reel
    TableauEtudiants = tableau[1..10] de Etudiant
```

`Etudiant` must be a structure declared in the same `Types` section before the array
type. Direct array declarations may also use a previously declared structure type:

```text
Variables
    etudiants: TableauEtudiants
    livres: tableau[1..5] de Livre
```

Arrays support the five simple element types and named structure element types. Bounds
may be negative or non-zero and must be integers with lower <= upper. Multidimensional
arrays use row-major storage, with one index per declared dimension.

Variables may use named types or direct declarations:

```text
Variables
    nombres: TableauEntiers
    valeurs: tableau[0..5] de reel
```

Array storage is fixed-size and row-major. Simple-type elements are explicitly
uninitialized; reading one before assignment is a runtime error. Each structure element
is allocated as a distinct structure value with its own fields; fields are individually
uninitialized until assigned, matching ordinary structure variables. Assigning one
structure element to another copies the structure value, so later field updates do not
alias the source element.

Indexes are integer expressions, and each is checked against its corresponding dimension
at runtime. Too few or too many indexes, out-of-bounds indexes, incompatible element or
field assignments, and indexing non-array variables are rejected. Structure fields may
be accessed directly through one indexed array element, as in `etudiants[i].nom`.
Chained nested-structure field paths are not currently supported.

## Milestone 4 procedures and functions

Procedures and functions are declared before the main `Debut` block:

```text
Procedure Afficher(n: entier)
Debut
    Ecrire(n)
Fin

Fonction Addition(a: entier, b: entier): entier
Debut
    Addition = a + b
Fin
```

Parameters support simple types, named arrays, and named structures. Multiple names may
share a type before the colon; a comma after the type begins a new parameter group:

```text
Fonction NomComplet(nom, prenom: chaine, age: entier): chaine
```

This declares `nom` and `prenom` as `chaine`, and `age` as `entier`. Each name is a
separate parameter in call order. Parameters use value semantics: a parameter is copied
into an invocation-local scope, and modifying it does not modify the caller's variable.
Local variables are isolated between calls. Calls access global variables through the
global scope, while a same-named local variable shadows the global variable.

Functions return values only by assigning to their own name. Assignments to the function
name are invocation-local and must match the declared return type. Reaching `Fin` without
a valid assignment is a runtime error. Recursive calls receive independent parameters,
local variables, and return slots. Recursion is limited to 64 calls.

Reference parameters are not implemented. `Retourner` is not implemented.

## Procedure and function identifier capitalization

Procedure and function names are case-sensitive. `Facto`, `facto`, and `FACTO` are
distinct identifiers. Calls and declarations must use exactly the same spelling.
Inside a function, only the exact declared function name assigns the invocation's
return value; for example, `Facto = n` is valid inside `Fonction Facto`, while
`facto = n` is an ordinary variable assignment and does not assign the return value.
Exact duplicate procedure/function declarations are rejected; differently capitalized
names may coexist. This capitalization rule does not apply to keywords, types, variables,
or fields, which retain their existing case behavior.

## Milestone 6 built-in functions

Built-in names are case-insensitive. User-defined procedure and function names remain
case-sensitive. An exact-case user-defined function takes precedence over a built-in with
the same spelling; otherwise built-ins are resolved before user-defined calls.
Unknown calls use the existing user-defined function/procedure resolution rules.

String operations use 1-based Unicode character positions. `copy(chaine, position, longueur)`
extracts characters beginning at `position`; valid positions are 1 through the string length,
and `length` is zero or positive. If a copy reaches past the string end, it returns the
available remaining characters. `position(sous_chaine, chaine)` returns the 1-based position
of the first match and returns `0` when absent. `long("")` is `0`.

- `long(chaine): entier`
- `copy(chaine, entier, entier): chaine`
- `position(chaine, chaine): entier`
- `majus(chaine): chaine`
- `minus(chaine): chaine`
- `ascii(caractere): entier`
- `car(entier): caractere`
- `abs(entier): entier` or `abs(reel): reel`
- `racine(nombre): reel`
- `arrondi(reel): entier`
- `entier(reel): entier`
- `convch(entier|reel|booleen): chaine`

`ascii` returns a Unicode code point. `car` accepts valid Unicode scalar values from 0
through 0x10FFFF except surrogate code points. `racine` rejects negative or infinite
values. `arrondi` rounds halfway values away from zero (for example, 2.5 -> 3 and
-2.5 -> -3). `entier` truncates toward zero. Numeric overflow and invalid finite
representation produce runtime errors.
`convch` converts integers, reals, and booleans to strings; booleans become `vrai` or
`faux`.

## Additional numeric, array, and string built-ins

These built-ins are case-insensitive. Trigonometric functions use radians; `ln` is the
natural logarithm and `log` is base 10. Numeric functions reject non-finite inputs or
results where applicable. `plancher`, `plafond`, and `tronc` return `entier`;
`frac` returns the signed fractional part (for example, `frac(-3.75)` is `-0.75`).
`signe` returns -1, 0, or 1. `pgcd` and `ppcm` accept integers and report overflow.
`modulo` follows the dividend's sign for negative operands; mixed integer/real inputs
produce a real result. `alea(minimum, maximum)` chooses an integer in the inclusive
range and rejects a reversed range.

- `min(nombre, nombre)` / `max(nombre, nombre)`: preserve `entier` when both inputs are
  integers; otherwise return `reel`.
- `plancher(nombre)`, `plafond(nombre)`, `tronc(nombre)`, `frac(nombre)`, `signe(nombre)`
- `modulo(nombre, nombre)`, `pgcd(entier, entier)`, `ppcm(entier, entier)`
- `sin`, `cos`, `tan`, `arcsin`, `arccos`, `arctan`, `ln`, `log`, `exp`: one numeric
  argument; `hypot(nombre, nombre)`; `pi()`
- `alea(entier, entier): entier`

Array `taille` returns the total element count. `borneinf` and `bornesup` return the
lower or upper bound for a 1-based dimension number; if omitted, the first dimension
is used. `somme` and `moyenne` traverse all elements in row-major order and require
initialized numeric elements. Integer-array sums return `entier`; real-array sums and
all averages return `reel`. Empty averages and extrema are runtime errors.
`minimum` and `maximum` support primitive arrays. `trier` sorts primitive arrays in
ascending order; `inverser` reverses the flattened element order. Both return a new
array, preserving its declared bounds. Sorting and reordering do not mutate the input.
Array assignment requires matching element types and the same number and lengths of
dimensions. Values are copied in row-major order, while the destination keeps its
declared bounds; lower bounds do not need to match.

- `taille(tableau): entier`
- `borneinf(tableau[, dimension])`, `bornesup(tableau[, dimension]): entier`
- `somme(tableau numerique)`, `moyenne(tableau numerique)`
- `minimum(tableau primitif)`, `maximum(tableau primitif)`
- `trier(tableau primitif)`, `inverser(tableau): tableau`

String utilities are Unicode-aware where they operate on characters: `reverse` reverses
Unicode scalar values, not bytes or grapheme clusters. `compchaine` performs a
case-sensitive lexical comparison and returns -1, 0, or 1. Replacing an empty target
returns the original string unchanged. `repeat` requires a non-negative count and limits
its output to 16 MiB. Built-in function calls may also appear as standalone statements;
their return value is evaluated and discarded.

- `trim(chaine)`, `ltrim(chaine)`, `rtrim(chaine)`, `reverse(chaine): chaine`
- `startswith(chaine, chaine)`, `endswith(chaine, chaine)`,
  `contains(chaine, chaine): booleen`
- `replace(chaine, cible, remplacement)`, `repeat(chaine, entier): chaine`
- `compchaine(chaine, chaine): entier`

## Milestone 7 file handling

Text files use `Fichier texte`; binary structure files use
`Fichier binaire de TypeNom`.

To use a custom path, assign it to the file variable before opening it:

```text
f = "data.txt"
Ouvrir(f, W)
ecrire(f, contenu)
Fermer(f)
```

Modes are case-sensitive: `W` truncates or creates, `L` opens read-only, and
`A` creates/appends. `lire(f, variable)` reads remaining text. `lire_ligne(f, variable)`
reads one line without newline characters. `EOF(f)` does not consume data.
If no path is assigned, a text file variable defaults to `<variable>.txt`, and a binary
file variable to `<variable>.bin`. In the CLI, these defaults and other relative paths
resolve from the directory containing the `.algo` source file; absolute paths are
unchanged. Library execution uses the process working directory by default, or an explicit
base directory when using `execute_with_io_in_directory`.

Binary records use explicit little-endian serialization. A record contains the UTF-8
structure type name length and name, payload length, field count, and fields in declared
order. Integers/reals use 8 bytes, strings use UTF-8 with a 64-bit byte length,
booleans use one byte, and characters use UTF-8 with a 32-bit byte length.
Truncated or incompatible records are runtime errors. Nested structures and arrays
inside structures are not yet serialized.

## Comments

`#` means not equal in expression contexts and begins a comment through end of line
when used as a comment marker. A `#` inside a string or character literal is ordinary
content.

## Milestone 9 semantic analysis

Before execution, the library runs a reusable semantic pass over the AST. It validates
duplicate variables, undeclared symbols, primitive and array assignments, boolean
conditions, arithmetic/comparison/logical operands, array indexes and element types,
structure fields, procedure/function calls and arguments, built-in calls, file operations,
and function return assignment.

Multiple independent diagnostics are collected when safe. Source filename, line, and
column are retained. Dynamic bounds and filesystem/permission failures remain runtime
checks.

`algo --check program.algo` performs lexical, syntactic, and semantic validation without
execution and exits nonzero if diagnostics exist.

## Milestone 9 CLI and distribution

The `algo` executable supports execution, `--check`, `--quiet`, `--help`, `--version`,
and `--diagnostics-format human|json`. Program output remains stdout; diagnostics remain
stderr. Missing files and invalid arguments use a nonzero exit code.

Release builds are native binaries for Windows x86_64 and Linux x86_64. Linux releases
target musl where the workflow can provide it. Cross-platform execution and clean-machine
testing must be confirmed by the relevant platform environment.

## Deferred features

Descending loops, static IDE-oriented validation, break/continue, and reference
parameters are not implemented.
