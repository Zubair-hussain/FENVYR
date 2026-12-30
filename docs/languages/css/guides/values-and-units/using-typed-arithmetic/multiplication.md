# Using CSS typed arithmetic: Multiplication

When multiplying values in CSS, only one of the values can have a unit. All other values must be unitless `number` values. This is because you want a product that is a greater or lesser amount of the same unit, and do not want to create squared units, which no CSS properties accept.

```css
calc(200px * 4) /* 800px */
calc(60deg * 3) /* 180deg */
```

If you try to multiply two values with units — even the same units — normal mathematical rules dictate that the units should be multiplied as well. For example:

```css
calc(200px * 4px)
```

In this case, the function is invalid as <code>800px<sup>2</sup></code> is meaningless in CSS.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Values_and_units/Using_typed_arithmetic. Licence: CC BY-SA 2.5, code examples CC0.
