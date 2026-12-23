# Syntax grammar

This EBNF follows `src/parser/parser.rs`; it omits whitespace and token-span details. Keywords are matched case-insensitively. Newlines and semicolons separate statements/declarations. **Implemented and verified** forms are supported; type dependencies in `Types` are declaration-order sensitive.

```ebnf
program       = newline*, "Algorithme", identifier, newline*, { import_decl, newline* }, [constants_section], [types_section], [constants_section],
                [variables_section], { procedure | function }, "Debut",
                { statement }, "Fin", newline*, EOF
              | newline*, { import_decl, newline* }, [constants_section], [types_section], [constants_section],
                [variables_section], { procedure | function }, [ "Debut", { statement }, "Fin", newline* ], EOF ; (* if Debut is omitted, at least one declaration is required *)
module        = newline*, [ "Algorithme", identifier, newline* ], { import_decl, newline* }, [constants_section], [types_section], [constants_section],
                [variables_section], { procedure | function }, ["Debut", { statement }, "Fin"], EOF ;
import_decl   = "Importer", quoted_string ; (* .algo source module or .algoxh native library declaration *)
types_section = "Types", newline*, { struct_decl, newline* | array_type_decl, newline* } ;
constants_section = "Constantes", newline+, { identifier, "=", expression, newline+ } ;
variables_section = "Variables", newline*, { variable_decl, newline* } ;
struct_decl   = identifier, "=", "Struct", newline+, { field_decl }, "FinStruct" ;
field_decl    = identifier, ":", type ;
array_type_decl = identifier, "=", "tableau", array_spec ;
variable_decl = identifier, { ",", identifier }, ":", type ;
type          = simple_type | identifier | "tableau", array_spec
              | "Fichier", "texte" | "Fichier", "binaire", "de", identifier ;
simple_type   = "entier" | "reel" | "chaine" | "booleen" | "caractere" ;
array_spec    = "[", bound, "..", bound, { ",", bound, "..", bound }, "]",
                "de", (simple_type | declared_struct) ;
bound         = [ "-" ], integer ;

procedure     = "Procedure", identifier, "(", [parameters], ")", newline*,
                [local_variables], "Debut", { statement }, ("Fin" | "FinProcedure") ;
function      = "Fonction", identifier, "(", [parameters], ")", ":", return_type,
                newline*, [local_variables], "Debut", { statement },
                ("Fin" | "FinFonction") ;
parameters    = parameter_group, { ",", parameter_group } ;
parameter_group = ["var"], identifier, { ",", identifier }, ":", type ;
return_type   = simple_type | declared_struct | declared_array | "tableau", array_spec ;
local_variables = "Variables", newline+, { variable_decl } ;

statement     = assignment | write | input | if_stmt | selon_stmt | try_stmt | for_stmt | while_stmt
              | repeat_stmt | procedure_call | file_stmt ;
assignment   = lvalue, "=", expression ;
lvalue        = identifier, [ array_indexes ], [ ".", identifier, { ".", identifier } ] ;
              (* array field form: identifier, array_indexes, ".", field_path *)
array_indexes = "[", expression, { ",", expression }, "]" ;
write         = "Ecrire", "(", [expression, { ",", expression }], ")" ;
input         = "Lire", "(", lvalue, ")" ;
if_stmt       = "Si", expression, "Alors", { statement },
                ["Sinon", { statement }], "FinSi" ;
selon_stmt    = "Selon", expression, "Faire", { case_clause }, ["Sinon", { statement }], "FinSelon" ;
case_clause   = expression, { ",", expression }, ":", { statement } ;
try_stmt      = "Essayer", { statement }, ["Attraper", { statement }],
                ["Finalement", { statement }], "FinEssayer" ;
for_stmt      = "Pour", identifier, "De", expression, "A", expression,
                [ "(", "pas", "=", expression, ")" ], "Faire",
                { statement }, "FinPour" ;
while_stmt    = "TantQue", expression, "Faire", { statement }, "FinTantQue" ;
repeat_stmt   = "Repeter", { statement }, ("Jusqua" | "Jusqu'a"), expression ;
procedure_call = identifier, "(", [expression, { ",", expression }], ")" ;
file_stmt     = "Ouvrir", "(", identifier, ",", ("W" | "L" | "A"), ")"
              | "Fermer", "(", identifier, ")"
              | "Lire", "(", identifier, ",", identifier, ")"
              | "Lire_ligne", "(", identifier, ",", identifier, ")"
              | "Ecrire", "(", expression, ")" ; (* file write is distinguished semantically *)

expression    = or_expr ;
or_expr       = and_expr, { "ou", and_expr } ;
and_expr      = compare_expr, { "et", compare_expr } ;
compare_expr  = add_expr, { ("==" | "#" | "<" | ">" | "<=" | ">="), add_expr } ;
add_expr      = multiply_expr, { ("+" | "-"), multiply_expr } ;
multiply_expr = unary_expr, { ("*" | "/" | "div" | "%" | "mod"), unary_expr } ;
unary_expr    = ("-" | "non"), unary_expr | power_expr ;
power_expr    = primary, [ "^", unary_expr ] ;
primary       = integer | real | quoted_literal | "vrai" | "faux" | "EOF", "(", identifier, ")"
              | identifier, [ array_indexes | ".", field_path | "(", [arguments], ")" ]
              | "(", expression, ")" ;
field_path    = identifier, { ".", identifier } ;
arguments     = expression, { ",", expression } ;
```

## Lexical forms

- Identifiers start with a Unicode alphabetic character or `_`, and continue with Unicode alphanumeric characters, `_`, or apostrophe. Variable case is significant.
- The lexer reserves these case-insensitive keyword tokens: `Algorithme`, `Types`, `Variables`, `Debut`, `Fin`, `Si`, `Alors`, `Sinon`, `FinSi`, `Pour`, `Faire`, `FinPour`, `TantQue`, `FinTantQue`, `Repeter`, `Jusqua`, `Jusqu'a`, `Ecrire`, `Lire`, `vrai`, `faux`, `div`, `mod`, `et`, `ou`, `non`, the five simple type names, `Fichier`, `Binaire`, `Struct`, `FinStruct`, `Ouvrir`, `Fermer`, `EOF`, `Lire_ligne`, `Procedure`, `Fonction`, `FinProcedure`, `FinFonction`, and `var`. Contextual words such as `de`, `a`, and `texte` are matched case-insensitively by the parser but lex as identifiers; their legality depends on position.
- Additional reserved keywords are `Importer`, `Constantes`, `Selon`, `FinSelon`, `Essayer`, `Attraper`, `Finalement`, and `FinEssayer`. Imports require quoted `.algo` or `.algoxh` paths and may precede the `Algorithme` header or follow its name.
- Integer digits are ASCII decimal. A decimal point not followed by another dot forms a real literal. Exponents are not lexed.
- Single and double quoted literals are supported; escapes include `\n`, `\t`, `\\`, `\'`, and `\"`. Unknown escapes lose the slash and keep the escaped character.
- `//` and `#` start comments outside literals. `#` remains an inequality token where the lexer recognizes it as an expression operator; comment use is supported at statement boundaries.
- `<>` is rejected. Assignment is `=`, equality is `==`.
- Precedence, high to low: primary, right-associative `^`, unary `-`/`non`, `* / div % mod`, `+ -`, comparisons, `et`, `ou`. Binary levels associate left. Use parentheses when in doubt.

## Grammar restrictions

Declarations precede `Debut`. `Types` can contain structs and named arrays; type references must already exist. `Lire` is also overloaded: one mutable lvalue means console input; two identifiers mean file read. File `Ecrire(file, value)` is accepted as a statement alongside standard multi-argument `Ecrire` and is distinguished by semantic type checking. A procedure/function body can close with `Fin`, `FinProcedure`, or `FinFonction`.
