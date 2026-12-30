# Using media queries: Syntax

A media query is composed of an optional _media type_ and any number of _media feature_ expressions, which may optionally be combined in various ways using _logical operators_.
Media queries are case-insensitive.

- [Media types](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#media_types) define the broad category of device for which the media query applies: `all`, `print`, `screen`.

  The type is optional (assumed to be `all`) except when using the `only` logical operator.

- [Media features](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#media_features) describe a specific characteristic of the user agent, output device, or environment:
  - `any-hover`
  - `any-pointer`
  - `aspect-ratio`
  - `color`
  - `color-gamut`
  - `color-index`
  - `device-aspect-ratio` (deprecated)
  - `device-height` (deprecated)
  - `device-posture`
  - `device-width` (deprecated)
  - `display-mode`
  - `dynamic-range`
  - `forced-colors`
  - `grid`
  - `height`
  - `hover`
  - `inverted-colors`
  - `monochrome`
  - `orientation`
  - `overflow-block`
  - `overflow-inline`
  - `pointer`
  - `prefers-color-scheme`
  - `prefers-contrast`
  - `prefers-reduced-motion`
  - `prefers-reduced-transparency`
  - `resolution`
  - `scripting`
  - `update`
  - `video-dynamic-range`
  - `width`

  For example, the `hover` feature allows a query to check whether the device supports hovering over elements.
  Media feature expressions test for their presence or value, and are entirely optional.
  Each media feature expression must be surrounded by parentheses.

- [Logical operators](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media#logical_operators) can be used to compose a complex media query: `not`, `and`, and `only`.
  You can also combine multiple media queries into a single rule by separating them with commas.

A media query computes to `true` when the media type (if specified) matches the device on which a document is being displayed _and_ all media feature expressions compute as true.
Queries involving unknown media types are always false.

> [!NOTE]
> A style sheet with a media query attached to its `<link>` tag [will still download](https://scottjehl.github.io/CSS-Download-Tests/) even if the query returns `false`, the download will happen but the priority of downloading will be much lower.
> Nevertheless, its contents will not apply unless and until the result of the query changes to `true`.
> You can read why this happens in Tomayac's blog [Why Browsers Download Stylesheets With Non-Matching Media Queries](https://medium.com/@tomayac/why-browsers-download-stylesheets-with-non-matching-media-queries-eb61b91b85a2).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Media_queries/Using. Licence: CC BY-SA 2.5, code examples CC0.
