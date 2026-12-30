# Numeric data types: Functional notation

- `calc()`
- `min()`
- `max()`
- `minmax()`
- `clamp()`
- `attr()`

[Functional notation](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions) is a type of value that can represent more complex types or invoke special processing by CSS. The syntax starts with the name of the function immediately followed by a left parenthesis `(` followed by the argument(s) to the notation followed by a right parenthesis `)`. Functions can take multiple arguments, which are formatted similarly to a CSS property value.

White space is allowed, but optional inside the parentheses. (But see notes regarding whitespace within pages for `min()`, `max()`, `minmax()`, and `clamp()` functions.)

Some legacy functional notations, such as legacy syntax for `rgb()`, `rgba()`, `hsl()`, and `hsla()`, used commas, but commas are generally only used to separate items in a list. If a comma is used to separate arguments, white space is optional before and after the comma.

The spec also defines the `toggle()` function. It has not been implemented anywhere yet.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Values_and_units/Numeric_data_types. Licence: CC BY-SA 2.5, code examples CC0.
