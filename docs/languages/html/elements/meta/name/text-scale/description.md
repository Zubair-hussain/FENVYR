# <meta name="text-scale">: Description

The `<meta name="text-scale" content="scale" />` element can be included in a document's `<head>` to signal to the browser that the page is sized in a way that will scale well across various user-selected font size preferences; it also disables existing browser-based mechanisms and heuristics.

Specifically, it defines the value of the `<html>` root element's initial `font-size` to scale in proportion to user-defined OS and browser-level font size settings. The `initial` value of the root `font-size` is `medium`, which defines the [`rem`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/length#rem) unit's value. Provided you set or allow the root `font-size` to default to a [local or root font-relative `<length>`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Values_and_units/Numeric_data_types#local_font-relative_lengths) unit, any subsequent keyword (like `medium`) or font-relative length (such as `em` and `rem`) will be scaled in proportion to OS or browser font size settings.

For example, with `<meta name="text-scale" content="scale">` included on the page, the following rule:

```css
p {
  font-size: medium;
}
```

would result in all `<p>` elements receiving a scaled font size. You could also set `font-size` to `initial` to get the same effect.

On mobile platforms, this is not the case by default. `<meta name="text-scale" content="scale" />` enables this scaling. On desktop platforms, the effect is that the [`env(preferred-text-scale)`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/env#preferred-text-scale) environment variable is made to reflect the multiplier that corresponds to browser font size settings, but other than that, it has no discernable advantage.

### Usage summary

To summarize, set `scale` only if your app is designed to support font scaling. Recommended usage is to:

1. Include `<meta name="text-scale" content="scale" />` in the `<head>` of your page.
2. Don't override the initial `:root` `font-size` with an [absolute length](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/length#absolute_length_units) value (like `16px`).
3. Use only [font-relative units](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/length#relative_length_units_based_on_font) such as `em`/`rem` or keywords such as `small`, `x-large`, etc. to size content.

### `<meta name="text-scale">` versus `env(preferred-text-scale)`

Using `<meta name="text-scale" />` to size dimensions relative to OS text scale settings is recommended over the [`env(preferred-text-scale)`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/env#preferred-text-scale) environment variable. They have similar effects on mobile, but `<meta>` also provides improvements for desktop browsers (and is easier to use).

Avoid using both features together, as text scaling may be applied twice, making small font-relative dimensions smaller and large font-relative dimensions larger.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/meta/name/text-scale. Licence: CC BY-SA 2.5, code examples CC0.
