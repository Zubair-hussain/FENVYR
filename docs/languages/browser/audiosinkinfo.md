# AudioSinkInfo

> This is experimental.

The **`AudioSinkInfo`** interface of the `Web Audio API` represents information describing an `AudioContext`'s sink ID, retrieved via `AudioContext.sinkId`.

## Instance properties

- `type` (read-only) (experimental)
  - : Returns the type of the audio output device.

## Examples

If a new `AudioContext` is created with a `sinkId` value of `{ type: 'none' }`, calling `AudioContext.sinkId` later in the code will return an `AudioSinkInfo` object containing `type: 'none'`. This is currently the only value available.

```js
audioCtx = new window.AudioContext({
  sinkId: { type: "none" },
});

// …

audioCtx.sinkId;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AudioSinkInfo. Licence: CC BY-SA 2.5, code examples CC0.
