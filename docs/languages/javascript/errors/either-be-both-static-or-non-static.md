# SyntaxError: getter and setter for private name #x should either be both static or non-static

The JavaScript exception "mismatched placement" occurs when a private [getter](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Functions/get) and [setter](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Functions/set) are mismatched in whether or not they are `static`.

## Message

```plain
SyntaxError: Identifier '#x' has already been declared (V8-based)
SyntaxError: getter and setter for private name #x should either be both static or non-static (Firefox)
SyntaxError: Cannot declare a private non-static getter if there is a static private setter with used name. (Safari)
```

## Error type

`SyntaxError`

## What went wrong?

Private [getters](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Functions/get) and [setters](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Functions/set) for the same name must either be both `static`, or both non-static. This limitation does not exist for public methods.

## Examples

### Mismatched placement

```js
class Test {
  static set #foo(_) {}
  get #foo() {}
}

// SyntaxError: getter and setter for private name #foo should either be both static or non-static
```

Since `foo` is [private](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Classes/Private_elements), the methods must be either both `static`:

```js
class Test {
  static set #foo(_) {}
  static get #foo() {}
}
```

or non-static:

```js
class Test {
  set #foo(_) {}
  get #foo() {}
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Errors/Either_be_both_static_or_non-static. Licence: CC BY-SA 2.5, code examples CC0.
