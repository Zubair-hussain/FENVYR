# CSSFontFeatureValuesMap: Examples

### Logging user-defined names

This example shows how you can log the user-defined names (and their mapped index) stored in a `CSSFontFeatureValuesMap` (for particular `CSSFontFeatureValuesRule` properties).

#### CSS

First we declare a `@font-feature-values` for the _Font One_ font family.
This includes the declaration of the names "nice-style" and "odd-style" that can be used to represent the `styleset` alternate glyphs for _Font One_ and specify the index values for those alternates.
It also includes the declaration of the name "swishy" that can be used to represent the `swash` alternate glyphs for _Font One_ and specify the index for that alternate.

The "nice-style" alternate glyphs are then applied for any `.nice-look` class, using `font-variant-alternates` property and passing the name to the [`styleset()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant-alternates#styleset) function.
The same is done for the name "swishy" for the `swash` alternate glyphs, which is then passed to the [`swash()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/font-variant-alternates#swash) function.
The "odd-style" glyphs are not used (they are just added to demonstrate that multiple values may be defined in the map.)

```css
/* At-rule for "nice-style", "odd-style", and "swishy" in Font One */
@font-feature-values Font One {
  @styleset {
    nice-style: 12; /* name used to represent the alternate set of glyphs at index 12 */
    odd-style: 10; /* name used to represent the alternate set of glyphs at index 10 */
  }
  @swash {
    swishy: 1; /* name used to represent the alternate set of glyphs at index 1 */
  }
}

/* Apply the at-rules to the appropriate selectors */
.nice-look {
  font-variant-alternates: styleset(nice-style);
}
.swoosh {
  font-variant-alternates: swash(swishy);
}
```

```html
<pre id="log"></pre>
```

```css
#log {
  height: 100px;
  overflow: scroll;
  padding: 0.5rem;
  border: 1px solid black;
}
```

#### JavaScript

The code below finds the corresponding `CSSFontFeatureValuesRule` for the CSS `@font-feature-values` at-rule added above.
It then iterates the values of the `styleset` and `swash` properties, which are represented by `CSSFontFeatureValuesMap` instances, using the [`forEach()`](https://developer.mozilla.org/en-US/docs/Web/API/CSSFontFeatureValuesMap/forEach) method.
On each step it logs the user-defined names and index values.

```js
const logElement = document.querySelector("#log");
function log(text) {
  logElement.innerText = `${logElement.innerText}${text}\n`;
  logElement.scrollTop = logElement.scrollHeight;
}
```

```js
const rules = document.querySelector("#css-output").sheet.cssRules;
const fontOne = rules[0]; // A CSSFontFeatureValuesRule
if (fontOne.styleset) {
  // styleset property is supported
  log(
    "The user has defined the following name(s)/index(s) for CSSFontFeatureValuesRule.styleset:",
  );
  fontOne.styleset.forEach((value, key) => log(` ${key} : ${value}`));
} else {
  log("Browser does not support CSSFontFeatureValuesMap.styleset property.");
}

if (fontOne.swash) {
  log(
    "The user has defined the following name(s)/index(s) for CSSFontFeatureValuesRule.swash:",
  );
  fontOne.swash.forEach((value, key) => log(` ${key} : ${value}`));
} else {
  log("Browser does not support CSSFontFeatureValuesMap.swash property.");
}
```

#### Result

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSFontFeatureValuesMap. Licence: CC BY-SA 2.5, code examples CC0.
