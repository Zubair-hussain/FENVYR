# Range

The **`Range`** interface of the [DOM](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model) represents a range of content in a document. The browser adjusts a range's start and end as the DOM changes, so that it stays matched to the content.

## Constructor

- `Range()`
  - : Returns a `Range` object with the global `Document` as its start and end.

## Instance properties

_Also inherits properties from its parent interface, `AbstractRange`._

- `Range.commonAncestorContainer` (read-only)
  - : Returns the deepest `Node` that contains the `startContainer` and `endContainer` nodes.

## Instance methods

_There are no inherited methods._

- `Range.collapse()`
  - : Collapses the `Range` to one of its boundary points.
- `Range.compareBoundaryPoints()`
  - : Compares the boundary points of the `Range` with another `Range`.
- `Range.compareNode()` (deprecated) (not standard)
  - : Returns a constant representing whether the `Node` is before, after, inside, or surrounding the range.
- `Range.comparePoint()`
  - : Returns -1, 0, or 1 indicating whether the point occurs before, inside, or after the `Range`.
- `Range.cloneContents()`
  - : Returns a `DocumentFragment` copying the nodes of a `Range`.
- `Range.cloneRange()`
  - : Returns a `Range` object with boundary points identical to the cloned `Range`.
- `Range.createContextualFragment()`
  - : Returns a `DocumentFragment` created from a given string of code.
- `Range.deleteContents()`
  - : Removes the contents of a `Range` from the `Document`.
- `Range.detach()` (deprecated)
  - : Does nothing. Kept for compatibility.
- `Range.extractContents()`
  - : Moves contents of a `Range` from the document tree into a `DocumentFragment`.
- `Range.getBoundingClientRect()`
  - : Returns a `DOMRect` object which bounds the entire contents of the `Range`; this would be the union of all the rectangles returned by `range.getClientRects()`.
- `Range.getClientRects()`
  - : Returns a list of `DOMRect` objects that aggregates the results of `Element.getClientRects()` for all the elements in the `Range`.
- `Range.isPointInRange()`
  - : Returns a `boolean` indicating whether the given point is in the `Range`.
- `Range.insertNode()`
  - : Insert a `Node` at the start of a `Range`.
- `Range.intersectsNode()`
  - : Returns a `boolean` indicating whether the given node intersects the `Range`.
- `Range.selectNode()`
  - : Sets the `Range` to contain the `Node` and its contents.
- `Range.selectNodeContents()`
  - : Sets the `Range` to contain the contents of a `Node`.
- `Range.setEnd()`
  - : Sets the end position of a `Range`.
- `Range.setStart()`
  - : Sets the start position of a `Range`.
- `Range.setEndAfter()`
  - : Sets the end position of a `Range` relative to another `Node`.
- `Range.setEndBefore()`
  - : Sets the end position of a `Range` relative to another `Node`.
- `Range.setStartAfter()`
  - : Sets the start position of a `Range` relative to another `Node`.
- `Range.setStartBefore()`
  - : Sets the start position of a `Range` relative to another `Node`.
- `Range.surroundContents()`
  - : Moves content of a `Range` into a new `Node`.
- `Range.toString()`
  - : Returns the text of the `Range`.

## Description

A range can start and end inside text nodes, so it can contain parts of text nodes as well as whole nodes.

You can create a range with the `Range()` constructor or the `Document.createRange()` method. You can also get ranges from the `getRangeAt()` method of the `Selection` object or the `caretRangeFromPoint()` method of the `Document` object.

Updating ranges as the DOM changes has a performance cost. If you only need to mark where some content starts and ends (for example, for a highlight) and don't need it to stay matched to the content, use a `StaticRange` instead. A `StaticRange` has none of the `Range` methods, and can't be passed to methods that expect a `Range`, such as `Selection.addRange()`.

Ranges can be styled with the [CSS Custom Highlight API](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Custom_Highlight_API).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Range. Licence: CC BY-SA 2.5, code examples CC0.
