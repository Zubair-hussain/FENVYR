# no-shadow

Shadowing is the process by which a local variable shares the same name as a variable in its containing scope. For example:

```js
const a = 3;
function b() {
    const a = 10;
}
```

In this case, the variable `a` inside of `b()` is shadowing the variable `a` in the global scope. This can cause confusion while reading the code and it's impossible to access the global variable.

---
Source: ESLint, https://eslint.org/docs/latest/rules/no-shadow. Licence: MIT.
