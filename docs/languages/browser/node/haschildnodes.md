# Node: hasChildNodes() method

The **`hasChildNodes()`** method of the `Node` interface
returns a boolean value indicating
whether the given `Node` has [child nodes](https://developer.mozilla.org/en-US/docs/Web/API/Node/childNodes) or not.

## Syntax

```js
hasChildNodes()
```

### Parameters

None.

### Return value

A boolean value that is `true` if the node has child nodes, and
`false` otherwise.

## Example

```js
let foo = document.getElementById("foo");

if (foo.hasChildNodes()) {
  // Do something with 'foo.childNodes'
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Node/hasChildNodes. Licence: CC BY-SA 2.5, code examples CC0.
