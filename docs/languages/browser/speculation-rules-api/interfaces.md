# Speculation Rules API: Interfaces

The Speculation Rules API does not define any interfaces of its own.

### Extensions to other interfaces

- `Document.prerendering` (experimental)
  - : A boolean property that returns `true` if the document is currently in the process of prerendering.
- `prerenderingchange` event (experimental)
  - : Fired on a prerendered document when it is activated (i.e., the user views the page).
- `PerformanceNavigationTiming.activationStart` (experimental)
  - : A number representing the time between when a document starts prerendering and when it is activated.
- `PerformanceResourceTiming.deliveryType` `"navigational-prefetch"` value (experimental)
  - : Signals that the type of a performance entry is a prefetch.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Speculation_Rules_API. Licence: CC BY-SA 2.5, code examples CC0.
