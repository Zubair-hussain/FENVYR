# CSS conditional rules: Reference

### Properties

- `container`
- `container-name`
- `container-type`

### At-rules and descriptors

- `@container`
  - [`aspect-ratio`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#aspect-ratio)
  - [`block-size`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#block-size)
  - [`fallback`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#fallback)
  - [`height`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#height)
  - [`inline-size`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#inline-size)
  - [`orientation`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#orientation)
  - [`scrollable`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#scrollable)
  - [`snapped`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#snapped)
  - [`stuck`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#stuck)
  - [`width`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#width)
- `@media`
- `@supports`

The CSS conditional rules module also introduces the `@else` and `@when` at-rules. Currently, no browsers support these features.

### Functions

- [`anchored()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#anchored_container_descriptors)
- [`style()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#container_style_queries)
- [`font-tech()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@supports#font-tech)
- [`font-format()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@supports#font-format)
- [`scroll-state()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#scroll-state_container_descriptors)
- [`selector()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@supports#function_syntax)
- [`supports()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@import#supports-condition)

The CSS conditional rules module also introduces a `media()` CSS function. Currently, no browsers support this feature.

### data types

- [`<container-name>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#container-name)
- [`<style-feature>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@container#container_style_queries)
- [Container relative `<length>` units](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/length#container_query_length_units)
- [`<media-query>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Media_queries/Using#syntax)
- [`<supports-condition>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@import#importing_css_rules_conditional_on_feature_support)
- `<supports-feature>` (see [`supports()`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@import#supports-condition))

### Interfaces

- `CSSConditionRule`
- `CSSMediaRule`
- `CSSSupportsRule`
- `supports()` method

### Terms and glossary definitions

- Media
- Supports query (See [feature query](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Conditional_rules/Using_feature_queries))

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Conditional_rules. Licence: CC BY-SA 2.5, code examples CC0.
