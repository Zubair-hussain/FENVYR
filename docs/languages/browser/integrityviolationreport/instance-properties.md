# IntegrityViolationReport: Instance properties

- `body`
  - : The body of the report.
    This is an object with the following properties:
    - `blockedURL`
      - : A string representing the URL of the resource blocked by an enforced integrity policy (or just reported for a [`reportOnly`](#reportonly) policy).
    - `documentURL`
      - : A string representing the URL of the document that is attempting to load the resource.
    - `destination`
      - : A string indicating the [`Request.destination`](https://developer.mozilla.org/en-US/docs/Web/API/Request/destination) of the resource that was blocked.
        This can currently only be `"script"`.
    - `reportOnly`
      - : A boolean: `false` if the policy was enforced, and `true` if the violation was only reported.
        The values indicate that the policy was set with `Integrity-Policy` and `Integrity-Policy-Report-Only`, respectively.

- `type`
  - : The string `"integrity-violation"` indicating that this is an integrity violation report.
- `url`
  - : A string representing the URL of the document that generated the report.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/IntegrityViolationReport. Licence: CC BY-SA 2.5, code examples CC0.
