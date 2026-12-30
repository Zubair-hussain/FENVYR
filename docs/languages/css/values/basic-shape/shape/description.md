# `shape()` CSS function: Description

The `shape()` function allows you to define complex shapes. It is similar to the `path()` shape function in several ways:

- The `<fill-rule>` parameter in the `shape()` function works exactly like the same parameter in the `path()` function.
- The `shape()` function requires specifying one or more `<shape-command>`s, where each command uses an underlying [path command](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/d#path_commands), such as [MoveTo](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/d#moveto_path_commands), [LineTo](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/d#lineto_path_commands), and [ClosePath](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Attribute/d#closepath).

However, `shape()` offers several advantages over using `path()`:

- `shape()` uses standard CSS syntax, making it easier to create and modify shapes directly in your stylesheet. In comparison, `path()` uses the [SVG path](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Element/path) syntax, which is less intuitive for those not familiar with SVG.
- `shape()` supports a variety of CSS units, including percentages, `rem`, and `em`. `path()`, on the other hand, defines shapes as a single string and limits units to `px`.
- `shape()` also allows the use of CSS math functions, like `calc`, `max`, and `abs`, providing more versatility when defining shapes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/basic-shape/shape. Licence: CC BY-SA 2.5, code examples CC0.
