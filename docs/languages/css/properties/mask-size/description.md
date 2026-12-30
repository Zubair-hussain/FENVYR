# `mask-size` CSS property: Description

The `mask-size` property is used to size mask layers.

An element can have multiple mask layers applied. The number of mask layers is determined by the number of comma-separated values in the `mask-image` property value (a value creates a mask layer, even if it is `none`).

Each `mask-size` value in the comma-separated list of values is matched up with an associated mask layer as defined by the list of `mask-image` values, in order. If the number of values in the two properties differs:

- If `mask-size` has more values than `mask-image`, the excess values of `mask-size` are not used.
- If `mask-size` has fewer values than `mask-image`, the `mask-size` values are repeated.

Each `mask-size` value is a `<bg-size>` value. There are three ways to declare each `<bg-size>`: one keyword, two lengths, percentages or the keyword `auto`, or one length, percentage, or `auto`:

- The available keywords are `cover` and `contain`.
- When two values are specified, the first defines the mask width and the second defines its height.
- When one value is specified, it defines only the mask width, with the height set to `auto`.

The width and height values are a `&lt;length&gt;`, a `&lt;percentage&gt;`, or the `auto` keyword, which is the default. Setting one or both values to `auto` maintains the mask image's original aspect ratio.

The rendered size of the mask image is computed as follows:

- If both components of `mask-size` are specified and are not `auto`, the mask image renders at the specified size.
- If the `mask-size` is `contain` or `cover`, the image is rendered by preserving its aspect ratio at the largest size contained within or covering the mask positioning area. If the image has no intrinsic proportion, such as with gradients, then it is rendered at the size of the mask positioning area.
- If the `mask-size` is `auto` (which resolves to `auto auto`), it is rendered at the size at which the mask would be displayed if no CSS were applied to change the rendering; this is its intrinsic size. If it has no intrinsic dimensions and no intrinsic proportion, as is the case with [CSS gradients](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/gradient), it is rendered at the size of the mask positioning area, defined by the `mask-origin` (which defaults to `border-box`).
  If the mask source has no dimensions but has a proportion (aspect-ratio), a value of `auto` will render it as if `contain` had been specified instead. If the image has one intrinsic dimension and a proportion, it is rendered at the size determined by that one dimension and the proportion. If the image has one intrinsic dimension but no proportion, it's rendered using the intrinsic dimension and the corresponding dimension of the mask positioning area.
- If `mask-size` has one `auto` component and one non-`auto` component, which applies to all single-value values, the aspect ratio is maintained if the mask source has an intrinsic proportion. If there are no intrinsic proportions, the `auto` value is assumed to be the dimension of the mask positioning area.

Like with all longhand components of shorthand property, if the `mask` shorthand property is set and the value of the `mask-size` property is not defined within any mask layer, the `mask-size` value is reset to its initial value of `auto` for those mask layers.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/mask-size. Licence: CC BY-SA 2.5, code examples CC0.
