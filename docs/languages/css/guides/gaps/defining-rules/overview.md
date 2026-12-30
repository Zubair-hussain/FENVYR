# Defining CSS row and column gap rules: Overview

The [CSS gaps](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Gaps#properties) module defines several properties that specify the appearance of lines painted behind content in a grid, flexbox, or multi-col container's gutters, or gaps. These lines don't affect the [box model](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_model/Introduction) or layout. The size of the gutter is defined by the `gap` property, with the default value being `1em` on multi-column containers and `0` in all other contexts.

If a rule is wider than the `gap`, the lines are painted behind the content to avoid obscuring it. You should still ensure the [color contrast](https://developer.mozilla.org/en-US/docs/Web/Accessibility/Guides/Understanding_WCAG/Perceivable/Color_contrast) of the content and both the background and the rule are sufficient to ensure legibility.

To learn more about specifying the spacing between adjacent boxes within a given layout context for layouts that have gutters and gaps, see [Defining CSS gaps](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Gaps/Defining_gaps).

All the rule color, line-width, and line-style properties accept a comma-separated list of values, allowing for varying gap decorations within a container.

```css
rule-color: blue;
rule-width: 10px, 20px;
rule-style: solid, dashed, solid, dotted;
```

You can use [the `repeat()` function](#the_repeat_function) within the list to define a set number of repetitions, or to automatically add as many repetitions as needed to provide a value for every line drawn.

```css
rule-color: blue, repeat(3, gray, red);
rule-width: 50px, repeat(10, 10px, 20px), 10px;
rule-style: solid, repeat(auto, dashed, dotted), solid;
```

The rule color, line-width, and line-style shorthand properties set the same values for both column and row rules.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Gaps/Defining_rules. Licence: CC BY-SA 2.5, code examples CC0.
