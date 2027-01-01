# ui/internal/engine/engine.go: source of Fenvyr

[Documentation](../README.md) · Source files

Package engine starts the Rust engine and talks to it in JSON lines.

## Functions

- [`Text`](../source/ui-engine-engine-text.md) Text returns the event&#x27;s data when it is a plain string.
- [`Path`](../source/ui-engine-engine-path.md) Path finds the engine program: FENVYR_ENGINE, then next to this program, then the build folder of a source checkout…
- [`Start`](../source/ui-engine-engine-start.md) Start runs the engine for one project folder.
- [`startCommand`](../source/ui-engine-engine-startcommand.md) 
- [`read`](../source/ui-engine-engine-read.md) 
- [`handle`](../source/ui-engine-engine-handle.md) 
- [`Call`](../source/ui-engine-engine-call.md) Call runs one engine method and waits for its result.
- [`Cancel`](../source/ui-engine-engine-cancel.md) Cancel stops the running call.
- [`Close`](../source/ui-engine-engine-close.md) Close ends the engine and, with it, the model server.
- [`send`](../source/ui-engine-engine-send.md) 

[ui/internal/engine/engine.go on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go)
