# File I/O

The file subsystem is **Implemented and verified** for text files and flat structures in binary record files. Examples are exercised by interpreter tests. Paths assigned to file variables resolve relative to the active execution directory; CLI standalone execution uses the source file's directory, while `algo run` uses the project root.

## Declarations and modes

```text
Variables
    texte: Fichier texte
```

Binary files declare one record type:

```text
Types
    Personne = Struct
        nom: chaine
        age: entier
    FinStruct
Variables
    fichier: Fichier binaire de Personne
```

Assign an optional path before opening. Without a path, names default to `<variable>.txt` or `<variable>.bin` in the execution directory. Use exact uppercase mode tokens:

- `W`: create/truncate and write.
- `A`: create if needed and append.
- `L`: open existing file for reading.

An already-open variable cannot be opened again. Close with `Fermer(f)`; closing flushes writers. Always close files before the program ends if output must be flushed deterministically.

## Text files

`ecrire(file, string_expression)` writes text without adding a newline. `lire(file, destination)` reads the remaining contents into a `chaine`; `lire_ligne(file, destination)` reads one line and strips its line ending. `EOF(file)` returns whether the read cursor has reached end. Reading beyond EOF with a read operation is a runtime error.

```text
Algorithme Texte
Variables
    f: Fichier texte
    ligne: chaine
Debut
    f = "notes.txt"
    Ouvrir(f, W)
    ecrire(f, "Premier" + "\n" + "Second")
    Fermer(f)
    Ouvrir(f, L)
    lire_ligne(f, ligne)
    Ecrire(ligne)
    Ecrire(EOF(f))
    Fermer(f)
Fin
```

Text write requires a `chaine` expression (characters can be concatenated or assigned to strings). Read destination must be a string variable. Text files opened for writing/appending cannot be read, and `EOF` requires an open readable text file.

## Binary files

`ecrire(file, structure_value)` appends one typed record; `lire(file, structure_variable)` reads one record. Record type names are stored with each record and checked on read. `EOF(file)` checks the binary read cursor; reading at EOF errors.

```text
Algorithme Records
Types
    Personne = Struct
        nom: chaine
        age: entier
    FinStruct
Variables
    f: Fichier binaire de Personne
    p: Personne
Debut
    p.nom = "Ada"
    p.age = 12
    Ouvrir(f, W)
    ecrire(f, p)
    Fermer(f)
    Ouvrir(f, L)
    lire(f, p)
    Ecrire(p.nom, p.age)
    Fermer(f)
Fin
```

Serialization is a custom Algo format, not a portable language-neutral or stable interchange standard. Each record frame stores a 32-bit little-endian UTF-8 type-name byte length, type-name bytes, a 64-bit little-endian payload byte length, then the payload. The payload stores a 32-bit little-endian field count followed by fields in declaration order. Field tags are: 1 integer (signed 64-bit LE), 2 real (64-bit IEEE value LE), 3 string (64-bit LE UTF-8 byte length and bytes), 4 boolean (one byte 0/1), 5 character (32-bit LE UTF-8 byte length and bytes). Supported fields are primitive integer, real, string, boolean, and character. **Partially implemented:** nested structure and array fields may be declared but binary serialization supports only primitive fields; unsupported field types fail at runtime. Uninitialized fields also fail during write. Malformed/truncated records produce runtime diagnostics. `A` appends records; `W` truncates existing content.

## Operations summary

| Operation | Form | Result / restriction |
|---|---|---|
| Open | `Ouvrir(f, W|L|A)` | Mode token case must be exact uppercase. |
| Close | `Fermer(f)` | Flushes writer and releases handle. |
| Text read all | `lire(f, chaineVariable)` | Reads remaining content. |
| Text read line | `lire_ligne(f, chaineVariable)` | One line without `\n`/`\r\n`. |
| Text write | `ecrire(f, chaineExpression)` | Writes bytes, no newline added. |
| Binary read | `lire(f, structVariable)` | Destination must match declared record type. |
| Binary write | `ecrire(f, structExpression)` | Source must match declared record type. |
| End of file | `EOF(f)` | Boolean; requires an open file; read mode for both file kinds. |

File errors include opening failures, wrong file kind/mode, closed handles, EOF reads, mismatched record types, and malformed binary data.
