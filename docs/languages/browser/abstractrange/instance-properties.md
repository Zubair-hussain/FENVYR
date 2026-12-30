# AbstractRange: Instance properties

- `collapsed` (read-only)
  - : A Boolean value which is `true` if the range is _collapsed_. A collapsed range is a range whose start position and end position are the same, resulting in a zero-character-long range.
- `endContainer` (read-only) (deprecated) (not standard)
  - : The `Node` object in which the end of the range, as specified by the `endOffset` property, is located.
- `endOffset` (read-only)
  - : An integer value indicating the offset, in characters, from the beginning of the node's contents to the last character of the range represented by the range object. This value must be less than the length of the `endContainer` node.
- `startContainer` (read-only) (deprecated) (not standard)
  - : The DOM `Node` in which the beginning of the range, as specified by the `startOffset` property, is located.
- `startOffset` (read-only)
  - : An integer value indicating the offset, in characters, from the beginning of the node's contents to the first character of the contents referred to by the range object. This value must be less than the length of the node indicated in `startContainer`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AbstractRange. Licence: CC BY-SA 2.5, code examples CC0.
