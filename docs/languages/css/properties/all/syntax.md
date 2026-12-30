# `all` CSS property: Syntax

```css
/* Global values */
all: initial;
all: inherit;
all: unset;
all: revert;
all: revert-layer;
```

### Values

The `all` property is specified as one of the CSS global keyword values. Note that none of these values affect the `unicode-bidi` and `direction` properties.

- `initial`
  - : Specifies that all the element's properties should be changed to their [initial values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#initial_value).
- `inherit`
  - : Specifies that all the element's properties should be changed to their [inherited values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Inheritance).
- `unset`
  - : Specifies that all the element's properties should be changed to their inherited values if they inherit by default, or to their initial values if not.
- `revert`
  - : Specifies behavior that depends on the stylesheet origin to which the declaration belongs:
    - If the rule belongs to the [author origin](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction#author_stylesheets), the `revert` value rolls back the [cascade](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction) to the user level, so that the [specified values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#specified_value) are calculated as if no author-level rules were specified for the element. For purposes of `revert`, the author origin includes the Override and Animation origins.
    - If the rule belongs to the [user origin](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction#user_stylesheets), the `revert` value rolls back the [cascade](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction) to the user-agent level, so that the [specified values](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#specified_value) are calculated as if no author-level or user-level rules were specified for the element.
    - If the rule belongs to the [user-agent origin](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Introduction#user-agent_stylesheets), the `revert` value acts like `unset`.
- `revert-layer`
  - : Specifies that all the element's properties should roll back the cascade to a previous [cascade layer](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@layer), if one exists. If no other cascade layer exists, the element's properties will roll back to the matching rule, if one exists, in the current layer or to a previous [style origin](https://developer.mozilla.org/en-US/docs/Glossary/Style_origin).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/all. Licence: CC BY-SA 2.5, code examples CC0.
