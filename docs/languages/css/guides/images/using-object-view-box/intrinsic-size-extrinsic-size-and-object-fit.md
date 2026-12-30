# Using the CSS object-view-box property: Intrinsic size, extrinsic size, and object-fit

Every replaced elements has two sizes; an extrinsic size and an intrinsic size.

The extrinsic size is the dimension of the HTML element in which the content is rendered based on the box and visual formatting models. The [box model](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Box_model/Introduction) and [visual formatting model](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Display/Visual_formatting_model) determine the size of rendered elements based on content, HTML attributes, CSS applied to the elements and their ancestors, and the viewport size.

The intrinsic size is the actual size of the content itself; the size the element is when no styles are applied and without any layout constraints. While the intrinsic and extrinsic sizes don't have to be the same, it is generally important to maintain a replaced element's intrinsic aspect ratio.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Images/Using_object-view-box. Licence: CC BY-SA 2.5, code examples CC0.
