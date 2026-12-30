# Using CSS nesting

The [CSS nesting](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Nesting) module allows you to write your stylesheets so that they are easier to read, more modular, and more maintainable. As you are not constantly repeating selectors, the file size can also be reduced.

CSS nesting is different from CSS preprocessors such as [Sass](https://sass-lang.com/) in that it is parsed by the browser rather than being pre-compiled by a CSS preprocessor. Also, in CSS nesting, the [specificity of the `&` nesting selector](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Nesting/Nesting_and_specificity) is similar to the `:is()` function; it is calculated using the highest specificity in the associated selector list.

This guide shows different ways to arrange nesting in CSS.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Nesting/Using. Licence: CC BY-SA 2.5, code examples CC0.
