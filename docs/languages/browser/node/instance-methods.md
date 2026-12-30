# Node: Instance methods

_In addition to the methods below, `Node` inherits methods from its parent, `EventTarget`._

- `Node.appendChild()`
  - : Adds the specified `childNode` argument as the last child to the current node.
    If the argument referenced an existing node on the DOM tree, the node will be detached
    from its current position and attached at the new position.
- `Node.cloneNode()`
  - : Clone a `Node`, and optionally, all of its contents. By default, it
    clones the content of the node.
- `Node.compareDocumentPosition()`
  - : Compares the position of the current node against another node in any other document.
- `Node.contains()`
  - : Returns `true` or `false` value indicating whether or not a node is a
    descendant of the calling node.
- `Node.getRootNode()`
  - : Returns the context object's root which optionally includes the shadow root if it is available.
- `Node.hasChildNodes()`
  - : Returns a boolean value indicating whether or not the element has any child nodes.
- `Node.insertBefore()`
  - : Inserts a `Node` before the reference node as a child of a specified
    parent node.
- `Node.isDefaultNamespace()`
  - : Accepts a namespace URI as an argument and returns a boolean value with a
    value of `true` if the namespace is the default namespace on the given node
    or `false` if not.
- `Node.isEqualNode()`
  - : Returns a boolean value which indicates whether or not two nodes are of the
    same type and all their defining data points match.
- `Node.isSameNode()`
  - : Returns a boolean value indicating whether or not the two nodes are
    the same (that is, they reference the same object).
- `Node.lookupPrefix()`
  - : Returns a string containing the prefix for a given namespace URI,
    if present, and `null` if not. When multiple prefixes are possible, the
    result is implementation-dependent.
- `Node.lookupNamespaceURI()`
  - : Accepts a prefix and returns the namespace URI associated with it on the given node
    if found (and `null` if not). Supplying `null` for the prefix
    will return the default namespace.
- `Node.normalize()`
  - : Clean up all the text nodes under this element (merge adjacent, remove empty).
- `Node.removeChild()`
  - : Removes a child node from the current element, which must be a child of the current
    node.
- `Node.replaceChild()`
  - : Replaces one child `Node` of the current one with the second one given
    in parameter.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Node. Licence: CC BY-SA 2.5, code examples CC0.
