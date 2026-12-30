# CSSPositionTryRule

The **`CSSPositionTryRule`** interface describes an object representing a `@position-try` [at-rule](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules).

## Instance properties

_Inherits properties from its ancestor `CSSRule`._

- `CSSPositionTryRule.name` (read-only)
  - : Represents the name of the position try option specified by the `@position-try` at-rule's `dashed-ident`.
- `CSSPositionTryRule.style` (read-only)
  - : A `CSSPositionTryDescriptors` object that represents the declarations set in the body of the `@position-try` at-rule.

## Instance methods

_No specific methods; inherits methods from its ancestor `CSSRule`._

## Examples

The CSS includes a `@position-try` at-rule with a name of `--custom-left` and three descriptors.

```css
@position-try --custom-left {
  position-area: left;
  width: 20%;
  max-width: 200px;
  margin-right: 10px;
}
```

```js
const myRules = document.styleSheets[0].cssRules;
const tryOption = myRules[0]; // a CSSPositionTryRule
console.log(tryOption); // "[object CSSPositionTryRule]"
console.log(tryOption.name); // "--custom-left"
console.log(tryOption.style); // "[object CSSPositionTryDescriptors]"
console.log(tryOption.style.maxWidth); // "200px"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSPositionTryRule. Licence: CC BY-SA 2.5, code examples CC0.
