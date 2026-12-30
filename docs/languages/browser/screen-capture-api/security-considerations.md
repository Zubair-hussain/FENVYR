# Screen Capture API: Security considerations

Websites that support [Permissions Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) (either using the HTTP `Permissions-Policy` header or the `<iframe>` attribute [`allow`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/iframe#allow)) can specify a desire to use the Screen Capture API using the directive `display-capture`:

```html
<iframe allow="display-capture" src="/some-other-document.html">…</iframe>
```

A site can also specify a desire to use the [Captured Surface Control API](https://developer.mozilla.org/en-US/docs/Web/API/Screen_Capture_API/Captured_Surface_Control) via the `captured-surface-control` directive. Specifically, the `forwardWheel()`, `increaseZoomLevel()`, `decreaseZoomLevel()`, and `resetZoomLevel()` methods are controlled by this directive.

The default allowlist for both directives is `self`, which permits any content within the same origin use Screen Capture.

These methods are considered _powerful features_, which means that even if permission is allowed via a `Permissions-Policy`, the user will still be prompted for permission to use them. The [Permissions API](https://developer.mozilla.org/en-US/docs/Web/API/Permissions_API) can be used to query the aggregate permission (from both the website and the user) for using the listed features.

In addition, the specification requires that a user has recently interacted with the page to use these features — this means that [transient activation](https://developer.mozilla.org/en-US/docs/Glossary/Transient_activation) is required. See the individual method pages for more details.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Screen_Capture_API. Licence: CC BY-SA 2.5, code examples CC0.
