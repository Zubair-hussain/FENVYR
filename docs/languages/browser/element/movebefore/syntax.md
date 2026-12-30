# Element: moveBefore() method: Syntax

```js
moveBefore(movedNode, referenceNode)
```

### Parameters

- `movedNode`
  - : A `Node` representing the node to be moved. Note that this must be an `Element` or a `CharacterData` node.
- `referenceNode`
  - : A `Node` that `movedNode` will be moved before, or `null`. If the value is `null`, `movedNode` is inserted at the end of the invoking node's child nodes.

### Return value

None (`undefined`).

### Exceptions

- `HierarchyRequestError` `DOMException`
  - : Thrown in any of the following situations:
    - The specified `movedNode` is not part of the DOM, and you are trying to move it inside a node that is part of the DOM, or vice versa.
    - The specified `movedNode` is an ancestor of the Element `moveBefore()` is being called on.
    - You are trying to move `movedNode` between two different documents.
    - The specified `movedNode` is not an `Element` or `CharacterData` node.
- `NotFoundError` `DOMException`
  - : The specified `referenceNode` is not a child of the node you are calling `moveBefore()` on, that is, the node you are trying to move `movedNode` inside.
- `TypeError`
  - : The second argument was not supplied.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/moveBefore. Licence: CC BY-SA 2.5, code examples CC0.
