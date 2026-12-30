# CSSMediaRule

The **`CSSMediaRule`** interface represents a single CSS `@media` rule.

## Instance properties

_Inherits properties from its ancestors `CSSConditionRule`, `CSSGroupingRule`, and `CSSRule`._

- `CSSMediaRule.media` (read-only)
  - : Returns a `MediaList` representing the intended destination medium for style information.

## Instance methods

_No specific methods; inherits methods from its ancestors `CSSConditionRule`, `CSSGroupingRule`, and `CSSRule`._

## Examples

The CSS below includes a media query with one style rule.
The MDN [live sample](https://developer.mozilla.org/en-US/docs/MDN/Writing_guidelines/Page_structures/Live_samples) infrastructure combines all the CSS blocks in the example into a single inline style with the id `css-output`, so we first use `document.getElementById()` to find that sheet.
`myRules[0]` returns a `CSSMediaRule` object, from which we can get the `mediaText`.

```html
<p id="log"></p>
```

```css
@media (width >= 500px) {
  body {
    color: blue;
  }
}
```

```js
const log = document.getElementById("log");
const myRules = document.getElementById("css-output").sheet.cssRules;
const mediaList = myRules[0]; // a CSSMediaRule representing the media query.
log.textContent += ` ${mediaList.media.mediaText}`;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSMediaRule. Licence: CC BY-SA 2.5, code examples CC0.
