# CSSPropertyRule

The **`CSSPropertyRule`** interface of the [CSS Properties and Values API](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Properties_and_Values_API) represents a single CSS `@property` rule.

## Instance properties

_Inherits properties from its ancestor `CSSRule`._

- `CSSPropertyRule.inherits` (read-only)
  - : Returns the inherit flag of the custom property.
- `CSSPropertyRule.initialValue` (read-only)
  - : Returns the initial value of the custom property.
- `CSSPropertyRule.name` (read-only)
  - : Returns the name of the custom property.
- `CSSPropertyRule.syntax` (read-only)
  - : Returns the literal syntax of the custom property.

## Instance methods

_No specific methods; inherits methods from its ancestor `CSSRule`._

## Examples

This stylesheet contains a single `@property` rule. The first `CSSRule` returned will be a `CSSPropertyRule` with the properties and values as defined by the rule in CSS.

```css
@property --property-name {
  syntax: "<color>";
  inherits: false;
  initial-value: #c0ffee;
}
```

```js
const myRules = document.styleSheets[0].cssRules;
console.log(myRules[0]); // A CSSPropertyRule
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSPropertyRule. Licence: CC BY-SA 2.5, code examples CC0.
