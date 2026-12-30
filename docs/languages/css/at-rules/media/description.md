# `@media` CSS at-rule: Description

A media query's `<media-query-list>` includes [`<media-type>`s](#media_types), [`<media-feature>s`](#media_features), and [logical operators](#logical_operators).

### Media types

A _`<media-type>`_ describes the general category of a device.
Except when using the `only` logical operator, the media type is optional and the `all` type is implied.

- `all`
  - : Suitable for all devices.
- `print`
  - : Intended for paged material and documents viewed on a screen in print preview mode. (Please see [paged media](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Paged_media) for information about formatting issues that are specific to these formats.)
- `screen`
  - : Intended primarily for screens.

> [!NOTE]
> CSS2.1 and [Media Queries 3](https://drafts.csswg.org/mediaqueries-3/#background) defined several additional media types (`tty`, `tv`, `projection`, `handheld`, `braille`, `embossed`, and `aural`, but they were deprecated in [Media Queries 4](https://drafts.csswg.org/mediaqueries/#media-types) and shouldn't be used.

### Media features

A _`<media feature>`_ describes specific characteristics of the user agent, output device, or environment.
Media feature expressions test for their presence, value, or range of values, and are entirely optional. Each media feature expression must be surrounded by parentheses.

- `any-hover`
  - : Does any available input mechanism allow the user to hover over elements?
- `any-pointer`
  - : Is any available input mechanism a pointing device, and if so, how accurate is it?
- `aspect-ratio`
  - : Width-to-height aspect ratio of the viewport.
- `color`
  - : Number of bits per color component of the output device, or zero if the device isn't color.
- `color-gamut`
  - : Approximate range of colors that are supported by the user agent and output device.
- `color-index`
  - : Number of entries in the output device's color lookup table, or zero if the device does not use such a table.
- `device-aspect-ratio`
  - : Width-to-height aspect ratio of the output device. Deprecated in Media Queries Level 4.
- `device-height`
  - : Height of the rendering surface of the output device. Deprecated in Media Queries Level 4.
- `device-posture`
  - : Detects the device's current posture, that is, whether the viewport is in a flat or folded state. Defined in the [Device Posture API](https://developer.mozilla.org/en-US/docs/Web/API/Device_Posture_API).
- `device-width`
  - : Width of the rendering surface of the output device. Deprecated in Media Queries Level 4.
- `display-mode`
  - : The mode in which an application is being displayed: for example, [fullscreen](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/display-mode#fullscreen) or [picture-in-picture](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/display-mode#picture-in-picture) mode.
    Added in Media Queries Level 5.
- `dynamic-range`
  - : Combination of brightness, contrast ratio, and color depth that are supported by the user agent and the output device. Added in Media Queries Level 5.
- `forced-colors`
  - : Detect whether user agent restricts color palette.
    Added in Media Queries Level 5.
- `grid`
  - : Does the device use a grid or bitmap screen?
- `height`
  - : Height of the viewport.
- `horizontal-viewport-segments`
  - : Detects whether the device has a specified number of viewport segments laid out horizontally.
- `hover`
  - : Does the primary input mechanism allow the user to hover over elements?
- `inverted-colors`
  - : Is the user agent or underlying OS inverting colors?
    Added in Media Queries Level 5.
- `monochrome`
  - : Bits per pixel in the output device's monochrome frame buffer, or zero if the device isn't monochrome.
- `orientation`
  - : Orientation of the viewport.
- `overflow-block`
  - : How does the output device handle content that overflows the viewport along the block axis?
- `overflow-inline`
  - : Can content that overflows the viewport along the inline axis be scrolled?
- `pointer`
  - : Is the primary input mechanism a pointing device, and if so, how accurate is it?
- `prefers-color-scheme`
  - : Detect if the user prefers a light or dark color scheme.
    Added in Media Queries Level 5.
- `prefers-contrast`
  - : Detects if the user has requested the system increase or decrease the amount of contrast between adjacent colors.
    Added in Media Queries Level 5.
- `prefers-reduced-data`
  - : Detects if the user has requested the web content that consumes less internet traffic.
- `prefers-reduced-motion`
  - : The user prefers less motion on the page.
    Added in Media Queries Level 5.
- `prefers-reduced-transparency`
  - : Detects if a user has enabled a setting on their device to reduce the transparent or translucent layer effects used on the device.
- `resolution`
  - : Pixel density of the output device.
- `scan`
  - : Whether display output is progressive or interlaced.
- `scripting`
  - : Detects whether scripting (i.e., JavaScript) is available.
    Added in Media Queries Level 5.
- `shape`
  - : Detects the shape of the device to distinguish rectangular and round displays.
- `update`
  - : How frequently the output device can modify the appearance of content.
- `vertical-viewport-segments`
  - : Detects whether the device has a specified number of viewport segments laid out vertically. Added in Media Queries Level 5.
- `video-dynamic-range`
  - : Combination of brightness, contrast ratio, and color depth that are supported by the video plane of user agent and the output device. Added in Media Queries Level 5.
- `width`
  - : Width of the viewport including width of scrollbar.
- `-moz-device-pixel-ratio`
  - : The number of device pixels per CSS pixel. Use the [`resolution`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/resolution) feature with the `dppx` unit instead.
- `-webkit-animation`
  - : The browser supports `-webkit` prefixed CSS `animation`. Use the [`@supports (animation)`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@supports) feature query instead.
- `-webkit-device-pixel-ratio`
  - : The number of device pixels per CSS pixel. Use the [`resolution`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/resolution) feature with the `dppx` unit instead.
- `-webkit-transform-2d`
  - : The browser supports `-webkit` prefixed 2D CSS `transform`. Use the [`@supports (transform)`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@supports) feature query instead.
- `-webkit-transform-3d`
  - : The browser supports `-webkit` prefixed 3D CSS `transform`. Use the [`@supports (transform)`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@supports) feature query instead.
- `-webkit-transition`
  - : The browser supports `-webkit` prefixed CSS `transition`. Use the [`@supports (transition)`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@supports) feature query instead.

### Logical operators

The _logical operators_ `not`, `and`, `only`, and `or` can be used to compose a complex media query.
You can also combine multiple media queries into a single rule by separating them with commas.

- `and`
  - : Used for combining multiple media features together into a single media query, requiring each chained feature to return `true` for the query to be `true`.
    It is also used for joining media features with media types.
- `not`
  - : Used to negate a media query, returning `true` if the query would otherwise return `false`.
    If present in a comma-separated list of queries, it will only negate the specific query to which it is applied.

    > [!NOTE]
    > In Level 3, the `not` keyword can't be used to negate an individual media feature expression, only an entire media query.

- `only`
  - : Applies a style only if an entire query matches.
    It is useful for preventing older browsers from applying selected styles.
    When not using `only`, older browsers would interpret the query `screen and (width <= 500px)` as `screen`, ignoring the remainder of the query, and applying its styles on all screens.
    If you use the `only` operator, you _must also_ specify a media type.
- `,` (comma)
  - : Commas are used to combine multiple media queries into a single rule.
    Each query in a comma-separated list is treated separately from the others.
    Thus, if any of the queries in a list is `true`, the entire media statement returns `true`.
    In other words, lists behave like a logical `or` operator.
- `or`
  - : Equivalent to the `,` operator. Added in Media Queries Level 4.

### User agent client hints

Some media queries have corresponding [user agent client hints](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Client_hints).
These are HTTP headers that request content that is pre-optimized for the particular media requirement.
They include `Sec-CH-Prefers-Color-Scheme` and `Sec-CH-Prefers-Reduced-Motion`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@media. Licence: CC BY-SA 2.5, code examples CC0.
