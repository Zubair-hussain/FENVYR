# object-shorthand

ECMAScript 6 provides a concise form for defining object literal methods and properties. This
syntax can make defining complex object literals much cleaner.

Here are a few common examples using the ES5 syntax:

```js
// properties
const foo = {
    x: x,
    y: y,
    z: z,
};

// methods
const bar = {
    a: function() {},
    b: function() {}
};
```

Now here are ES6 equivalents:

```js
// properties
const foo = {x, y, z};

// methods
const bar = {
    a() {},
    b() {}
};
```

---
Source: ESLint, https://eslint.org/docs/latest/rules/object-shorthand. Licence: MIT.
