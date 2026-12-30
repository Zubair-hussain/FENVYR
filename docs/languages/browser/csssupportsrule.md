# CSSSupportsRule

The **`CSSSupportsRule`** interface represents a single CSS `@supports` [at-rule](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules).

## Instance properties

_Inherits properties from its ancestors `CSSConditionRule`, `CSSGroupingRule`, and `CSSRule`._

## Instance methods

_Inherits methods from its ancestors `CSSConditionRule`, `CSSGroupingRule`, and `CSSRule`._

## Examples

The CSS includes a CSS feature query using the `@supports` [at-rule](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules), containing one style rule. This will be the first CSSRule returned by `document.styleSheets[0].cssRules`.
`myRules[0]` therefore returns a `CSSSupportsRule` object.

```css
@supports (display: grid) {
  body {
    color: blue;
  }
}
```

```js
let myRules = document.styleSheets[0].cssRules;
console.log(myRules[0]); // a CSSSupportsRule representing the feature query.
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSSupportsRule. Licence: CC BY-SA 2.5, code examples CC0.
