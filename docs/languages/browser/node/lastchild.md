# Node: lastChild property

The read-only **`lastChild`** property of the `Node` interface
returns the last child of the node, or `null` if there are no child nodes.

> [!NOTE]
> This property returns any type of node that is the last child of this one.
> It may be a `Text` or a `Comment` node.
> If you want to get the last `Element` that is a child of another element,
> consider using `Element.lastElementChild`.

## Value

A `Node` that is the last child of the node, or `null` if there are no child nodes.

## Example

```js
const tr = document.getElementById("row1");
const cornerTd = tr.lastChild;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Node/lastChild. Licence: CC BY-SA 2.5, code examples CC0.
