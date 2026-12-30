# delete: Syntax

```js
delete expression
```

### Parameters

- `expression`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 14 (prefix operators) or above, subject to the [restrictions below](#description). Generally, only [property accessors](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Property_accessors) lead to meaningful behaviors.

### Return value

`true` for all cases except when the property is an [own](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Object/hasOwn) [non-configurable](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Object/defineProperty#configurable_attribute) property, in which case `false` is returned in non-strict mode.

### Exceptions

- `TypeError`
  - : Thrown in [strict mode](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Strict_mode) if the property is an own non-configurable property.
- `ReferenceError`
  - : Thrown if `object` is [`super`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/super).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/delete. Licence: CC BY-SA 2.5, code examples CC0.
