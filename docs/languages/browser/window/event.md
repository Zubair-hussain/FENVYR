# Window: event property

The read-only `Window` property **`event`** returns the `Event` which is currently being handled by the site's code. Outside the context of an event handler, the value is always `undefined`.

You _should_ avoid using this property in new code, and should instead use the `Event` passed into the event handler function. This property is not universally supported and even when supported introduces potential fragility to your code.

> [!NOTE]
> This property can be fragile, in that there may be situations in which the returned `Event` is not the expected value. In addition, `Window.event` is not accurate for events dispatched within shadow trees.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/event. Licence: CC BY-SA 2.5, code examples CC0.
