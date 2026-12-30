# TypeError: class constructors must be invoked with 'new

The JavaScript exception "class constructors must be invoked with 'new'" occurs when a [class constructor](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Classes) is called without the `new` keyword. All class constructors must be called with `new`.

## Message

```plain
TypeError: Class constructor X cannot be invoked without 'new' (V8-based)
TypeError: Class constructors cannot be invoked without 'new' (V8-based)
TypeError: class constructors must be invoked with 'new' (Firefox)
TypeError: Cannot call a class constructor without |new| (Safari)
```

## Error type

`TypeError`

## What went wrong?

In JavaScript, _calling_ a function without `new` and _constructing_ a function with `new` are two distinct operations, and functions can behave differently depending on how they are called.

Traditionally, JavaScript functions have been used as both constructors and normal functions, and can detect how they were called using [`new.target`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/new.target). However, class constructors are always constructors and cannot be called as normal functions.

## Examples

### Invalid cases

```js
class X {}

X(); // TypeError: class constructors must be invoked with 'new'
```

### Valid cases

```js
class X {}

new X();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Errors/Class_ctor_no_new. Licence: CC BY-SA 2.5, code examples CC0.
