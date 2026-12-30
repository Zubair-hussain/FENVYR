# Reporting API: Dictionaries

- `COEPViolationReport`
  - : Contains details of a `Cross-Origin-Embedder-Policy` (COEP) violation.
- `CrashReport`
  - : Contains details of a browser crash.
- `CSPViolationReport`
  - : Contains details of a CSP violation.
    This is defined as part of the HTTP [Content Security Policy (CSP)](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP) specifications.
- `DeprecationReport`
  - : Contains details of deprecated web platform features that a website is using.
- `InterventionReport`
  - : Contains details of an intervention report, which is generated when a request made by the website has been denied by the browser; e.g., for security reasons.
- `IntegrityViolationReport`
  - : Contains information about a resource that was blocked because it did not meet the Subresource Integrity guarantees required by its `Integrity-Policy`, or that would be blocked for report-only policies set using `Integrity-Policy-Report-Only`.
    This is defined as part of the [Subresource Integrity](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Subresource_Integrity) specification.
- `PermissionsPolicyViolationReport`
  - : Contains details of a `Permissions-Policy` violation.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Reporting_API. Licence: CC BY-SA 2.5, code examples CC0.
