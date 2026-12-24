# Images, textures, fonts and text

`Image` is CPU-side RGBA8 data; `Texture` is a GPU upload. They have distinct typed generational handles and explicit unload operations. Images support create/load, pixel access, crop, resize, flip, rotation and PNG/JPEG/BMP/TGA export. Texture filtering supports nearest/linear; wrapping supports clamp/repeat/mirrored repeat. Texture updates require unchanged dimensions. Relative asset paths resolve against the entry Algo file directory (unless runner working directory is overridden).

Text uses `LoadFont` for TTF/OTF, `SetDefaultFont`, `DrawText`, `DrawTextEx`, wrapped drawing, and measurement. Without a selected font, `DrawText` uses platform sans-serif. Shaping supports bidi and fallback; explicit paragraph direction/alignment controls are not exposed. Text and images share ordered rendering, camera and clipping.

Render textures, shaders and post-processing are also implemented. Render targets allow one active target scope; nested target scopes are rejected. Shader files use WGSL and require `fs_main(input: A2DVertexOutput) -> @location(0) vec4<f32>`. Post-processing is opt-in. See `RenderTextures.algo`, `ShaderBasics.algo`, and `PostProcessing.algo` in [examples](EXAMPLES.md); exact names are in [functions](reference/FUNCTIONS.md).
