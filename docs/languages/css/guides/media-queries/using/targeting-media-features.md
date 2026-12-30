# Using media queries: Targeting media features

Media features describe the specific characteristics of a given user agent, output device, or environment.
For instance, you can apply specific styles to widescreen monitors, computers that use mice, or devices that are being used in low-light conditions.
This example applies styles when the user's _primary_ input mechanism (such as a mouse) can hover over elements:

```css
@media (hover: hover) {
  /* … */
}
```

Media features are either range or discrete.

_Discrete features_ take their value from an enumerated set of possible keyword values. For example, the discrete `orientation` feature accepts either `landscape` or `portrait`.

```css
@media print and (orientation: portrait) {
  /* … */
}
```

Many _range features_ can be prefixed with "min-" or "max-" to express "minimum condition" or "maximum condition" constraints.
For example, this CSS will apply styles only if your browser's viewport width is equal to or narrower than 1250px:

```css
@media (max-width: 1250px) {
  /* … */
}
```

The following media queries are equivalent to the above example:

```css
@media (width <= 1250px) {
  /* … */
}

@media (1250px >= width) {
  /* … */
}
```

With media query range features, you can either use the inclusive `min-` and `max-` prefixes or the more concise range syntax operators `<=` and `>=`.

The following media queries are equivalent:

```css
@media (min-width: 30em) and (max-width: 50em) {
  /* … */
}

@media (30em <= width <= 50em) {
  /* … */
}

@media (50em >= width >= 30em) {
  /* … */
}
```

The range comparisons above are inclusive. To exclude the comparison value, use `<` and/or `>`.

```css
@media (30em < width < 50em) {
  /* … */
}

@media (50em > width > 30em) {
  /* … */
}
```

If you create a media feature query without specifying a value, the nested styles will be used as long as the feature's value is not `0` or `none`.
For example, this CSS will apply to any device with a color screen:

```css
@media (color) {
  /* … */
}
```

If a feature doesn't apply to the device on which the browser is running, expressions involving that media feature are always false.

For more [Media feature](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#media_features) examples, please see the reference page for each specific feature.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Media_queries/Using. Licence: CC BY-SA 2.5, code examples CC0.
