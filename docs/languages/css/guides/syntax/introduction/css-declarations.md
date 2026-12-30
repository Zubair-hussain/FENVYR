# Introduction to CSS syntax: declarations, rulesets, and statements: CSS declarations

Setting CSS properties to specific values is the core function of the CSS language. A property and value pair is called a **declaration**, and any CSS engine calculates which declarations apply to every single element of a page in order to appropriately lay it out, and to style it.

Both properties and values are case-insensitive by default in CSS. The pair is separated by a colon, `:` (U+003A COLON), and white spaces before, between, and after properties and values, but not necessarily inside, are ignored.

![A css declaration is a property value pair, with a colon separating the two entities and a semi-colon closing the declaration.](css_syntax_-_declaration.png)

There are [hundreds of different properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference) in CSS and a practically endless number of different values. Not all pairs of properties and values are allowed and each property defines what are the valid values. When a value is not valid for a given property, the declaration is deemed _invalid_ and is wholly ignored by the CSS engine.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Syntax/Introduction. Licence: CC BY-SA 2.5, code examples CC0.
