# Attribution Reporting API: Interfaces

The Attribution Reporting API doesn't define any distinct interfaces of its own.

### Extensions to other interfaces

- `HTMLAnchorElement.attributionSrc`, `HTMLImageElement.attributionSrc`, `HTMLScriptElement.attributionSrc`
  - : The `attributionSrc` property allows you to get and set the `attributionsrc` attribute on `<a>`, `<img>`, and `<script>` elements programmatically. It reflects the value of that attribute.
- `fetch()` and the `Request()` constructor, the `attributionReporting` option
  - : When generating a request via `fetch()`, this indicates that you want the response to be able to register an attribution source or trigger.
- `XMLHttpRequest.setAttributionReporting()`
  - : When generating a request via `XMLHttpRequest`, this indicates that you want the response to be able to register an attribution source or trigger.
- `Window.open()`, the `attributionsrc` feature keyword
  - : Causes completion of the registration of an attribution source _and_ triggers the browser to store the associated source data (as provided in the `Attribution-Reporting-Register-Source` response header) when the `open()` method completes. Note that `Window.open()` calls cannot be used to register attribution triggers.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Attribution_Reporting_API. Licence: CC BY-SA 2.5, code examples CC0.
