# Navigator: scheduling property

> This is experimental.

The **`scheduling`** read-only property of the `Navigator` interface returns a `Scheduling` object for the current document, which provides methods and properties to control scheduling tasks.

> [!WARNING]
> The `Scheduling` interface (which includes the `isInputPending()` method) has been superseded by the `Scheduler` interface, the features of which are better designed for addressing scheduling tasks. See [Don't use `isInputPending()`](https://web.dev/articles/optimize-long-tasks#isinputpending) for more details.

## Value

A `Scheduling` object.

## Example

See the `Scheduling.isInputPending()` page for a full example.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/scheduling. Licence: CC BY-SA 2.5, code examples CC0.
