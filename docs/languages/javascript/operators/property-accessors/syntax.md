# Property accessors: Syntax

```js
object.propertyName
object[expression]
object.#privateProperty
```

### Parameters

- `object`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 17 (access and call) or above whose property is accessed.
- `propertyName`
  - : The [identifier name](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Lexical_grammar#identifiers) of the property to access.
- `expression`
  - : An expression of any [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table). Its value is coerced to a property key (a [string](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String#string_coercion) or symbol).
- `#privateProperty`
  - : A [private element identifier](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Classes/Private_elements) declared in an enclosing class.

### Return value

A reference to the specified property or private element. Reading the reference gives its value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/Property_accessors. Licence: CC BY-SA 2.5, code examples CC0.
