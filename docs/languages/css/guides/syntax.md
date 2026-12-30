# CSS syntax

The **CSS syntax** module describes, in general terms, the structure and syntax of cascading stylesheets, or CSS. It defines CSS as the language for describing the rendering of structured documents (such as HTML and XML), on the web and elsewhere.

This module doesn't define any properties, [data types](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Data_types), [functions](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions), or [at-rules](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules). Rather, it elaborates on how all of these features should be defined and how user agents should parse CSS.

## Reference

### At-rules and descriptors

- none

> [!NOTE]
> The module explicitly states that `@charset` is not an actual at-rule, but rather an unrecognized legacy rule that should be omitted when a stylesheet is grammar-checked. The only valid `@charset` usage is at the very beginning of a stylesheet, where it is interpreted as a special byte sequence stripped before processing the content.

### Key concepts

- [At-rules](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/At-rules)
- [character escaping](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/custom-ident#escaping_characters)
- [CSS comments](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/Comments)
- [CSS declaration](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Object_Model/CSS_Declaration)
- [CSS declaration block](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Object_Model/CSS_Declaration_Block)
- [CSS function](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Functions)
- [Invalid](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/Error_handling)
- [Style rule](https://developer.mozilla.org/en-US/docs/Web/API/CSSStyleRule)

### Glossary terms

- CSS descriptor
- Parse
- Style sheet
- Whitespace

## Guides

- [Introduction to CSS syntax: declarations, rulesets, and statements](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/Introduction)
  - : Explains the overall CSS syntax and how declarations, declaration blocks, rulesets, and statements form the style rules.

- [Value definition syntax](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax)
  - : Explains the formal grammar for defining valid values for CSS properties and functions, along with semantic constraints. A guide for understanding CSS component value types, combinators, and multipliers.

- [CSS error handling](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/Error_handling)
  - : Overview of how browsers handle invalid CSS.

- [Learn CSS first steps: CSS syntax](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Styling_basics/What_is_CSS#css_syntax_basics)
  - : Introductory guide to CSS, including an introduction to CSS syntax.

## Related concepts

[CSS selectors](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Selectors) module:

- [CSS specificity](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Specificity)

[CSS cascading and inheritance](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade) module:

- `@import` at-rule
- `important` flag
- [Initial values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#initial_value)
- [Computed values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#computed_value)
- [Used values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#used_value)
- [Actual values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#actual_value)
- [CSS inheritance](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Inheritance)
- CSS property

[CSS custom properties for cascading variables](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascading_variables) module:

- [custom property (`--*`)](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/--*)
- `var` function

[CSS conditional rules](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Conditional_rules) module:

- `@media` at-rule
- `@supports` at-rule

[CSS Object Model (CSSOM)](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Object_Model) API:

- `cssText` property
- `insertRule(rule)` method
- `replace(text)` method

[WHATWG](https://developer.mozilla.org/en-US/docs/Glossary/WHATWG) specification:

- `<style>` element
- `<link>` element
- [`class`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/class) attribute
- [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#stylesheet) attribute

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Syntax. Licence: CC BY-SA 2.5, code examples CC0.
