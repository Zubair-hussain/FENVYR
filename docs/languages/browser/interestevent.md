# InterestEvent

> This is experimental.
> This is not standard.

The **`InterestEvent`** interface represents an event that fires when interest is shown or lost on an [interest invoker](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API/Using_interest_invokers).

This is the event object for the `interest` and `loseinterest` events, which fire on the target element when interest is shown or lost, respectively.

## Constructor

- `InterestEvent()` (experimental) (not standard)
  - : Creates an `InterestEvent` object.

## Instance properties

_This interface inherits properties from its parent, `Event`._

- `InterestEvent.source` (read-only) (experimental) (not standard)
  - : An `Element` object instance that represents the interest invoker element on which interest was shown or lost to fire the event.

## Examples

See the [Using interest invokers](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API/Using_interest_invokers) guide and the `interest` event reference page for examples.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/InterestEvent. Licence: CC BY-SA 2.5, code examples CC0.
