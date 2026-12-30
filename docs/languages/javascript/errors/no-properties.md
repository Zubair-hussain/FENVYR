# TypeError: null/undefined has no properties

The JavaScript exception "null (or undefined) has no properties" occurs when you
attempt to access properties of [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null) and `undefined`. They
don't have any.

## Message

```plain
TypeError: Cannot read properties of undefined (reading 'x') (V8-based)
TypeError: Cannot destructure 'x' as it is undefined. (V8-based)
TypeError: Cannot destructure property 'x' of 'y' as it is undefined. (V8-based)
TypeError: null has no properties (Firefox)
TypeError: undefined has no properties (Firefox)
TypeError: undefined is not an object (evaluating 'undefined.x') (Safari)
TypeError: Right side of assignment cannot be destructured (Safari)
```

## Error type

`TypeError`.

## What went wrong?

Both [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null) and `undefined` have no properties you could access. Therefore, you cannot use [property accessors](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Property_accessors) on them, or [destructure](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Destructuring) them.

## Examples

### null and undefined have no properties

```js
null.foo;
// TypeError: null has no properties

undefined.bar;
// TypeError: undefined has no properties
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Errors/No_properties. Licence: CC BY-SA 2.5, code examples CC0.
