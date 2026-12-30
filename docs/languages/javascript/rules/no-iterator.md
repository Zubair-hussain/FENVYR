# no-iterator

The `__iterator__` property was a non-standard SpiderMonkey extension to JavaScript that could be used to create custom iterators compatible with the `for...in` and `for each...in` constructs. It was never part of ECMAScript, and it has been removed from all JavaScript engines, so code that relies on it no longer works. Here's an example of how it used to work:

```js
Foo.prototype.__iterator__ = function() {
    return new FooIterator(this);
}
```

Use the standard iteration protocols instead: define a `[Symbol.iterator]` method (or a generator) and iterate with `for...of`.

## Rule Details

This rule reports member access to the `__iterator__` property, whether it is read or assigned.

Examples of **incorrect** code for this rule:

```js
/*eslint no-iterator: "error"*/

Foo.prototype.__iterator__ = function() {
    return new FooIterator(this);
};

foo.__iterator__ = function () {};

foo["__iterator__"] = function () {};

const iterator = foo.__iterator__;
```

Examples of **correct** code for this rule:

```js
/*eslint no-iterator: "error"*/

Foo.prototype[Symbol.iterator] = function* () {
    yield* this.items;
};

for (const item of foo) {
    console.log(item);
}

const __iterator__ = foo; // A variable named `__iterator__` is not the `__iterator__` property.
```

## Options

This rule has no options.

## When Not To Use It

If your code uses a property named `__iterator__` for an unrelated purpose and you don't want to rename it, you can turn this rule off.

---
Source: ESLint, https://eslint.org/docs/latest/rules/no-iterator. Licence: MIT.
