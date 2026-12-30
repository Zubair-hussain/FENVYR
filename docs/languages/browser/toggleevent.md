# ToggleEvent

The **`ToggleEvent`** interface represents an event that fires when a popover element is toggled between being shown and hidden.

This is the event object for the `beforetoggle` and `toggle` events, which fire on elements as follows:

- The `beforetoggle` event fires before [popover](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API) or `<dialog>` elements are shown or hidden.
- The `toggle` event fires after popover, `<dialog>`, or `<details>` elements are shown or hidden.

## Constructor

- `ToggleEvent()`
  - : Creates a `ToggleEvent` object.

## Instance properties

_This interface inherits properties from its parent, `Event`._

- `ToggleEvent.newState` (read-only)
  - : A string (either `"open"` or `"closed"`), representing the state the element is transitioning to.
- `ToggleEvent.oldState` (read-only)
  - : A string (either `"open"` or `"closed"`), representing the state the element is transitioning from.
- `ToggleEvent.source` (read-only)
  - : An `Element` object instance representing the HTML control that initiated the toggle.

## Examples

### Basic example

```js
const popover = document.getElementById("mypopover");

// …

popover.addEventListener("beforetoggle", (event) => {
  if (event.newState === "open") {
    console.log("Popover is being shown");
  } else {
    console.log("Popover is being hidden");
  }
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ToggleEvent. Licence: CC BY-SA 2.5, code examples CC0.
