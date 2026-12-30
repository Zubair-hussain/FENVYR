# Attribution Reporting API: HTML elements

- `<a>`, `<img>`, and `<script>` — the `attributionsrc` attribute
  - : Specifies that you want the browser to send an `Attribution-Reporting-Eligible` header along with the associated resource request. On the server-side this header is used to trigger sending an `Attribution-Reporting-Register-Source` or `Attribution-Reporting-Register-Trigger` header in the response. When registering an attribution source, this is required; when registering an attribution trigger it is only required if you want to specify a separate registration server to the resource the `src` attribute is pointing at. Note that `<a>` elements cannot be used to register attribution triggers.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Attribution_Reporting_API. Licence: CC BY-SA 2.5, code examples CC0.
