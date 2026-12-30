# CSSStyleSheet: Instance properties

_Inherits properties from its parent, `StyleSheet`._

- `CSSStyleSheet.cssRules` (read-only)
  - : Returns a live `CSSRuleList` which maintains an up-to-date list of the `CSSRule` objects that comprise the stylesheet.

    > [!NOTE]
    > In some browsers, if a stylesheet is loaded from a different domain, accessing `cssRules` results in a `SecurityError`.

- `CSSStyleSheet.ownerRule` (read-only)
  - : If this stylesheet is imported into the document using an `@import` rule, the `ownerRule` property returns the corresponding `CSSImportRule`; otherwise, this property's value is `null`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSStyleSheet. Licence: CC BY-SA 2.5, code examples CC0.
