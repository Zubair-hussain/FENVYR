# Window: requestAnimationFrame() method: Syntax

```js
requestAnimationFrame(callback)
```

### Parameters

- `callback`
  - : The function to call when it's time to update your animation for the next repaint. This callback function is passed a single argument:
    - `timestamp`
      - : A `DOMHighResTimeStamp` indicating the end time of the previous frame's rendering (based on the number of milliseconds since [time origin](https://developer.mozilla.org/en-US/docs/Web/API/Performance/timeOrigin)). The timestamp is a decimal number, in milliseconds, but with a minimal precision of 1 millisecond. For `Window` objects (not `Workers`), it is equal to `document.timeline.currentTime`. This timestamp is shared between all windows that run on the same agent (all same-origin windows and, more importantly, same-origin iframes) — which allows synchronizing animations across multiple `requestAnimationFrame` callbacks. The timestamp value is also similar to calling `performance.now()` at the start of the callback function, but it is never the same value.

        When multiple callbacks queued by `requestAnimationFrame()` begin to fire in a single frame, each receives the same timestamp even though time has passed during the computation of every previous callback's workload.

### Return value

An `unsigned long` integer value, the request ID, that uniquely identifies the entry
in the callback list. You should not make any assumptions about its value. You can pass this value to
`window.cancelAnimationFrame()` to cancel the refresh callback request.

> [!WARNING]
> The request ID is typically implemented as a per-window incrementing counter. Therefore, even when it starts counting at 1, it may overflow and end up reaching 0.
> While unlikely to cause issues for short-lived applications, you should avoid `0` as a sentinel value for invalid request identifier IDs and instead prefer unattainable values such as `null`.
> The spec doesn't specify the overflowing behavior, so browsers have divergent behaviors. When overflowing, the value would either wrap around to 0, to a negative value, or fail with an error.
> Unless overflow throws, request IDs are also not truly unique because there are only finitely many 32-bit integers for possibly infinitely many callbacks.
> Note, however, that it would take approximately 800 days to reach the issue when rendering at 60Hz with a single call to `requestAnimationFrame()` per frame.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/requestAnimationFrame. Licence: CC BY-SA 2.5, code examples CC0.
