# constructor: Syntax

```js
constructor() { /* … */ }
constructor(argument0) { /* … */ }
constructor(argument0, argument1) { /* … */ }
constructor(argument0, argument1, /* …, */ argumentN) { /* … */ }
```

There are some additional syntax restrictions:

- A non-static class method with the non-computed name `constructor` cannot be a [getter](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Functions/get), [setter](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Functions/set), [async](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/async_function), or [generator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/function*).
- A class cannot have more than one `constructor` method.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Classes/constructor. Licence: CC BY-SA 2.5, code examples CC0.
