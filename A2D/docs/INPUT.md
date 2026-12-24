# Input

The A2D event loop updates keyboard, mouse, cursor and wheel state before `Update`. Held state persists until release or focus loss. Press/release edges and wheel accumulation remain visible in `Update` and `Draw`, then clear after presentation. Repeat keydown does not enqueue another press. `GetKeyPressed()` and `GetCharPressed()` each pop one queued event and return `0` when empty; character values are Unicode scalar values.

Key constants cover letters, digits, common controls and F1–F12. Mouse IDs are left 0, right 1, middle 2, back 3, forward 4; unknown IDs safely return false. Coordinates are logical pixels, top-left origin, scaled from high-DPI events. Pointer position is retained outside the window; query `IsCursorOnScreen`. Wheel values are accumulated in line units. Cursor IDs 0–6 are the declared cursor constants. See `A2D.algoxh` for exact names and [examples](EXAMPLES.md).
