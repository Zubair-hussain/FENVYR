# RequestInit

The **`RequestInit`** dictionary of the [Fetch API](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API) represents the set of options that can be used to configure a [fetch request](https://developer.mozilla.org/en-US/docs/Web/API/Window/fetch).

You can pass a `RequestInit` object into the `Request()` constructor, or directly into the [`fetch()`](https://developer.mozilla.org/en-US/docs/Web/API/Window/fetch) function call.

You can also construct a `Request` with a `RequestInit`, and pass the `Request` to a `fetch()` call along with another `RequestInit`. If you do this, and the same option is set in both places, then the value passed directly into `fetch()` is used.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RequestInit. Licence: CC BY-SA 2.5, code examples CC0.
