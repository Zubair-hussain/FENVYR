# IDBIndex: Instance methods

Inherits from: [EventTarget](https://developer.mozilla.org/en-US/docs/Web/API/EventTarget)

- `IDBIndex.count()`
  - : Returns an `IDBRequest` object and, in a separate thread, returns the number of records within a key range.
- `IDBIndex.get()`
  - : Returns an `IDBRequest` object and, in a separate thread, finds either the value in the referenced object store that corresponds to the given key or the first corresponding value, if `key` is an `IDBKeyRange`.
- `IDBIndex.getKey()`
  - : Returns an `IDBRequest` object and, in a separate thread, finds either the given key or the primary key, if `key` is an `IDBKeyRange`.
- `IDBIndex.getAll()`
  - : Returns an `IDBRequest` object and, in a separate thread, finds all matching values in the referenced object store that correspond to the given key or are in range, if `key` is an `IDBKeyRange`.
- `IDBIndex.getAllKeys()`
  - : Returns an `IDBRequest` object and, in a separate thread, finds all matching keys in the referenced object store that correspond to the given key or are in range, if `key` is an `IDBKeyRange`.
- `IDBIndex.getAllRecords()`
  - : Returns an `IDBRequest` object and, in a separate thread, finds all matching records in the referenced object store (including index keys, primary keys, and values) that correspond to the given key or are in range, if `key` is an `IDBKeyRange`.
- `IDBIndex.openCursor()`
  - : Returns an `IDBRequest` object and, in a separate thread, creates a [cursor](https://developer.mozilla.org/en-US/docs/Web/API/IndexedDB_API/Basic_Terminology#cursor) over the specified key range.
- `IDBIndex.openKeyCursor()`
  - : Returns an `IDBRequest` object and, in a separate thread, creates a cursor over the specified key range, as arranged by this index.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/IDBIndex. Licence: CC BY-SA 2.5, code examples CC0.
