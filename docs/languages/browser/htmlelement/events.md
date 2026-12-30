# HTMLElement: Events

Listen to these events using `addEventListener()` or by assigning an event listener to the `oneventname` property of this interface.

_Also, inherits events from its parent, `Element`._

- `change`
  - : Fired when the `value` of an `<input>`, `<select>`, or `<textarea>` element has been changed and committed by the user. Unlike the `input` event, the `change` event is not necessarily fired for each alteration to an element's `value`.
- `command`
  - : Fires on an element that is controlled via a `button` with valid `commandForElement` and `command` values, whenever the button is interacted with (e.g., it is clicked).
- `error`
  - : Fired when a resource failed to load, or can't be used.
- `load`
  - : Fires for elements containing a resource when the resource has successfully loaded.

### Drag & drop events

- `drag`
  - : This event is fired repeatedly when an element or text selection is being dragged. The firing frequency depends on the browser, operating system, and pointer movement; do not rely on a fixed interval.
- `dragend`
  - : This event is fired when a drag operation is being ended (by releasing a mouse button or hitting the escape key).
- `dragenter`
  - : This event is fired when a dragged element or text selection enters a valid drop target.
- `dragleave`
  - : This event is fired when a dragged element or text selection leaves a valid drop target.
- `dragover`
  - : This event is fired repeatedly while an element or text selection is being dragged over a potential drop target. The firing frequency depends on the browser, operating system, and pointer movement; do not rely on a fixed interval.
- `dragstart`
  - : This event is fired when the user starts dragging an element or text selection.
- `drop`
  - : This event is fired when an element or text selection is dropped on a valid drop target.

### Interest invoker events

- `interest` (experimental) (not standard)
  - : Fired on the target element of an [interest invoker](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API/Using_interest_invokers) when interest is shown, allowing code to be run in response.
- `loseinterest` (experimental) (not standard)
  - : Fired on the target element of an interest invoker when interest is lost, allowing code to be run in response.

### Toggle events

- `beforetoggle`
  - : Fired when the element is a [popover](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API) or `<dialog>`, before it is hidden or shown.
- `toggle`
  - : Fired when the element is a [popover](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API), `<dialog>`, or `<details>` element, just after it is hidden or shown.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLElement. Licence: CC BY-SA 2.5, code examples CC0.
