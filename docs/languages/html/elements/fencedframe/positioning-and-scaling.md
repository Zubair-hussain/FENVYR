# `<fencedframe>` HTML fenced frame element: Positioning and scaling

Being a replaced element, the `<fencedframe>` allows the position of the embedded document within its box to be adjusted using the `object-position` property.

> [!NOTE]
> The `object-fit` property has no effect on `<fencedframe>` elements.

The size of the embedded content may be set by internal `contentWidth` and `contentHeight` properties of the `<fencedframe>`'s `config` object. In such cases, changing the `width` or `height` of the `<fencedframe>` will change the size of the embedded container on the page, but the document inside the container will be visually scaled to fit. The reported width and height of the embedded document (i.e., `Window.innerWidth` and `Window.innerHeight`) will be unchanged.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/fencedframe. Licence: CC BY-SA 2.5, code examples CC0.
