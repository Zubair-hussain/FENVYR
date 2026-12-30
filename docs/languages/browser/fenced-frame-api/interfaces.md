# Fenced Frame API: Interfaces

- `FencedFrameConfig`
  - : Represents the navigation of a `<fencedframe>`, i.e., what content will be displayed in it. A `FencedFrameConfig` is returned from a source such as the [Protected Audience API](https://privacysandbox.google.com/private-advertising/protected-audience) and set as the value of `HTMLFencedFrameElement.config`.
- `Fence`
  - : Contains several functions relevant to fenced frame functionality. Available only to documents embedded inside a `<fencedframe>`.
- `HTMLFencedFrameElement`
  - : Represents a `<fencedframe>` element in JavaScript and provides properties to configure it.

### Extensions to other interfaces

- `Navigator.deprecatedReplaceInURN()`
  - : Substitutes specified strings inside the mapped URL corresponding to a given opaque URN or `FencedFrameConfig`'s internal `url` property.
- `Window.fence`
  - : Returns a `Fence` object instance for the current document context. Available only to documents embedded inside a `<fencedframe>`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Fenced_frame_API. Licence: CC BY-SA 2.5, code examples CC0.
