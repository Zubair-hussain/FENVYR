# DeprecationReport: Instance properties

- `body`
  - : The body of the report.
    This is an object with the following properties:
    - `id` (experimental)
      - : A string representing the feature or API that is deprecated, for example `NavigatorGetUserMedia`.
        This can be used to group reports by deprecated feature.
    - `anticipatedRemoval` (experimental)
      - : A `Date` object (rendered as a string) representing the date when the feature is expected to be removed from the current browser.
        If the date is not known, this property will return `null`.
        This value can be used to prioritize warnings.
        If this property returns `null` because the date is unknown, then the deprecation should be considered low priority.
    - `message` (experimental)
      - : A string containing a human-readable description of the deprecation, including information such as what newer feature has superseded it, if any.
        This typically matches the message a browser will display in its DevTools console when a deprecated feature is used, if one is available.
    - `sourceFile` (experimental)
      - : A string containing the path to the source file where the deprecated feature was used, if known, or `null` otherwise.
    - `lineNumber` (experimental)
      - : A number representing the line in the source file in which the deprecated feature was used, if known, or `null` otherwise.
    - `columnNumber` (experimental)
      - : A number representing the character position in the line of the source file in which the deprecated feature was first used, if known, or `null` otherwise.

- `type`
  - : The string `"deprecation"` indicating that this is a deprecation report.
- `url`
  - : A string representing the URL of the document that generated the report.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DeprecationReport. Licence: CC BY-SA 2.5, code examples CC0.
