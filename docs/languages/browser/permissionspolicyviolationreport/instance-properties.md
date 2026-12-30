# PermissionsPolicyViolationReport: Instance properties

- `body`
  - : The body of the report.
    This is an object with the following properties:
    - `columnNumber`
      - : The character position in the line of the script at which the violation occurred, or `null` if not known.
    - `disposition`
      - : A string indicating whether the policy that was violated was enforced or only reported.
        This can have the value `"enforce"` for violations of policies set with `Permissions-Policy`, and `report` for violations set with `Permissions-Policy-Report-Only`.
    - `featureId`
      - : A string representing the [Permissions Policy directive](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Permissions-Policy#directives) that was violated (for example, `"geolocation"`).
    - `lineNumber`
      - : The line number in the script at which the violation occurred, or `null` if not known.
    - `message`
      - : A string containing a human-readable description of the violation.
    - `sourceFile`
      - : A string representing the URL of the script in which the violation occurred, or `null` if not known.
        Both `columnNumber` and `lineNumber` should have non-null values if this property is not `null`.

- `type`
  - : The string `"permissions-policy-violation"`, indicating that this is a Permissions Policy violation report.
- `url`
  - : A string representing the URL of the document that generated the report.

> [!NOTE]
> Chrome's server-side serialization uses `policyId` rather than `featureId` for the feature name in the body of a server report.
> For cross-browser compatibility, developers will need to process both fields in reporting endpoints.
> The report returned by a [`ReportingObserver`](https://developer.mozilla.org/en-US/docs/Web/API/ReportingObserver) follows the specification.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PermissionsPolicyViolationReport. Licence: CC BY-SA 2.5, code examples CC0.
