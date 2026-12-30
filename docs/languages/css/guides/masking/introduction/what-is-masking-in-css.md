# Introduction to CSS masking: What is masking in CSS?

In CSS, masks can be used to define areas of an element that are visible and other areas that are hidden. Mask layers, defined by one or more `mask-image` sources, determine the areas of an element that should be visible and at what opacity.

> [!NOTE]
> Multiple CSS masking property values can be set using the `mask` shorthand property.

With `alpha` masks, the opacity of the masked element matches the opacity of the mask applied. In CSS, masking is the opposite of a masquerade mask, where the face is hidden wherever the mask is opaque. In CSS, the areas of the element where its mask is fully opaque will be fully opaque and visible. Wherever the mask is fully transparent, the element will be fully hidden. Areas of the element that are masked by partially opaque mask areas will be partially opaque, matching the mask's opacity.

With alpha masks, the color of the mask is irrelevant. Only the opacity of the mask matters. With [luminance masks](#alpha_transparency_versus_luminance), the brightness of the mask colors is taken into account when determining the opacity of the masked element. The brighter and more opaque the color, the more opaque the element. The darker and more transparent the color, the less opaque the mask will be.

Masks can be defined using CSS gradients, raster images (such as PNGs), and SVG `<mask>` elements. In this guide, we introduce the various mask image types as we discuss [opaqueness and transparency](#opaqueness_versus_transparency), [luminance](#alpha_transparency_versus_luminance), and [masking versus CSS clipping](#svg_mask_as_mask_source).

Each mask layer consists of a `mask-image`, which is [positioned](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/mask-position) relative to an origin box. The mask images can be [sized](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/mask-size), [repeated](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/mask-repeat), and [clipped](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/mask-clip). In cases where multiple mask images are declared, the way the [mask layers are composited](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/mask-composite), or combined, can be set. These are discussed in the [masking properties guide](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Masking/Mask_properties).

> [!NOTE]
> All examples will be using the following image as the underlying element upon which masks will be applied:
>
> <img src="https://mdn.github.io/shared-assets/images/examples/progress-pride-flag.jpg" alt="Pride flag" />

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Masking/Introduction. Licence: CC BY-SA 2.5, code examples CC0.
