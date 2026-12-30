# BeforeUnloadEvent

The **`BeforeUnloadEvent`** interface represents the event object for the `beforeunload` event, which is fired when the current window, contained document, and associated resources are about to be unloaded.

See the `beforeunload` event reference for detailed guidance on using this event.

## Instance properties

_Inherits properties from its parent, `Event`._

- `returnValue` (deprecated)
  - : When set to a [truthy](https://developer.mozilla.org/en-US/docs/Glossary/Truthy) value, triggers a browser-controlled confirmation dialog asking users to confirm if they want to leave the page when they try to close or reload it. This is a legacy feature, and best practice is to trigger the dialog by invoking `event.preventDefault()`, while also setting `returnValue` to support legacy cases.

## Instance methods

_Inherits methods from its parent, `Event`._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/BeforeUnloadEvent. Licence: CC BY-SA 2.5, code examples CC0.
