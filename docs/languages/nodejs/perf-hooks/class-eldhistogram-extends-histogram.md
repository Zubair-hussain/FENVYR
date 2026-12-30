# Performance measurement APIs: Class: ELDHistogram extends Histogram

A `Histogram` that records event loop delay, returned by
[`perf_hooks.monitorEventLoopDelay()`][].

### `histogram.disable()`

* Returns: {boolean}

Disables event loop delay sampling. Returns `true` if sampling was
stopped, `false` if it was already stopped.

### `histogram.enable()`

* Returns: {boolean}

Enables event loop delay sampling. Returns `true` if sampling was
started, `false` if it was already started.

### `histogram[Symbol.dispose]()`

Disables event loop delay sampling when the histogram is disposed.

```js
const { monitorEventLoopDelay } = require('node:perf_hooks');
{
  using hist = monitorEventLoopDelay({ resolution: 20 });
  hist.enable();
  // The histogram will be disabled when the block is exited.
}
```

### Cloning an `ELDHistogram`

{ELDHistogram} instances can be cloned via {MessagePort}. On the receiving end,
the histogram is cloned as a plain {Histogram} object that does not implement
the `enable()` and `disable()` methods.

---
Source: Node.js documentation, https://nodejs.org/api/perf_hooks.html. Licence: MIT.
