# Map: Instance methods

- `Map.prototype.clear()`
  - : Removes all key-value pairs from the `Map` object.
- `Map.prototype.delete()`
  - : Removes the entry specified by the key from this `Map`.
- `Map.prototype.entries()`
  - : Returns a new Iterator object that contains a two-member array of `[key, value]` for each element in the `Map` object in insertion order.
- `Map.prototype.forEach()`
  - : Calls `callbackFn` once for each key-value pair present in the `Map` object, in insertion order. If a `thisArg` parameter is provided to `forEach`, it will be used as the `this` value for each callback.
- `Map.prototype.get()`
  - : Returns the value corresponding to the key in this `Map`, or `undefined` if there is none.
- `Map.prototype.getOrInsert()`
  - : Returns the value corresponding to the specified key in this `Map`. If the key is not present, it inserts a new entry with the key and a given default value, and returns the inserted value.
- `Map.prototype.getOrInsertComputed()`
  - : Returns the value corresponding to the specified key in this `Map`. If the key is not present, it inserts a new entry with the key and a default value computed from a given callback, and returns the inserted value.
- `Map.prototype.has()`
  - : Returns a boolean indicating whether an entry with the specified key exists in this `Map` or not.
- `Map.prototype.keys()`
  - : Returns a new Iterator object that contains the keys for each element in the `Map` object in insertion order.
- `Map.prototype.set()`
  - : Adds a new entry with a specified key and value to this `Map`, or updates an existing entry if the key already exists.
- `Map.prototype.values()`
  - : Returns a new Iterator object that contains the values for each element in the `Map` object in insertion order.
- [`Map.prototype[Symbol.iterator]()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Map/Symbol.iterator)
  - : Returns a new Iterator object that contains a two-member array of `[key, value]` for each element in the `Map` object in insertion order.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Map. Licence: CC BY-SA 2.5, code examples CC0.
