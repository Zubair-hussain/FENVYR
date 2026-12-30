# InterventionReport: Instance properties

- `body`
  - : The body of the report.
    This is an object with the following properties:
    - `columnNumber` (experimental)
      - : A string representing the character position in the source file line in which the intervention occurred, if known, or `null` otherwise.

    - `id` (experimental)
      - : A string representing the intervention that generated the report.
        This can be used to group reports.

    - `lineNumber` (experimental)
      - : A string representing the line in the source file where the intervention occurred, if known, or `null` otherwise.

    - `message` (experimental)
      - : A string containing a human-readable description of the intervention, including information such how the intervention could be avoided.
        This typically matches the message a browser will display in its DevTools console when an intervention is imposed, if one is available.

    - `sourceFile` (experimental)
      - : A string containing the path to the source file which first used the indicated API (and which caused the intervention), if known, or `null` otherwise.

- `type`
  - : The string `"intervention"` indicating that this is an intervention report.

- `url`
  - : A string representing the URL of the document that generated the report.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/InterventionReport. Licence: CC BY-SA 2.5, code examples CC0.
