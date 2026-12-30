# HTMLFormElement: Instance methods

_This interface also inherits methods from its parent, `HTMLElement`._

- `checkValidity()`
  - : Returns `true` if the element's child controls are subject to [constraint validation](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Constraint_validation) and satisfy those constraints; returns `false` if some controls do not satisfy their constraints. Fires an event named `invalid` at any control that does not satisfy its constraints; such controls are considered invalid if the event is not canceled. It is up to the programmer to decide how to respond to `false`.
- `reportValidity()`
  - : Returns `true` if the element's child controls satisfy their [validation constraints](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Constraint_validation). When `false` is returned, cancelable `invalid` events are fired for each invalid child and validation problems are reported to the user.
- `requestSubmit()`
  - : Requests that the form be submitted using the specified submit button and its corresponding configuration.
- `reset()`
  - : Resets the form to its initial state.
- `submit()`
  - : Submits the form to the server.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement. Licence: CC BY-SA 2.5, code examples CC0.
