# Scheduling

> This is experimental.

The **`Scheduling`** object provides methods and properties to control scheduling tasks within the current document.

> [!WARNING]
> The `Scheduling` interface has been superseded by the `Scheduler` interface, the features of which are better designed for addressing scheduling tasks. See [Don't use `isInputPending()`](https://web.dev/articles/optimize-long-tasks#isinputpending) for more details.

## Instance methods

- `isInputPending()` (experimental)
  - : Returns a boolean that indicates whether there are pending input events in the event queue, meaning that the user is attempting to interact with the page.

## Example

See the `Scheduling.isInputPending()` page for a full example.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Scheduling. Licence: CC BY-SA 2.5, code examples CC0.
