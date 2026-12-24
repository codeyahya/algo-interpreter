# Functions and procedures

The complete exact public signatures are grouped in [`A2D.algoxh`](../../A2D.algoxh), the authoritative Algo-facing declaration. This avoids a second editable copy drifting from the source. Use `rg "^(function|procedure) " A2D/A2D.algoxh` to list all signatures. The file has no inferred overloads: match argument order and declared types exactly.

| Area | APIs |
|---|---|
| Core | window, vector, color, rectangle, primitive drawing, blend and scissor |
| Camera | create/update camera, scope and coordinate conversion |
| Graphics assets | image, texture, render texture, shader, post-processing |
| Lighting | lights, occluders, modes |
| Text/audio | font, measurement, sound and music playback |
| Physics | worlds, bodies, colliders, collision events, raycasts |
| Effects | sprite animation, particle systems |
| Host/input | `Run`, keyboard, mouse and cursor |
| Game runtime | states, scenes, levels, optional entities, time controls |
| Tilemaps | create/import, layers, tiles, objects, navigation, collision |

Subsystem behavior and notable constraints are in [topic guides](../README.md#guides). For every call, consult its declaration and implementation; the index is not a substitute for runtime validation.
