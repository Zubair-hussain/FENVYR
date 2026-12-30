# IDBIndex: Instance properties

- `IDBIndex.isAutoLocale` (read-only) (not standard) (deprecated)
  - : Returns a boolean value indicating whether the index had a `locale` value of `auto` specified upon its creation (see the [`options`](https://developer.mozilla.org/en-US/docs/Web/API/IDBObjectStore/createIndex#options) parameter to [`IDBObjectStore.createIndex()`](https://developer.mozilla.org/en-US/docs/Web/API/IDBObjectStore/createIndex).)
- `IDBIndex.locale` (read-only) (not standard) (deprecated)
  - : Returns the locale of the index (for example `en-US`, or `pl`) if it had a `locale` value specified upon its creation (see the [`options`](https://developer.mozilla.org/en-US/docs/Web/API/IDBObjectStore/createIndex#options) parameter to [`IDBObjectStore.createIndex()`](https://developer.mozilla.org/en-US/docs/Web/API/IDBObjectStore/createIndex).)
- `IDBIndex.name`
  - : The name of this index.
- `IDBIndex.objectStore` (read-only)
  - : The name of the object store referenced by this index.
- `IDBIndex.keyPath` (read-only)
  - : The [key path](https://developer.mozilla.org/en-US/docs/Web/API/IndexedDB_API/Basic_Terminology#key_path) of this index. If null, this index is not auto-populated.
- `IDBIndex.multiEntry` (read-only)
  - : Affects how the index behaves when the result of evaluating the index's key path yields an array. If `true`, there is one record in the index for each item in an array of keys. If `false`, then there is one record for each key that is an array.
- `IDBIndex.unique` (read-only)
  - : If `true`, this index does not allow duplicate values for a key.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/IDBIndex. Licence: CC BY-SA 2.5, code examples CC0.
