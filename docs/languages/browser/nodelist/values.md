# NodeList: values() method

The **`NodeList.values()`** method returns an
`iterator` allowing you to go through all values contained
in this object. The values are `Node` objects.

## Syntax

```js
values()
```

### Parameters

None.

### Return value

Returns an `iterator`.

## Example

```js
const node = document.createElement("div");
const kid1 = document.createElement("p");
const kid2 = document.createTextNode("hey");
const kid3 = document.createElement("span");

node.appendChild(kid1);
node.appendChild(kid2);
node.appendChild(kid3);

const list = node.childNodes;

// Using for...of
for (const value of list.values()) {
  console.log(value);
}
```

The result is:

```plain
<p>
#text "hey"
<span>
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/NodeList/values. Licence: CC BY-SA 2.5, code examples CC0.
