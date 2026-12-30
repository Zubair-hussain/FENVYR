# HTMLOptionsCollection

The **`HTMLOptionsCollection`** interface represents a collection of [`<option>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/option) HTML elements (in document order) and offers methods and properties for selecting from the list as well as optionally altering its items. This object is returned only by the `options` property of [select](https://developer.mozilla.org/en-US/docs/Web/API/HTMLSelectElement).

## Instance properties

- `HTMLOptionsCollection.length`
  - : Returns or sets the number of options in the collection.
- `HTMLOptionsCollection.selectedIndex`
  - : The index number of the first selected `<option>` element. The value `-1` indicates no element is selected.

## Instance methods

_This interface inherits the methods of its parent, [`HTMLCollection`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLCollection)._

- `HTMLOptionsCollection.add()`
  - : Appends an `HTMLOptionElement` or `HTMLOptGroupElement` element to the collection of `option` elements or adds it before a specified option.
- `HTMLOptionsCollection.remove()`
  - : Removes the element at the specified index from the options collection.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLOptionsCollection. Licence: CC BY-SA 2.5, code examples CC0.
