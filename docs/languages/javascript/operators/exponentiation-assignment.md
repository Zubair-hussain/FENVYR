# Exponentiation assignment (**=)

The **exponentiation assignment (`**=`)** operator performs [exponentiation](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Exponentiation) on the two operands and assigns the result to the left operand.

```js
let a = 3;

console.log((a **= 2));
// Expected output: 9

console.log((a **= 0));
// Expected output: 1

console.log((a **= 'hello'));
// Expected output: NaN
```

## Syntax

```js
x **= y
```

### Parameters

- `x`
  - : A valid assignment target, such as an [identifier](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Lexical_grammar#identifiers) or a [property accessor](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Property_accessors). Its current value is coerced to [a number or a BigInt](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Data_structures#numeric_coercion).
- `y`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 2 (assignment) or above. Its value is coerced to [a number or a BigInt](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Data_structures#numeric_coercion).

### Return value

The number or BigInt produced by [`x ** y`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Exponentiation) using the original value of `x`.

## Description

`x **= y` is equivalent to `x = x ** y`, except that the expression `x` is only evaluated once.

## Examples

### Exponentiation assignment using numbers

```js
let bar = 5;
bar **= 2; // 25
```

Other non-BigInt values are coerced to numbers:

```js
let baz = 5;
baz **= "foo"; // NaN
```

### Exponentiation assignment using BigInts

```js
let foo = 3n;
foo **= 2n; // 9n
foo **= 1; // TypeError: Cannot mix BigInt and other types, use explicit conversions
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/Exponentiation_assignment. Licence: CC BY-SA 2.5, code examples CC0.
