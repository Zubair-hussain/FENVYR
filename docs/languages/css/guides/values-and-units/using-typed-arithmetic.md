# Using CSS typed arithmetic

**CSS typed arithmetic** refers to permitted calculations performed with typed CSS values via functions such as `calc()`, and specifically, to the behavior defined in the [CSS values and units](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Values_and_units) module. CSS typed arithmetic enables dividing a value with one unit by a value with a different unit of the same data type, resulting in unitless quotients.

These quotients can then be used as a `number` in the values of unitless properties, or converted into any numeric data type (such as a `length`, `percentage`, or `angle`) by multiplying them by a numeric typed value.

This typed arithmetic behavior enables relationships to be created between different values on a page. This article explores typed arithmetic and presents several examples that make use of it.

> [!NOTE]
> Originally, the [CSS values and units](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Values_and_units) module limited the arguments multiplication and division operations could take to make dividing by zero detectable at parse time and avoid issues such as squared units. Typed arithmetic relaxes some of those restrictions in [supporting browsers](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/calc#browser_compatibility).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Values_and_units/Using_typed_arithmetic. Licence: CC BY-SA 2.5, code examples CC0.
