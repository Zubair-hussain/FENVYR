# new: Syntax

```js
new constructor
new constructor()
new constructor(arg1)
new constructor(arg1, arg2)
new constructor(arg1, arg2, /* …, */ argN)
```

### Parameters

- `constructor`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 17 (access and call) or above. When the argument list is omitted, precedence 16 (`new` without arguments) is also allowed. The result must be a constructor. Usually an identifier, a [property access](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Property_accessors), or a function/class literal expression (the IIFE pattern). [Optional chaining](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Optional_chaining) and function calls are not allowed: `new x?.y()` is a syntax error while `new x()()` is seen as `(new x())()`; you can explicitly parenthesize them as `new (x?.y)()` and `new (x())()` to work around the issue.
- `arg1`, `arg2`, …, `argN`
  - : Each argument can be a [spread argument](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Spread_syntax) or an expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 2 (assignment) or above. `new Foo` is equivalent to `new Foo()`, i.e., if no argument list is specified, `Foo` is called without arguments.

### Return value

The object returned by `constructor`, or the newly constructed instance if `constructor` does not return an object.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/new. Licence: CC BY-SA 2.5, code examples CC0.
