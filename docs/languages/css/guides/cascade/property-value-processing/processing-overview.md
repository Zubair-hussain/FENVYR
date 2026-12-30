# CSS property value processing: Processing overview

Before diving into the individual value stages, it's important to understand the three main phases that occur in value processing; [filtering](#filtering), [cascading](#cascading), and [defaulting](#defaulting).

### Filtering

**Filtering** is the process of identifying all declarations that apply to each element. A declaration applies to an element only if:

- The declaration belongs to a style sheet that currently applies to this document
- Any [conditional rules](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Conditional_rules) (like `@media` or `@supports`) that contain the declaration are currently true.
- The declaration belongs to a style rule whose selector matches the element
- The declaration is syntactically valid: the property name is recognized by the browser and the value matches the expected syntax for that property

Only valid declarations become declared values. Declarations with invalid property names or invalid values get filtered out according to [CSS error handling rules](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/Error_handling).

In this example, only the `font-size` and `font-weight` declarations are processed. The [CSS parser filters out errors](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/Error_handling#css_parser_errors), ignoring or "filtering" out the declaration with the invalid property name:

```css
p {
  font-size: 1.25em;
  colr: blue;
  font-weight: bold;
}
```

When filtering is complete, every element has zero or more [declared values](#declared_value) for every CSS property. These declared values are the starting point for the [cascading](#cascading) processing stage.

### Cascading

[Cascade](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction) resolves conflicts when multiple declarations apply to the same property on the same element. Cascade sorts declarations using [the cascade sorting order](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction#cascading_order) algorithm.

For example, both `font-size` declarations match `<p class="large">CSS is fun!</p>`, but the second declaration gets applied because it has higher [specificity](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Specificity). Both declarations have author origin, but the second selector has specificity of `0-1-1` while the first has `0-0-1`:

```css
p {
  font-size: 1em;
}

p.large {
  font-size: 1.5em;
}
```

After cascading, the browser determines the [**cascaded value**](#cascaded_value) for each property on each element. This is the value used in the next processing stage; [defaulting](#defaulting).

### Defaulting

**Defaulting** ensures every property on every element has a value. This involves applying default property values when no CSS declarations explicitly set that property value.
This involves:

- Setting **inherited values** for [inherited properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Inheritance#inherited_properties)
- Setting **initial values** for [non-inherited properties](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Inheritance#non-inherited_properties)

As a result of defaulting, every property is guaranteed to have a [specified value](#specified_value).

Note that explicit defaulting keywords (`initial`, `inherit`, `unset`, `revert`, `revert-layer`) are also resolved to their corresponding values to determine the [specified value](#specified_value).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Cascade/Property_value_processing. Licence: CC BY-SA 2.5, code examples CC0.
