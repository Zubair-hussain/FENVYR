# Global objects: Class: AbortSignal

* Extends: {EventTarget}

The `AbortSignal` is used to notify observers when the
`abortController.abort()` method is called.

### Static method: `AbortSignal.abort([reason])`

* `reason` {any}
* Returns: {AbortSignal}

Returns a new already aborted `AbortSignal`.

### Static method: `AbortSignal.timeout(delay)`

* `delay` {number} The number of milliseconds to wait before triggering
  the AbortSignal.

Returns a new `AbortSignal` which will be aborted in `delay` milliseconds.

### Static method: `AbortSignal.any(signals)`

* `signals` {Iterable} An iterable of {AbortSignal}s from which to compose a new
  {AbortSignal}.

Returns a new `AbortSignal` which will be aborted if any of the provided
signals are aborted. Its [`abortSignal.reason`][] will be set to whichever
one of the `signals` caused it to be aborted.

`signals` can also contain objects that are not `AbortSignal`s but implement
its `aborted` and `reason` properties and its `addEventListener()` and
`removeEventListener()` methods, such as `AbortSignal` polyfills. These are
followed by adding an `'abort'` event listener, which is removed once the
returned signal is aborted or garbage collected.

### Event: `'abort'`

The `'abort'` event is emitted when the `abortController.abort()` method
is called. The callback is invoked with a single object argument with a
single `type` property set to `'abort'`:

```js
const ac = new AbortController();

// Use either the onabort property...
ac.signal.onabort = () => console.log('aborted!');

// Or the EventTarget API...
ac.signal.addEventListener('abort', (event) => {
  console.log(event.type);  // Prints 'abort'
}, { once: true });

ac.abort();
```

The `AbortController` with which the `AbortSignal` is associated will only
ever trigger the `'abort'` event once. We recommended that code check
that the `abortSignal.aborted` attribute is `false` before adding an `'abort'`
event listener.

Any event listeners attached to the `AbortSignal` should use the
`{ once: true }` option (or, if using the `EventEmitter` APIs to attach a
listener, use the `once()` method) to ensure that the event listener is
removed as soon as the `'abort'` event is handled. Failure to do so may
result in memory leaks.

### `abortSignal.aborted`

* Type: {boolean}

True after the `AbortController` has been aborted.

### `abortSignal.onabort`

* Type: {Function}

An optional callback function that may be set by user code to be notified
when the `abortController.abort()` function has been called.

### `abortSignal.reason`

* Type: {any}

An optional reason specified when the `AbortSignal` was triggered.

```js
const ac = new AbortController();
ac.abort(new Error('boom!'));
console.log(ac.signal.reason);  // Error: boom!
```

### `abortSignal.throwIfAborted()`

If `abortSignal.aborted` is `true`, throws `abortSignal.reason`.

---
Source: Node.js documentation, https://nodejs.org/api/globals.html. Licence: MIT.
