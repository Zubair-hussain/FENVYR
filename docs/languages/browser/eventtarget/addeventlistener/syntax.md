# EventTarget: addEventListener() method: Syntax

```js
addEventListener(type, listener)
addEventListener(type, listener, options)
addEventListener(type, listener, useCapture)
```

### Parameters

- `type`
  - : A case-sensitive string representing the [event type](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events) to listen for.
- `listener`
  - : The object that receives a notification (an object that implements the
    `Event` interface) when an event of the specified type occurs. This must
    be `null`, an object with a `handleEvent()` method, or a JavaScript
    [function](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Functions). See
    [The event listener callback](#the_event_listener_callback) for details on the callback itself.
- `options` (optional)
  - : An object that specifies characteristics about the event listener. The available
    options are:
    - `capture` (optional)
      - : A boolean value indicating that events of this type will be dispatched
        to the registered `listener` before being dispatched to any
        `EventTarget` beneath it in the DOM tree. If not specified, defaults to `false`.
    - `once` (optional)
      - : A boolean value indicating that the `listener`
        should be invoked at most once after being added. If `true`, the
        `listener` would be automatically removed when invoked. If not specified, defaults to `false`.
    - `passive` (optional)
      - : A boolean value that, if `true`, indicates that the function specified by `listener` will never call `preventDefault()`. If a passive listener calls `preventDefault()`, nothing will happen and a console warning may be generated.

        If this option is not specified, it defaults to `false` — except that it defaults to `true` for `wheel`, `mousewheel`, `touchstart`, and `touchmove` events on `Window`, `Document`, `Document.documentElement`, and `Document.body`. See [Using passive listeners](#using_passive_listeners) to learn more.

    - `signal` (optional)
      - : An `AbortSignal`. The listener will be removed when the `abort()` method of the `AbortController` which owns the `AbortSignal` is called. If not specified, no `AbortSignal` is associated with the listener.

- `useCapture` (optional)
  - : A boolean value indicating whether events of this type will be dispatched to
    the registered `listener` _before_ being dispatched to
    any `EventTarget` beneath it in the DOM tree. Events that are bubbling
    upward through the tree will not trigger a listener designated to use capture. Event
    bubbling and capturing are two ways of propagating events that occur in an element
    that is nested within another element, when both elements have registered a handle for
    that event. The event propagation mode determines the order in which elements receive
    the event. See [the DOM spec](https://dom.spec.whatwg.org/#introduction-to-dom-events) and [JavaScript Event order](https://www.quirksmode.org/js/events_order.html#link4) for a detailed explanation.
    If not specified, `useCapture` defaults to `false`.

    > [!NOTE]
    > For event listeners attached to the event target, the event is in the target phase, rather than the capturing and bubbling phases.
    > Event listeners in the _capturing_ phase are called before event listeners in the target and bubbling phases.

- `wantsUntrusted` (optional) (not standard)
  - : A Firefox (Gecko)-specific parameter. If `true`, the listener receives
    synthetic events dispatched by web content (the default is `false` for
    browser chrome and `true` for regular web pages). This
    parameter is useful for code found in add-ons, as well as the browser itself.

### Return value

None (`undefined`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/EventTarget/addEventListener. Licence: CC BY-SA 2.5, code examples CC0.
