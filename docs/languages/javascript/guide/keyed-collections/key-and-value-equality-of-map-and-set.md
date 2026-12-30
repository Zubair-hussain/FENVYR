# Keyed collections: Key and value equality of Map and Set

Both the key equality of `Map` objects and the value equality of `Set` objects are based on the [SameValueZero algorithm](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Equality_comparisons_and_sameness#same-value-zero_equality):

- Equality works like the identity comparison operator `===`.
- `-0` and `+0` are considered equal.
- `NaN` is considered equal to itself (contrary to `===`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Keyed_collections. Licence: CC BY-SA 2.5, code examples CC0.
