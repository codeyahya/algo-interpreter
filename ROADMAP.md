# Roadmap

1. **Milestone 1 - Core interpreter**: structure, simple types, assignments, expressions,
   `Ecrire`, diagnostics, CLI, library API.
2. **Milestone 2 - Input and control flow**: **Completed** - `Lire`, `Si`, `Pour`,
   `TantQue`, `Repeter`, nested blocks, and simulated/console I/O.
3. **Milestone 3 - Arrays**: **Completed** - 1D/multidimensional arrays, arbitrary bounds,
   named/direct declarations, typed indexing and assignment, including arrays of declared
   structures and indexed structure-field access.
4. **Milestone 4 - Procedures and functions**: **Completed** - parameters, local scopes,
   recursion, value semantics, function-name returns.
5. **Milestone 5 - Structures**: **Partially implemented** - named structures and primitive
   fields are supported, including structure arrays. Chained nested-structure fields and
   nested structure serialization remain incomplete.
6. **Milestone 6 - Built-ins**: **Completed** - string, character and mathematical functions.
7. **Milestone 7 - Files**: **Completed** - text files, binary structure records,
   EOF, and `#` comments.
8. **Milestone 8 - Validation and distribution**: **Completed** - reusable semantic
   analysis, static checks, multiple diagnostics, and CLI `--check`.
9. **Milestone 9 - CLI and project management**: **Completed** - standalone execution,
   project create/init/discovery/run/check/info, source package build/clean, JSON diagnostics,
   and release builds. Native compilation, frameworks, dependencies, and remote package
   management remain future milestones.
10. **Milestone 10 - Constants and multiple selection**: **Completed** - immutable scalar
    `Constantes` declarations and first-match `Selon` selection with multiple labels.
11. **Milestone 11 - Multi-file programs and structured errors**: **Completed** - nested
    canonical `Importer` loading with cycle diagnostics, plus catchable runtime failures
    handled by `Essayer`, `Attraper`, and `Finalement`.
 