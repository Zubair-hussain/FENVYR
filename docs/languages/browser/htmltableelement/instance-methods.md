# HTMLTableElement: Instance methods

_Inherits methods from its parent, `HTMLElement`_.

- `HTMLTableElement.createTHead()`
  - : Creates a `<thead>` element, inserts it before the first element child of the given `<table>` that's neither a `<caption>` nor a `<colgroup>`, or as the last child if no such insertion location is found, and returns it. If the table already has a `<thead>` element child, this method returns the first such child without creating one.
- `HTMLTableElement.deleteTHead()`
  - : Removes the first `<thead>` element child from a given `<table>`, if any.
- `HTMLTableElement.createTFoot()`
  - : Creates a `<tfoot>` element, inserts it as the last child of the given `<table>`, and returns it. If the table already has a `<tfoot>` element child, this method returns the first such child without creating one.
- `HTMLTableElement.deleteTFoot()`
  - : Removes the first `<tfoot>` element child from a given `<table>`, if any.
- `HTMLTableElement.createTBody()`
  - : Creates a `<tbody>` element, inserts it immediately after the last `<tbody>` element child of the given `<table>`, or as the last child if there is no such element, and returns it.
- `HTMLTableElement.createCaption()`
  - : Creates a `<caption>` element, inserts it as the first child of the given `<table>`, and returns it. If the table already has a `<caption>` element child, this method returns the first such child without creating one.
- `HTMLTableElement.deleteCaption()`
  - : Removes the first `<caption>` element child from a given `<table>`, if any.
- `HTMLTableElement.insertRow()`
  - : Creates a `<tr>` element, inserts it at the specified position in the `rows` collection, and returns it. If the `rows` collection is empty and the table also has no `<tbody>` elements, a `<tbody>` element is first created and inserted.
- `HTMLTableElement.deleteRow()`
  - : Removes a specific row (`<tr>`) from a given `<table>`. If `index` is `-1`, the last row is removed.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLTableElement. Licence: CC BY-SA 2.5, code examples CC0.
