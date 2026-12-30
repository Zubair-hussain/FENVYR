# super: Syntax

```js
super()
super(arg1)
super(arg1, arg2)
super(arg1, arg2, /* …, */ argN)

super.propertyOnParent
super[expression]
```

### Parameters

- `arg1`, `arg2`, …, `argN`
  - : Each argument to the superclass constructor can be a [spread argument](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Spread_syntax) or an expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 2 (assignment) or above.
- `propertyOnParent`
  - : The [identifier name](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Lexical_grammar#identifiers) of the property to access.
- `expression`
  - : An expression of any [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table). Its value is coerced to a property key (a [string](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String#string_coercion) or symbol).

### Return value

A `super()` call returns the object that becomes `this` in the derived constructor.

The property-access forms produce a reference to the specified property on the prototype chain, with the current `this` as the receiver.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/super. Licence: CC BY-SA 2.5, code examples CC0.
