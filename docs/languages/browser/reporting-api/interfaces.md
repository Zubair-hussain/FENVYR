# Reporting API: Interfaces

- `CrashReportContext`
  - : Provides methods enabling arbitrary data to be recorded for the current top-level browsing context, which is then added to a `CrashReport` and sent to a reporting endpoint when a browser crash occurs.
- `ReportingObserver`
  - : An object that can be used to collect and access reports as they are generated.

### Related interfaces

- `SecurityPolicyViolationEvent`
  - : Represents the event object of a `securitypolicyviolation` event fired on an element, document, or worker when its CSP is violated.
    This is defined as part of the HTTP [Content Security Policy (CSP)](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP) specifications.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Reporting_API. Licence: CC BY-SA 2.5, code examples CC0.
