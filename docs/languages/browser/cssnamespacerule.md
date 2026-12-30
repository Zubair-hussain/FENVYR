# CSSNamespaceRule

The **`CSSNamespaceRule`** interface describes an object representing a single CSS `@namespace` [at-rule](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules).

## Instance properties

_Inherits properties from its ancestor `CSSRule`._

- `CSSNamespaceRule.namespaceURI` (read-only)
  - : Returns a string containing the text of the URI of the given namespace.
- `CSSNamespaceRule.prefix` (read-only)
  - : Returns a string with the name of the prefix associated to this namespace. If there is no such prefix, returns an empty string.

## Instance methods

_Inherits methods from its ancestor `CSSRule`._

## Examples

The stylesheet includes a namespace as the only rule. Therefore the first `CSSRule` returned will be a `CSSNamespaceRule`.

```css
@namespace url("http://www.w3.org/1999/xhtml");
```

```js
const myRules = document.styleSheets[0].cssRules;
console.log(myRules[0]); // A CSSNamespaceRule
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSNamespaceRule. Licence: CC BY-SA 2.5, code examples CC0.
