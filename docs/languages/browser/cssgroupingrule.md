# CSSGroupingRule

The **`CSSGroupingRule`** interface of the [CSS Object Model](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Object_Model) represents any CSS [at-rule](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules) that contains other rules nested within it.

## Instance properties

_This interface also inherits properties from `CSSRule`._

- `CSSGroupingRule.cssRules` (read-only)
  - : Returns a `CSSRuleList` of the CSS rules in the media rule.

## Instance methods

_This interface also inherits methods from `CSSRule`._

- `CSSGroupingRule.deleteRule`
  - : Deletes a rule from the style sheet.
- `CSSGroupingRule.insertRule`
  - : Inserts a new style rule into the current style sheet.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSGroupingRule. Licence: CC BY-SA 2.5, code examples CC0.
