# Page Visibility API: Extensions to other interfaces

### Instance properties

The Page Visibility API adds the following properties to the `Document` interface:

- `Document.hidden` (read-only)
  - : Returns `true` if the page is in a state considered to be hidden to the user, and `false` otherwise.
- `Document.visibilityState` (read-only)
  - : A string indicating the document's current visibility state. Possible values are:
    - `visible`
      - : The page content may be at least partially visible. In practice this means that the page is the foreground tab of a non-minimized window.
    - `hidden`
      - : The page's content is not visible to the user, either due to the document's tab being in the background or part of a window that is minimized, or because the device's screen is off.

### Events

The Page Visibility API adds the following events to the `Document` interface:

- `visibilitychange`
  - : Fired when the content of a tab has become visible or has been hidden.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Page_Visibility_API. Licence: CC BY-SA 2.5, code examples CC0.
