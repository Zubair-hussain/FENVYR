# DOMRectList

The **`DOMRectList`** interface represents a collection of `DOMRect` objects, typically used to hold the rectangles associated with a particular element, like bounding boxes returned by methods such as `getClientRects()`. It provides access to each rectangle in the list via its index, along with a `length` property that indicates the total number of rectangles in the list.

> [!NOTE]
> `DOMRectList` exists for compatibility with legacy Web content and is not recommended to be used when creating new APIs.

## Instance properties

- `DOMRectList.length` (read-only)
  - : A read-only property that returns the total number of `DOMRect` objects in the `DOMRectList`.

## Instance methods

- `DOMRectList.item`
  - : Returns the `DOMRect` object at the specified index. If the `index` is out of range, it returns `null`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DOMRectList. Licence: CC BY-SA 2.5, code examples CC0.
