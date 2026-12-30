# CaretPosition

The `CaretPosition` interface represents the caret position, an indicator for the text insertion point.
You can get a `CaretPosition` using the `Document.caretPositionFromPoint()` method.

## Instance properties

_This interface doesn't inherit any properties._

- `CaretPosition.offsetNode` (read-only)
  - : Returns a `Node` containing the found node at the caret's position.
- `CaretPosition.offset` (read-only)
  - : Returns a `long` representing the offset of the selection in the caret position node.
    This will be the character offset in a text node or the selected child node's index in an element node.

## Instance methods

- `CaretPosition.getClientRect`
  - : Returns the client rectangle for the caret range.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CaretPosition. Licence: CC BY-SA 2.5, code examples CC0.
