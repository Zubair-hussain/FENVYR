# CSS gaps and gap decoration property overview: Defining the appearance of rules

The `column-rule-*` and `row-rule-*` properties control the width, color, and style of rules in column and row gaps, respectively. The `rule-*` shorthand properties apply the same values to both column and row rules.

All the properties in this section accept a comma-separated list of values, allowing for varying gap decorations within a container. You can use the `repeat()` function within the list to repeat values a specified number of times or as many times as needed to style all the rules.

The `column-rule-*` properties include:

- `column-rule`: Shorthand defining the `line-width`, `line-style`, and `&lt;color&gt;` of the column rules.
- `column-rule-color`: Defines the colors of the column rules. The default is `currentcolor`.
- `column-rule-style`: Defines the line styles of the column rules. It can be `solid`, `dashed`, `dotted`, `double`, `groove`, `ridge`, `inset`, `outset`, `none`, or `hidden`.
- `column-rule-width`: Defines the widths of the column rules. It can be `thin`, `medium`, or `thick`, or a positive `length` value.

The following `row-rule-*` properties follow the same syntax as their `column-rule-*` counterparts:

- `row-rule`: Shorthand defining the `<line-width>`, `<line-style>`, and `<color>` of the row decoration line.
- `row-rule-color`: The colors of the rules drawn in row gaps. The default is `currentcolor`.
- `row-rule-style`: The line styles of the rules drawn in the row gaps.
- `row-rule-width`: The widths of the rules drawn in the row gaps.

The following `rule-*` shorthand properties take the same values as their `column-*` property components, applying the same list of values to both axes:

- `rule`: Sets `column-rule` and `row-rule` to the same value.
- `rule-color`: Sets both the `column-rule-color` and `row-rule-color` to the same value.
- `rule-style`: Sets both the `column-rule-style` and `row-rule-style` to the same value.
- `rule-width`: Sets both the `column-rule-width` and `row-rule-width` to the same value.

See [Defining CSS gap rules](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Gaps/Defining_rules) to learn more about defining rule colors, widths, styles, and using the `repeat()` function.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Gaps/Overview. Licence: CC BY-SA 2.5, code examples CC0.
