# IDBObjectStore: Instance properties

- `IDBObjectStore.indexNames` (read-only)
  - : A list of the names of [indexes](https://developer.mozilla.org/en-US/docs/Web/API/IndexedDB_API/Basic_Terminology#index) on objects in this object store.
- `IDBObjectStore.keyPath` (read-only)
  - : The [key path](https://developer.mozilla.org/en-US/docs/Web/API/IndexedDB_API/Basic_Terminology#key_path) of this object store. If this attribute is `null`, the application must provide a key for each modification operation.
- `IDBObjectStore.name`
  - : The name of this object store.
- `IDBObjectStore.transaction` (read-only)
  - : The `IDBTransaction` object to which this object store belongs.
- `IDBObjectStore.autoIncrement` (read-only)
  - : The value of the auto increment flag for this object store.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/IDBObjectStore. Licence: CC BY-SA 2.5, code examples CC0.
