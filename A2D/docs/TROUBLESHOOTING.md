# Troubleshooting

- **Import not found:** check `A2D.algoxh` beside the entry file or pass its parent using `--import-root`; nested imports resolve relative to their own file first.
- **Lifecycle validation fails:** declare case-sensitive procedures `Init()`, `Update(deltaTime: reel)`, and `Draw()` before `Run()`.
- **Asset not found:** paths are relative to the entry Algo file directory by default, not necessarily the shell directory; inspect runner working-directory overrides.
- **Window/GPU cannot start:** use a desktop session with a supported graphics backend.
- **Audio unavailable/not ready:** check output device and poll `IsSoundReady`/`IsMusicReady` before relying on loaded data.
- **Stale handle/runtime diagnostic:** do not use a resource after unload/destroy or after its owning subsystem/runtime closes.
- **Tiled import rejected:** see [`TILEMAP_REFERENCE.md`](../TILEMAP_REFERENCE.md) for unsupported Tiled formats.
