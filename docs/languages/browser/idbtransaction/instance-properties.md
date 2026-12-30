# IDBTransaction: Instance properties

- `IDBTransaction.db` (read-only)
  - : The database connection with which this transaction is associated.
- `IDBTransaction.durability` (read-only)
  - : Returns the durability hint the transaction was created with.
- `IDBTransaction.error` (read-only)
  - : Returns a `DOMException` indicating the type of error that occurred when there is an unsuccessful transaction. This property is `null` if the transaction is not finished, is finished and successfully committed, or was aborted with the `IDBTransaction.abort()` function.
- `IDBTransaction.mode` (read-only)
  - : The mode for isolating access to data in the object stores that are in the scope of the transaction. The default value is `readonly`.
- `IDBTransaction.objectStoreNames` (read-only)
  - : Returns a `DOMStringList` of the names of `IDBObjectStore` objects associated with the transaction.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/IDBTransaction. Licence: CC BY-SA 2.5, code examples CC0.
