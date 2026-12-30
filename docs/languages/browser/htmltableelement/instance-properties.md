# HTMLTableElement: Instance properties

_Inherits properties from its parent, `HTMLElement`._

- `HTMLTableElement.caption`
  - : An `HTMLTableCaptionElement` representing the first `<caption>` element child of the given `<table>`, or `null` if no such element exists. This property can be assigned, which causes the existing first `<caption>` element child, if any, to be removed, and the given value, if it is not `null`, to be inserted as the first child. If the assigned value is not an `HTMLTableCaptionElement` or `null`, a `TypeError` is thrown.
- `HTMLTableElement.tHead`
  - : An `HTMLTableSectionElement` representing the first `<thead>` element child of the given `<table>`, or `null` if no such element exists. This property can be assigned, which causes the existing first `<thead>` element child, if any, to be removed, and the given value, if it is not `null`, to be inserted immediately before the first element child that's neither a `<caption>` nor a `<colgroup>`, or as the last child if there is no such element. If the assigned value is not an `HTMLTableSectionElement` or `null`, a `TypeError` is thrown; otherwise, if it is not a `<thead>` element or `null`, a `HierarchyRequestError` `DOMException` is thrown.
- `HTMLTableElement.tFoot`
  - : An `HTMLTableSectionElement` representing the first `<tfoot>` element child of the given `<table>`, or `null` if no such element exists. This property can be assigned, which causes the existing first `<tfoot>` element child, if any, to be removed, and the given value, if it is not `null`, to be inserted as the last child. If the assigned value is not an `HTMLTableSectionElement` or `null`, a `TypeError` is thrown; otherwise, if it is not a `<tfoot>` element or `null`, a `HierarchyRequestError` `DOMException` is thrown.
- `HTMLTableElement.rows` (read-only)
  - : Returns a live `HTMLCollection` of all `<tr>` elements that are a child of the given `<table>` element, or a child of one of the table's `<thead>`, `<tbody>`, and `<tfoot>` children. The members of the `<thead>` appear first, followed by members of the `<tbody>` and the table itself, and members of the `<tfoot>` come last, sorted by tree order within each group. The returned object is automatically updated when the `HTMLTableElement` changes.
- `HTMLTableElement.tBodies` (read-only)
  - : Returns a live `HTMLCollection` of all `<tbody>` element children of the given `<table>`. The returned object is automatically updated when the `HTMLTableElement` changes.

### Obsolete Properties

> [!WARNING]
> The following properties are obsolete. You should avoid using them.

- `HTMLTableElement.align` (deprecated)
  - : A string containing an enumerated value reflecting the [`align`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/table#align) attribute. It indicates the alignment of the element's contents with respect to the surrounding context. The possible values are `"left"`, `"right"`, and `"center"`.
- `HTMLTableElement.bgColor` (deprecated)
  - : A string containing the background color of the cells. It reflects the obsolete [`bgColor`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/table#bgcolor) attribute.
- `HTMLTableElement.border` (deprecated)
  - : A string containing the width in pixels of the border of the table. It reflects the obsolete [`border`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/table#border) attribute.
- `HTMLTableElement.cellPadding` (deprecated)
  - : A string containing the width in pixels of the horizontal and vertical space between cell content and cell borders. It reflects the obsolete [`cellpadding`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/table#cellpadding) attribute.
- `HTMLTableElement.cellSpacing` (deprecated)
  - : A string containing the width in pixels of the horizontal and vertical separation between cells. It reflects the obsolete [`cellspacing`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/table#cellspacing) attribute.
- `HTMLTableElement.frame` (deprecated)
  - : A string containing the type of the external borders of the table. It reflects the obsolete [`frame`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/table#frame) attribute and can take one of the following values: `"void"`, `"above"`, `"below"`, `"hsides"`, `"vsides"`, `"lhs"`, `"rhs"`, `"box"`, or `"border"`.
- `HTMLTableElement.rules` (deprecated)
  - : A string containing the type of the internal borders of the table. It reflects the obsolete [`rules`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/table#rules) attribute and can take one of the following values: `"none"`, `"groups"`, `"rows"`, `"cols"`, or `"all"`.
- `HTMLTableElement.summary` (deprecated)
  - : A string containing a description of the purpose or the structure of the table. It reflects the obsolete [`summary`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/table#summary) attribute.
- `HTMLTableElement.width` (deprecated)
  - : A string containing the length in pixels or in percentage of the desired width of the entire table. It reflects the obsolete [`width`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/table#width) attribute.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLTableElement. Licence: CC BY-SA 2.5, code examples CC0.
