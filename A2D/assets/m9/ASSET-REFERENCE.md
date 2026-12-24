# M9 sprite extraction reference

The unmodified source is `assets/AnimationSpritesheet.png` (1536 × 1024 RGBA). Extracted runtime strips are under `assets/m9/sprites`; `verification/contact-sheet.png` shows the resulting sequences in playback order. `examples/extract_m9_assets.rs` reproduces them.

| Sequence | Source crop rectangles (x, y, width, height), pixels | Frames | Output frame |
| --- | --- | ---: | ---: |
| Knight idle | (124,22,110,112), (265,22,106,112), (404,22,104,112), (546,22,105,112) | 4 | 144 × 144 |
| Knight run | (113,140,119,110), (254,140,111,110), (393,140,111,110), (500,140,113,110), (634,140,111,110) | 5 | 144 × 144 |
| Knight jump | (120,260,112,112), (255,260,110,112), (374,260,110,112), (502,260,112,112) | 4 | 144 × 144 |
| Knight attack | (121,382,132,116), (254,382,138,116), (380,382,112,116), (500,382,131,116), (638,382,130,116) | 5 | 144 × 144 |
| Knight hurt | (122,512,112,112), (254,512,112,112), (382,512,112,112), (502,512,112,112) | 4 | 144 × 144 |
| Knight die | (112,630,122,106), (238,630,124,106), (368,630,124,106), (500,630,134,106), (638,630,126,106) | 5 | 144 × 144 |
| Explosion | Top row: (800,55,140,130), (945,50,150,130), (1098,35,145,150), (1288,15,176,170). Bottom row: (800,205,160,170), (968,205,152,170), (1116,205,160,170), (1300,205,192,170) | 8 | 192 × 192 |
| Fire | (795,390,115,120), (910,390,100,120), (1010,390,110,120), (1120,390,100,120), (1220,400,85,110), (1310,410,80,100), (1422,420,76,90) | 7 | 128 × 128 |
| Smoke | Centers x=850, 960, 1060, 1160, 1260, 1360, 1460; each crop 96 × 112 at y=510 | 7 | 112 × 128 |
| Sparkles | Centers x=875, 945, 1015, 1085, 1155, 1225, 1295, 1365, 1440; each crop 64 × 72 at y=610 | 9 | 72 × 96 |
| Energy | Centers x=875, 955, 1035, 1115, 1195, 1275, 1355, 1435, 1510; each crop 64 × 72 at y=686 (last clipped to source edge) | 9 | 72 × 96 |

Each crop is centered horizontally and bottom-aligned on its output frame. A 4-connected flood fill removes edge-connected pixels whose neighboring RGB channels differ by at most 3. This keeps the opaque knight outlines while removing much of the smooth surrounding matte. It does not remove interior background islands. The source has a colored, textured background, so some effects (especially the explosion and smoke tails) retain edge fragments or lose faint outer glow. Inspect the contact sheet before reusing those frames where clean compositing is essential. No labels were included in the knight crops.

The source file did not include redistribution or authorship information. Its license is therefore unknown; verify permission before redistributing the source or derived artwork.
