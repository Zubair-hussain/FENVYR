# DataTransfer: Instance methods

- `DataTransfer.addElement()` (experimental) (not standard)
  - : Sets the drag source for the given element. This will be the element on which `drag` and `dragend` events are fired, and not the default target (the node that was dragged). Firefox-specific.
- `DataTransfer.clearData()`
  - : Remove the data associated with a given type. The type argument is optional. If the type is empty or not specified, the data associated with all types is removed. If data for the specified type does not exist, or the data transfer contains no data, this method will have no effect.
- `DataTransfer.getData()`
  - : Retrieves the data for a given type, or an empty string if data for that type does not exist or the data transfer contains no data.
- `DataTransfer.setData()`
  - : Set the data for a given type. If data for the type does not exist, it is added at the end, such that the last item in the types list will be the new format. If data for the type already exists, the existing data is replaced in the same position.
- `DataTransfer.setDragImage()`
  - : Set the image to be used for dragging if a custom one is desired.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DataTransfer. Licence: CC BY-SA 2.5, code examples CC0.
