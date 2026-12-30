# Element: getClientRects() method: Syntax

```js
getClientRects()
```

### Parameters

None.

### Return value

The returned value is a collection of `DOMRect` objects, one for each CSS
border box associated with the element. Each `DOMRect` object describes the border box, in pixels, with the top-left
relative to the top-left of the viewport. For tables with captions, the caption is
included even though it's outside the border box of the table. When called on SVG
elements other than an outer-`<svg>`, the "viewport" that the resulting
rectangles are relative to is the viewport that the element's
outer-`<svg>` establishes (and to be clear, the rectangles are also
transformed by the outer-`<svg>`'s `viewBox` transform, if
any).

The amount of scrolling that has been done of the viewport area (or any other
scrollable element) is taken into account when computing the rectangles.

The returned rectangles do not include the bounds of any child elements that might
happen to overflow.

For HTML `<area>` elements, SVG elements that do not render anything
themselves, `display:none` elements, and generally any elements that are not
directly rendered, an empty list is returned.

Rectangles are returned even for CSS boxes that have empty border-boxes. The
`left`, `top`, `right`, and `bottom`
coordinates can still be meaningful.

Fractional pixel offsets are possible.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/getClientRects. Licence: CC BY-SA 2.5, code examples CC0.
