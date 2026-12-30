# CSS ruby layout

The **CSS ruby layout** module provides the rendering model and formatting controls related to the display of ruby annotations. Ruby annotations are a form of interlinear annotation, consisting of short runs of text alongside the base text. They are typically used in East Asian documents to indicate pronunciation or define meaning.

## Reference

### Properties

- `ruby-align`
- `ruby-position`

The CSS ruby layout module also introduces the `ruby-merge` and `ruby-overhang` properties. Currently, no browsers support these features.

### Display values

The CSS ruby layout module adds the following values to the `display` property:

- `ruby`
- `ruby-base`
- `ruby-text`
- `ruby-base-container`
- `ruby-text-container`

### Glossary terms

- Ruby

## Related concepts

- [CSS display](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display) module
  - `display`
  - `&lt;display-internal&gt;`
- [CSS text decoration](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Text_decoration) module
  - `text-emphasis-color`
  - `text-emphasis-position`
  - `text-emphasis-style`
  - `text-emphasis` shorthand
- [HTML elements](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements)
  - `<rb>`
  - `<rp>`
  - `<rt>`
  - `<rtc>`
  - `<ruby>`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Ruby_layout. Licence: CC BY-SA 2.5, code examples CC0.
