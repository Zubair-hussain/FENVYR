# ui/internal/webapp/webapp.go: source of Fenvyr

[Documentation](../README.md) · Source files

Package webapp serves the app window: a page on this computer only.

## Functions

- [`New`](../source/ui-webapp-webapp-new.md) 
- [`now`](../source/ui-webapp-webapp-now.md) 
- [`Root`](../source/ui-webapp-webapp-root.md) Root is the folder of the project that is open.
- [`Close`](../source/ui-webapp-webapp-close.md) Close ends the engine that is running.
- [`open`](../source/ui-webapp-webapp-open.md) 
- [`allowed`](../source/ui-webapp-webapp-allowed.md) 
- [`fail`](../source/ui-webapp-webapp-fail.md) 
- [`send`](../source/ui-webapp-webapp-send.md) 
- [`Handler`](../source/ui-webapp-webapp-handler.md) Handler checks every request twice. Its one-time code (see sign.go) stops other programs and web pages from using the…
- [`readIn`](../source/ui-webapp-webapp-readin.md) 
- [`Serve`](../source/ui-webapp-webapp-serve.md) Serve runs until ctx ends, or returns update.ErrRestart after an update. ready receives the address to open. After an…
- [`Error`](../source/ui-webapp-webapp-error.md) 
- [`Is`](../source/ui-webapp-webapp-is.md) Is makes errors.Is(err, update.ErrRestart) true.

[ui/internal/webapp/webapp.go on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
