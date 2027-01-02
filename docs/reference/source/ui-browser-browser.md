# ui/internal/browser/browser.go: source of Fenvyr

[Documentation](../README.md) · Source files

Package browser is Fenvyr&#x27;s own browser: Edge, Chrome or Chromium without a window, with a profile of its own, driven over the DevTools protocol.

## Functions

- [`Find`](../source/ui-browser-browser-find.md) Find returns a browser that is installed, or &quot;&quot;.
- [`Address`](../source/ui-browser-browser-address.md) Address turns what was typed into an address. Only web pages can be opened, so the page cannot be used to read files…
- [`start`](../source/ui-browser-browser-start.md) 
- [`call`](../source/ui-browser-browser-call.md) call sends one command and waits for its answer. Events are skipped.
- [`value`](../source/ui-browser-browser-value.md) 
- [`Do`](../source/ui-browser-browser-do.md) Do carries out one action and returns how the page looks then.
- [`size`](../source/ui-browser-browser-size.md) 
- [`move`](../source/ui-browser-browser-move.md) 
- [`view`](../source/ui-browser-browser-view.md) 
- [`Close`](../source/ui-browser-browser-close.md) Close ends the browser.
- [`stop`](../source/ui-browser-browser-stop.md) 

[ui/internal/browser/browser.go on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)
