# DataTransfer: Instance properties

- `DataTransfer.dropEffect`
  - : Gets the type of drag-and-drop operation currently selected or sets the operation to a new type. The value must be `none`, `copy`, `link` or `move`.
- `DataTransfer.effectAllowed`
  - : Provides all of the types of operations that are possible. Must be one of `none`, `copy`, `copyLink`, `copyMove`, `link`, `linkMove`, `move`, `all` or `uninitialized`.
- `DataTransfer.files` (read-only)
  - : Contains a list of all the local files available on the data transfer. If the drag operation doesn't involve dragging files, this property is an empty list.
- `DataTransfer.items` (read-only)
  - : Gives a `DataTransferItemList` object which is a list of all of the drag data.
- `DataTransfer.types` (read-only)
  - : An array of strings giving the formats that were set in the `dragstart` event.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DataTransfer. Licence: CC BY-SA 2.5, code examples CC0.
