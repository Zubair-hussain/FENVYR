# COEPViolationReport: Instance properties

- `body`
  - : The body of the report.
    This is an object with the following properties:
    - `type`
      - : A string representing the cause of the violation that triggered the report.
        This can have one of the following values:
        - `"corp"`
          - : A document with `Cross-Origin-Embedder-Policy` set to [`require-corp`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Cross-Origin-Embedder-Policy#require-corp) attempted to load a cross-origin sub-resource that does not explicitly allow itself to be embedded (by setting an appropriate `Cross-Origin-Resource-Policy`).
        - `"navigation"`
          - : An `<iframe>` in a document that has either COEP `require-corp` or `credentialless` directives loads a document that:
            - Has neither the COEP `require-corp` nor `credentialless` directive
            - Is cross-origin with the embedding document, and does not have a CORP header that allows embedding in the parent
        - `"worker initialization"`
          - : A dedicated worker created by a document with either the COEP `require-corp` or `credentialless` directives tries to load a worker script with neither of these set.

    - `blockedURL`
      - : A string containing the URL of the resource that was blocked from loading by an enforced COEP violation.
    - `destination` (not standard)
      - : A string indicating the _destination_ of the blocked resource.
        This can have one of the values of [`Request.destination`](https://developer.mozilla.org/en-US/docs/Web/API/Request/destination#value).
    - `disposition`
      - : A string indicating whether the violation was enforced or only reported.
        This can have one of the following values:
        - `"enforce"`
          - : The violation caused loading of the embedded resource to be blocked.
            This is set for violations of policies set with `Cross-Origin-Embedder-Policy`.
        - `"reporting"`
          - : The violation was reported without blocking the resource from loading.
            This is set for violations of policies set with `Cross-Origin-Embedder-Policy-Report-Only`.

- `type`
  - : The string `"coep"`, indicating that this is a COEP violation report.

- `url`
  - : A string representing the URL of the document that generated the report.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/COEPViolationReport. Licence: CC BY-SA 2.5, code examples CC0.
