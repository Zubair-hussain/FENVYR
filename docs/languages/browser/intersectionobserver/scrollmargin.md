# IntersectionObserver: scrollMargin property

The **`scrollMargin`** read-only property of the `IntersectionObserver` interface adds a margin to all nested scroll containers within the root element, including the root element if it is a scroll container.

This grows or shrinks the clipping rectangle of the scrollable containers before calculating intersections.
This lets you, for example, adjust the bounds of the scroll container so that the target element is considered visible even if its pixels are not yet displayed in the container's viewport, or to treat the target as partially hidden if an edge is too close to the edge of the container's bounding box.

Note that if the root element is also a scrollable container, then the `scrollMargin` and `rootMargin` are combined to determine the effective bounding rectangle used for calculating intersections with the target.

For more information see [The intersection root and scroll margin](https://developer.mozilla.org/en-US/docs/Web/API/Intersection_Observer_API#the_intersection_root_and_scroll_margin) in the API overview.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/IntersectionObserver/scrollMargin. Licence: CC BY-SA 2.5, code examples CC0.
