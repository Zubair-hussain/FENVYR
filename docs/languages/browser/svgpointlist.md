# SVGPointList

The **`SVGPointList`** interface represents a list of `DOMPoint` objects.

An `SVGPointList` can be designated as read-only, which means that attempts to modify the object will result in an exception being thrown.

An `SVGPointList` object is indexable and can be accessed like an array using [bracket notation](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Property_accessors#bracket_notation). Reading an index is equivalent to calling `getItem()`. Assigning to an index is equivalent to calling `replaceItem()`, including the exceptions it throws.

## Instance properties

- `SVGPointList.length` (read-only)
  - : Returns the number of points in the list.
- `SVGPointList.numberOfItems` (read-only)
  - : Returns the number of points in the list.

## Instance methods

- `SVGPointList.clear()`
  - : Removes all items in the list.
- `SVGPointList.initialize()`
  - : First removes all items in the list, then adds a single value to the list.
- `SVGPointList.getItem()`
  - : Gets an item from the list at a specified position.
- `SVGPointList.insertItemBefore()`
  - : Inserts an element into the list at a specified position.
- `SVGPointList.replaceItem()`
  - : Replaces an item in the list with a new item.
- `SVGPointList.removeItem()`
  - : Removes an item from the list.
- `SVGPointList.appendItem()`
  - : Adds an item to the end of the list.

## Examples

The following example shows an SVG which contains a `<polyline>` with five coordinate pairs. The `points` property returns an `SVGPointList`.

```html
<svg viewBox="-10 -10 120 120" xmlns="http://www.w3.org/2000/svg">
  <polyline
    id="example"
    stroke="black"
    fill="none"
    points="50,0 21,90 98,35 2,35 79,90" />
</svg>
```

```js
const example = document.getElementById("example");
console.log(example.points); // An SVGPointList
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SVGPointList. Licence: CC BY-SA 2.5, code examples CC0.
