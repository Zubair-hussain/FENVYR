# Reporting API: Related HTTP Headers

These HTTP response headers define the endpoints where reports are sent.

- `Reporting-Endpoints`
  - : Sets the name and URL of reporting endpoints.
    These endpoints can be used in the `report-to` directive, which may be used with a number of HTTP headers including `Content-Security-Policy` or `Content-Security-Policy-Report-Only`.
- `Report-To` (deprecated)
  - : No longer part of the Reporting API but still supported by some browsers. This sets the name and URL of reporting endpoint groups, which may be used with a number of HTTP headers especially for [Network Error Logging](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Network_Error_Logging) that has not yet been updated to support `Reporting-Endpoints`. Other Reporting API reports should use `Reporting-Endpoints` instead for better future support.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Reporting_API. Licence: CC BY-SA 2.5, code examples CC0.
