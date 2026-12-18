# Built-ins reference

All built-in names are case-insensitive. Signatures below describe statically accepted argument categories; `caractere` is accepted where a `chaine` argument is specified where string coercion is implemented. Built-ins can generally be called as expressions and standalone statements, except mutating procedures (`efface`, `insert`) and the two-argument destination form of `convch`. User-defined exact-case functions can take precedence as described in [Types and Semantics](TYPES_AND_SEMANTICS.md).

Status: each listed operation is **Implemented and verified** by implementation plus interpreter tests, unless marked partial.

## Character, string, and conversion

| Name | Signature / result | Behavior and notable edges |
|---|---|---|
| `long(s)` | `chaine`/`caractere` → `entier` | Unicode scalar count. |
| `copy(s, position, length)` | string, integer, integer → string | 1-based Unicode position; position beyond end or negative length errors; length is clamped to the remaining characters. |
| `position(needle, source)` | string, string → integer | 1-based first match; returns `0` when absent and `1` for an empty needle. |
| `majus(s)` | string or character → corresponding uppercase value | Unicode uppercase. A character whose uppercase expands to multiple scalars errors. |
| `minus(s)` | string-like → string | Unicode lowercase. |
| `ascii(s)` / `asc(s)` | character or string → integer | Requires exactly one scalar in code range 0..255; returns its value. |
| `car(code)` | integer → character | Converts integer 0..255; negative and out-of-range values error. |
| `succ(c)` / `pred(c)` | character → character | Adjacent ASCII code point only (0..255); boundary errors. |
| `convch(value)` | integer, real, boolean → string | Boolean spellings are `vrai`/`faux`. |
| `convch(value, destination)` | integer, real, boolean; mutable string destination | Mutates the destination; standalone statement form only. |
| `trim(s)`, `ltrim(s)`, `rtrim(s)` | string-like → string | Removes Unicode whitespace at both, left, or right side. |
| `reverse(s)` | string-like → string | Reverses by Unicode scalar values. |
| `startswith(a,b)`, `endswith(a,b)`, `contains(a,b)` | strings → boolean | Case-sensitive string operations. |
| `replace(source, target, replacement)` | strings → string | Replaces all matches; empty target leaves source unchanged. |
| `repeat(source, count)` | string, integer → string | Negative count errors; output capped at 16 MiB. |
| `compchaine(a,b)` | strings → integer | Lexical comparison: `-1`, `0`, or `1`. |
| `efface(destination, position, length)` | mutable string, integer, integer | Procedure; 1-based position, nonnegative length. Position may equal end+1. |
| `insert(value, destination, position)` | string-like, mutable string, integer | Procedure; inserts at 1-based position, including end+1. |

`efface` and `insert` require a mutable `chaine` variable in their destination position; they cannot be nested as expressions. `ascii`/`car` use a 0..255 code range despite their familiar names. `copy`/`position` argument ordering above is the actual implementation order.

## Numeric and mathematical operations

| Name | Signature / result | Behavior and notable edges |
|---|---|---|
| `abs(x)` | numeric → same numeric category | Integer minimum overflow errors. |
| `min(a,b)`, `max(a,b)` | numeric pair → common numeric result | Integer pair returns integer; mixed pair returns real. |
| `modulo(a,b)` | numeric pair → numeric remainder | Zero divisor errors; result category follows numeric rules. |
| `plancher(x)`, `plafond(x)`, `tronc(x)` | numeric → integer | Floor, ceiling, truncation toward zero. |
| `frac(x)` | numeric → real | Fractional component as implemented; integer input is accepted. |
| `signe(x)` | numeric → integer | Sign indicator. |
| `pgcd(a,b)`, `ppcm(a,b)` | integers → integer | Greatest common divisor / least common multiple; overflow guarded. |
| `racine(x)` | numeric → real | Square root; invalid domain errors. |
| `arrondi(x)` | numeric → integer | Rounds to nearest integer; exact half behavior follows Rust rounding (away from zero). Integer input is returned unchanged. |
| `entier(x)` | numeric → integer | Real truncates toward zero; integer input unchanged. |
| `sin(x)`, `cos(x)`, `tan(x)` | numeric → real | Trigonometric functions use radians. |
| `arcsin(x)`, `arccos(x)`, `arctan(x)` | numeric → real | Inverse trigonometric functions; arcsin/arccos require `[-1,1]`. |
| `ln(x)`, `log(x)`, `exp(x)` | numeric → real | Natural log, base-10 log, exponential. Logs require positive input. |
| `hypot(x,y)` | numeric pair → real | Hypotenuse; finite values/results required. |
| `pi()` | no arguments → real | Pi constant. |
| `alea(first,last)` | integer pair → integer | Inclusive range; first > last errors. Equal bounds return that bound. |

Numeric operations reject non-finite values where the implementation checks finiteness; overflow/domain cases produce runtime diagnostics.

## Array operations

| Name | Signature / result | Restrictions |
|---|---|---|
| `taille(array)` | array → integer | Number of flattened stored elements across dimensions. |
| `borneinf(array[, dimension])` | array, optional integer → integer | Lower bound; dimensions are 1-based; default dimension 1. |
| `bornesup(array[, dimension])` | array, optional integer → integer | Upper bound; dimensions are 1-based; default dimension 1. |
| `somme(array)` | numeric array → integer or real | Integer arrays return integer with overflow checks; real or mixed numeric contents return real. |
| `moyenne(array)` | numeric array → real | Empty arrays error. |
| `minimum(array)`, `maximum(array)` | comparable primitive array → element type | Empty array or uninitialized elements error. Structures unsupported. |
| `trier(array)` | comparable primitive array → array | Returns a sorted copy; accepts entier, reel, chaine, booleen, caractere. Structures unsupported; all elements must be initialized. |
| `inverser(array)` | array → array | Returns a reversed copy; supports array element types. |

For multidimensional arrays, reorder operations act on flattened row-major storage. Assignment to an array result retains the destination's declared bounds when shapes are compatible.

## Legacy aliases and type notes

`asc` aliases `ascii`; `/` aliases `div` for integer division; `%` aliases `mod` for integer remainder. There are no omitted legacy built-ins intentionally: this list is derived from `src/builtins/` and semantic builtin signatures. All built-ins validate arity and type; some runtime edge constraints (range, empty inputs, finite values) cannot be proven statically.
