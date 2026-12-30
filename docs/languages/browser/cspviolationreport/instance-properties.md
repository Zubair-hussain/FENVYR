# CSPViolationReport: Instance properties

- `body`
  - : The body of the report.
    This is an object with the following properties:
    - `blockedURL`
      - : A string representing either the type or the URL of the resource that was blocked because it violates the CSP.
    - `columnNumber`
      - : The character position in the line of the script at which the violation occurred.
    - `disposition`
      - : A string indicating whether the violation was enforced or only reported.
        This can have the value `"enforce"` for violations of policies set with `Content-Security-Policy`, or `"reporting"` for policies set with `Content-Security-Policy-Report-Only`.
    - `documentURL`
      - : A string representing the URL of the document or worker in which the violation was found.
    - `effectiveDirective`
      - : A string representing the directive whose enforcement uncovered the violation.
    - `lineNumber`
      - : The line number in the script at which the violation occurred.
    - `originalPolicy`
      - : A string containing the policy whose enforcement uncovered the violation.
    - `referrer`
      - : A string representing the URL for the referrer of the resources whose policy was violated, or `null`.
    - `sample`
      - : A string representing a sample of the resource that caused the violation, usually the first 40 characters.
        This will only be populated if the resource is an inline script, event handler, or style — external resources causing a violation will not generate a sample.
    - `sourceFile`
      - : If the violation occurred as a result of a script, this will be the URL of the script; otherwise, it will be `null`.
        Both `columnNumber` and `lineNumber` should have non-null values if this property is not `null`.
    - `statusCode`
      - : A number representing the HTTP status code of the document or worker in which the violation occurred.

- `type`
  - : The string `"csp-violation"`, indicating that this is a CSP violation report.
- `url`
  - : A string representing the URL of the document that generated the report.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSPViolationReport. Licence: CC BY-SA 2.5, code examples CC0.
