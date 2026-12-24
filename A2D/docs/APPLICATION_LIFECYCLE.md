# Application lifecycle

`Run()` is the application host. Before calling it, set window configuration with `CreateWindow` and declare the required Algo procedures `Init()`, `Update(deltaTime: reel)`, and `Draw()`. The runner validates names, procedure kinds, arities, and the update parameter before entering the loop.

```mermaid
sequenceDiagram
    participant Main as Algo main
    participant Host as A2D runner
    participant User as Algo callbacks
    Main->>Host: CreateWindow; Run()
    Host->>Host: validate callbacks; create window/GPU
    Host->>User: Init()
    loop until close
      Host->>Host: process OS events; update input
      Host->>User: Update(deltaTime)
      Host->>Host: advance built-in runtime systems
      Host->>User: Draw()
      Host->>Host: submit and present; pace frame
    end
```

The default window is 800×600 with title `A2D Application` when no explicit configuration is made. Scheduling targets 60 FPS; delta time is monotonic seconds and clamped to one second after stalls. Input edges remain available through `Draw` then clear. Callbacks run synchronously on the event-loop thread. There is no user event or cleanup callback; Rust ownership releases host resources when the loop exits. Audio and other explicitly initialized systems have subsystem-specific lifecycle rules. Related: [windowing](WINDOWING.md), [timing](TIMING.md), [resources](RESOURCES.md).
