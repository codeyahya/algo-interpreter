# Algo Interpreter

An interpreted French-style Algorithmique pseudocode language implemented in Rust.

The detailed language documentation for learners and AI coding agents is indexed in
[docs/language/README.md](docs/language/README.md). Start with the [Language Reference](docs/language/LANGUAGE_REFERENCE.md), or use the [AI Guide](docs/language/AI_GUIDE.md) when generating Algo source.

## Build and run

```powershell
cargo build
cargo run -- code_examples/Condition.algo
cargo run -- --check code_examples/Condition.algo
```

## Aserve HTTP framework

Aserve is developed as a separate framework crate. Install its host with
`cargo install --path aserve`, then run an imported Algo application with
`aserve run server.algo`. See the [Aserve guide](aserve/README.md) for routes, handlers,
request/response data, JSON, and complete examples. Ordinary Algo files still run with the
existing `algo` CLI without a project manifest.

## Examples

### Conditional

```text
Si age >= 18 Alors
    Ecrire("Majeur")
Sinon
    Ecrire("Mineur")
FinSi
```

### Inclusive for loop

```text
Pour i de 1 a 10 faire
    Ecrire(i)
FinPour
```

### While loop

```text
TantQue i <= 10 faire
    i = i + 1
FinTantQue
```

### Repeat-until loop

```text
Repeter
    i = i + 1
Jusqu'a i = 10
```

### Input

```text
Lire(age)
Lire(nom)
```

Boolean input accepts `vrai`, `faux`, `true`, and `false`.

## Arrays

Comma-separated declarations give each listed variable independent storage:

```text
Variables
    i, j, k: entier
    prix, total: reel
```

```text
Types
    TableauEntiers = tableau[1..10] de entier

Variables
    nombres: TableauEntiers

Debut
    nombres[1] = 10
    Ecrire(nombres[1])
Fin
```

Direct declarations such as `tab: tableau[-2..2, 1..4] de reel` are also supported.

Arrays may also contain declared structures; each indexed structure has independent
fields, and whole-element assignment copies the structure:

```text
Types
    Etudiant = Struct
        nom: chaine
        age: entier
    FinStruct
    Groupe = tableau[1..10] de Etudiant

Variables
    etudiants: Groupe

Debut
    etudiants[1].nom = "Ahmed"
    etudiants[1].age = 19
    etudiants[2] = etudiants[1]
    Ecrire(etudiants[2].nom)
Fin
```

Run the end-to-end example with `cargo run -- examples/ArrayStructTest.algo`.

## Numeric conversion

An `entier` is implicitly converted to `reel` wherever a real value is expected, including
assignments, array elements, structure fields, and procedure/function arguments or returns.
The reverse conversion is not implicit; use `entier(value)` to truncate a real toward zero.
Because `reel` uses 64-bit floating point, very large integers may lose precision when
widened. The `arrondi` and `entier` built-ins accept integer inputs and return them unchanged.

## Quoted literals

Single and double quotes are both accepted. A quoted literal containing exactly one
Unicode character is a character; empty or longer literals are strings. For example,
`initiale = "Y"` and `nom = 'Yahya'`.
The `+` operator concatenates `chaine` and `caractere` values in either order, so
`nom + " " + prenom` is valid.

## Procedures and functions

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

Procedures and functions are declared before `Debut`. Parameters may share a type:
`Fonction NomComplet(nom, prenom: chaine, age: entier): chaine` declares the first two
parameters as `chaine` and the last as `entier`. Parameters use value semantics. Functions
return a value by assigning to the function name.

## Built-in functions

Built-in names are case-insensitive. String indexing is 1-based and uses Unicode
characters. `position()` returns `0` when the substring is absent.

```text
Ecrire(long("Bonjour"))
Ecrire(copy("Bonjour", 2, 3))
Ecrire(position("jour", "Bonjour"))
Ecrire(majus("bonjour"))
Ecrire(ascii('A'))
Ecrire(car(65))
Ecrire(abs(-10))
Ecrire(racine(9))
Ecrire(arrondi(-2.5))
Ecrire(entier(-3.9))
Ecrire(convch(42))
Ecrire(convch(3.5))
Ecrire(convch(vrai))
```

The built-in library also includes numeric helpers (`min`, `max`, `modulo`, `pgcd`,
`ppcm`), math functions (`sin`, `cos`, `ln`, `log`, `exp`, `hypot`, `pi`), inclusive
integer random generation (`alea`), array helpers (`taille`, `somme`, `moyenne`,
`minimum`, `maximum`, `trier`, `inverser`, and bounds), and string utilities (`trim`,
`replace`, `reverse`, `repeat`, and comparisons). See [LANGUAGE_SPEC.md](LANGUAGE_SPEC.md)
for supported functions, type rules, and edge-case behavior. Run
`examples/bibliotheque_builtins.algo` for a combined example.

## Files and comments

A custom path may be assigned to a file variable before opening it:

```text
Variables
    f: Fichier texte
Debut
    f = "data.txt"
    Ouvrir(f, W)
    ecrire(f, "Bonjour")
    Fermer(f)
Fin
```

Use `L` for reading, `A` for appending, `lire` for remaining text,
`lire_ligne` for one line, and `EOF(f)` for end-of-file checks. Use `#` for
not-equal in expressions. At the start of a line or after a completed statement,
`#` comments through end of line; inside a string or character literal it is ordinary
content. In CLI execution, relative file paths resolve from the directory containing
the `.algo` file, regardless of the shell's current directory. If no path is assigned,
text and binary file variables default to `<variable>.txt` and `<variable>.bin` in
that directory.

`convch` converts an `entier`, `reel`, or `booleen` to a `chaine`; booleans become
`vrai` or `faux`.

## Semantic checking

```powershell
algo --check program.algo
```

`--check` performs lexical, syntactic, and semantic validation without executing the
program. Semantic diagnostics cover undeclared variables, assignment incompatibilities,
control-flow conditions, array indexes and element types, structure fields, procedure
and function calls, built-in arguments, file operations, and function return assignment.

## Command-line interface

```powershell
algo program.algo
algo --check program.algo
algo --quiet program.algo
algo --diagnostics-format json --check program.algo
algo --help
algo --version
```

Execution writes program output to stdout and diagnostics to stderr. `--check` does not
execute the program. JSON diagnostics are emitted as a JSON array to stderr.

### Algo projects

```powershell
algo new MyApplication
cd MyApplication
algo run
algo check
algo build
algo info
algo clean
```

Run `algo init` inside an existing directory to add missing project files without replacing existing files. `algo run src/test.algo` and `algo check src/test.algo` select a project-relative source file. Project commands search the current directory and its parents for `algo.toml`.

The manifest uses this initial format:

```toml
[project]
name = "MyApplication"
version = "0.1.0"
entry = "src/main.algo"
```

`algo build` prepares `build/<project-name>` as a source package; it does not compile a native executable. `algo clean` removes that generated `build/` directory.

## Installation

Windows: download `algo-windows-x86_64-<version>.zip`, extract `algo.exe`, optionally
add its folder to `PATH`, and run `algo.exe program.algo`.

Linux: download `algo-linux-x86_64-<version>.tar.gz`, extract it, run
`chmod +x algo`, and run `./algo program.algo`.

Release executables do not require Rust, Cargo, or another development toolchain.

## Library API

The Rust library exports `parse_source`, `analyze_source`, `execute_source_with_io`,
`Lexer`, `Parser`, `ExecutionOutput`, and `IOHandler`. Implement `IOHandler` for IDE or
custom input/output integration. Embedding applications can register native functions and
synchronous Algo callbacks with `NativeRegistry` and `execute_with_native_registry`; see the
[native interoperability guide](docs/native-interoperability.md) for the lifecycle, ownership,
and threading rules.
