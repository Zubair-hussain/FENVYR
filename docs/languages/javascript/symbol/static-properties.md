# Symbol: Static properties

The static properties are all well-known Symbols. In these Symbols' descriptions, we will use language like "`Symbol.hasInstance` is a method determining…", but bear in mind that this is referring to the semantic of an object's method having this Symbol as the method name (because well-known Symbols act as "protocols"), not describing the value of the Symbol itself.

- `Symbol.asyncDispose`
  - : A method that disposes resources of the object asynchronously when the object goes out of scope. Used by the [`await using`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/await_using) declaration.
- `Symbol.asyncIterator`
  - : A method that returns the default AsyncIterator for an object. Used by [`for await...of`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/for-await...of).
- `Symbol.dispose`
  - : A method that disposes resources of the object when the object goes out of scope. Used by the [`using`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/using) declaration.
- `Symbol.hasInstance`
  - : A method determining if a constructor object recognizes an object as its instance. Used by `instanceof`.
- `Symbol.isConcatSpreadable`
  - : A Boolean value indicating if an object should be flattened to its array elements. Used by `Array.prototype.concat()`.
- `Symbol.iterator`
  - : A method returning the default iterator for an object. Used by [`for...of`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/for...of).
- `Symbol.match`
  - : A method that matches against a string, also used to determine if an object may be used as a regular expression. Used by `String.prototype.match()`.
- `Symbol.matchAll`
  - : A method that returns an iterator, that yields matches of the regular expression against a string. Used by `String.prototype.matchAll()`.
- `Symbol.replace`
  - : A method that replaces matched substrings of a string. Used by `String.prototype.replace()`.
- `Symbol.search`
  - : A method that returns the index within a string that matches the regular expression. Used by `String.prototype.search()`.
- `Symbol.species`
  - : A constructor function that is used to create derived objects.
- `Symbol.split`
  - : A method that splits a string at the indices that match a regular expression. Used by `String.prototype.split()`.
- `Symbol.toPrimitive`
  - : A method converting an object to a primitive value.
- `Symbol.toStringTag`
  - : A string value used for the default description of an object. Used by `Object.prototype.toString()`.
- `Symbol.unscopables`
  - : An object value of whose own and inherited property names are excluded from the [`with`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/with) environment bindings of the associated object.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Symbol. Licence: CC BY-SA 2.5, code examples CC0.
