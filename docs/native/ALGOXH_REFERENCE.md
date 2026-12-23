# `.algoxh` declaration reference

`.algoxh` is an English, declaration-only file format for native library interfaces. `Importer "Library.algoxh"` resolves it through normal importer-relative and configured import-root lookup. The loader parses the header, makes its native types available to Algo declarations, and exposes native function and procedure signatures to semantic analysis. Importing a declaration does not load Rust code.

An embedding host registers implementations in the generic `NativeRegistry`, obtains imported signatures with `modules::native_signatures(&loaded.native_libraries)`, then calls `registry.for_signatures(...)`. This verifies that every imported declaration has a typed implementation with a matching signature and returns a registry scoped to imported declarations. Custom native values use the existing `Value::Struct` representation with the declared type name; native implementations validate resource identity and internal fields.

## Grammar (EBNF)

```ebnf
file        = { newline | doc-comment | ordinary-comment | declaration } ;
declaration = library | type | constant | function | procedure ;
library     = "library" PascalIdentifier ;
type        = "type" PascalIdentifier ;
constant    = "const" PascalIdentifier ":" type-name "=" literal ;
function    = "function" PascalIdentifier "(" [ parameters ] ")" ":" type-name ;
procedure   = "procedure" PascalIdentifier "(" [ parameters ] ")" ;
parameters  = parameter { "," parameter } ;
parameter   = Identifier ":" type-name ;
type-name   = "string" | "int" | "float" | "double" | "boolean" | "character" | PascalIdentifier ;
literal     = integer | real | string-literal | character-literal | "true" | "false" ;
```

Declarations are line-oriented except that signatures may span lines. Exactly one `library` declaration is required and it must be first. All public names, including library and custom type names, use PascalCase. Parameter names are local identifiers. Custom types may be referenced before their declaration. Duplicate public names are rejected across declaration categories.

## Types and constants

| Type | Intended Rust type |
|---|---|
| `string` | `String` |
| `int` | `i64` |
| `float` | `f32` |
| `double` | `f64` |
| `boolean` | `bool` |
| `character` | `char` |

`float` and `double` are distinct AST variants. Custom types have no resource, ownership or value semantics in this milestone. Constants retain a typed literal; expressions are not accepted.

Constant compatibility is exact: `string`, `int`, `float`, `double`, `boolean`, and `character` accept string, integer, real, boolean, and character literals as shown by their matching types. Integer literals are rejected for both `float` and `double`; no numeric coercion occurs. A leading minus is accepted for numeric literals. Numeric values must fit the AST representation (`i64` for `int`, `f64` for real literals); invalid/out-of-range literals produce parse diagnostics.

## Documentation

`///` starts a documentation line. Consecutive documentation lines combine with newline characters and attach to the immediately following declaration. Blank lines and ordinary `//` comments do not clear pending documentation; the ordinary comment text is never included. Starting a declaration consumes the pending block, even if that declaration is malformed, so documentation cannot leak to a later declaration. A trailing block without a following declaration is ignored.

## AST and diagnostics

`Header` stores the optional spanned library identity and ordered `Declaration` values. Declarations distinguish types, constants, functions and procedures and retain spans; function parameters and return types use the header-specific `Type` enum. `Literal` preserves integer, real, string, character and boolean values. `Header::binding_id(name)` derives `LibraryName.DeclarationName` without runtime integration.

`parse` returns a recoverable header plus diagnostics using the interpreter `Diagnostic` structure and stable `ALGOXH-*` codes. Syntax errors use `ALGOXH-P*`; validation errors use `ALGOXH-V*`. Unknown custom types are checked after parsing the complete file, allowing forward references. No Rust implementation or framework installation is inspected.

Parsing recovers at declaration line boundaries and preserves later valid declarations where practical. Multiline signatures are supported. A missing closing parenthesis or malformed parameter reports a diagnostic and resumes at the next line; recovery is intentionally line-oriented and does not attempt to interpret executable syntax.

## Illustrative A2D header

```text
library A2D
type Window
type Texture
type Vector2
type Color
type Rectangle
type AudioStream
const DefaultWidth: int = 1280
const DefaultHeight: int = 720
const DefaultTargetFPS: int = 60
/// Creates a new application window.
function CreateWindow(title: string, width: int, height: int): Window
/// Closes an existing window.
procedure CloseWindow(window: Window)
/// Returns whether the window is still open.
function IsWindowOpen(window: Window): boolean
/// Clears the screen with the specified color.
procedure ClearBackground(color: Color)
/// Draws a rectangle.
procedure DrawRectangle(x: int, y: int, width: int, height: int, color: Color)
/// Creates a two-dimensional vector.
function CreateVector(x: float, y: float): Vector2
/// Returns the length of a vector.
function VectorLength(vector: Vector2): double
/// Loads a texture from an image file.
function LoadTexture(path: string): Texture
/// Releases a texture resource.
procedure UnloadTexture(texture: Texture)
/// Loads an audio file.
function LoadAudio(path: string): AudioStream
/// Starts audio playback.
procedure PlayAudio(audio: AudioStream)
/// Stops audio playback.
procedure StopAudio(audio: AudioStream)
```
