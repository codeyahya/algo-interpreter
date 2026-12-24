# Windowing

`CreateWindow(title, width, height)` configures the window before `Run`; it returns a typed `Window` value. If omitted, the host uses 800×600 and `A2D Application`. A2D creates and owns the native window as part of `Run` and processes OS events in its loop. Coordinates exposed by drawing and input use logical pixels with top-left origin. Window resizing/high-DPI behavior is handled by the host; scissor rectangles convert to framebuffer pixels at render time. There is no separate public event pump or user close callback.
