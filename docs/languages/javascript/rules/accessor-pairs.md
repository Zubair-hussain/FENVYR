# accessor-pairs

It's a common mistake in JavaScript to create an object with just a setter for a property but never have a corresponding getter defined for it. Without a getter, you cannot read the property, so it ends up not being used.

Here are some examples:

```js
// Bad
const o = {
    set a(value) {
        this.val = value;
    }
};

// Good
const p = {
    set a(value) {
        this.val = value;
    },
    get a() {
        return this.val;
    }
};

```

This rule warns if setters are defined without getters. Using an option `getWithoutSet`, it will warn if you have a getter without a setter also.

---
Source: ESLint, https://eslint.org/docs/latest/rules/accessor-pairs. Licence: MIT.
