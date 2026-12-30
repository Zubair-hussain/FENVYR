# Attribution Reporting API: HTTP headers

- `Attribution-Reporting-Eligible`
  - : HTTP request that indicates that the corresponding response is eligible to register an attribution source or trigger.
- `Attribution-Reporting-Register-Source`
  - : HTTP response that registers a page feature as an attribution source. This is included as part of a response to a request that included an `Attribution-Reporting-Eligible` header.
- `Attribution-Reporting-Register-Trigger`
  - : HTTP response that registers a page feature as an attribution trigger. This is included as part of a response to a request that included an `Attribution-Reporting-Eligible` header.
- `Permissions-Policy` `attribution-reporting` directive
  - : Controls whether the current document is allowed to use attribution reporting.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Attribution_Reporting_API. Licence: CC BY-SA 2.5, code examples CC0.
