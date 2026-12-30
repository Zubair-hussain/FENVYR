# WeakMap: Instance methods

- `WeakMap.prototype.delete()`
  - : Removes the entry specified by the key from this `WeakMap`.
- `WeakMap.prototype.get()`
  - : Returns the value corresponding to the key in this `WeakMap`, or `undefined` if there is none.
- `WeakMap.prototype.getOrInsert()`
  - : Returns the value corresponding to the specified key in this `WeakMap`. If the key is not present, it inserts a new entry with the key and a given default value, and returns the inserted value.
- `WeakMap.prototype.getOrInsertComputed()`
  - : Returns the value corresponding to the specified key in this `WeakMap`. If the key is not present, it inserts a new entry with the key and a default value computed from a given callback, and returns the inserted value.
- `WeakMap.prototype.has()`
  - : Returns a boolean indicating whether an entry with the specified key exists in this `WeakMap` or not.
- `WeakMap.prototype.set()`
  - : Adds a new entry with a specified key and value to this `WeakMap`, or updates an existing entry if the key already exists.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/WeakMap. Licence: CC BY-SA 2.5, code examples CC0.
