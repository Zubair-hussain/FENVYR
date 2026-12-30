# Type Checking JavaScript Files: Var-args parameter declaration inferred from use of arguments

A function whose body has a reference to the `arguments` reference is implicitly considered to have a var-arg parameter (i.e. `(...arg: any[]) => any`). Use JSDoc var-arg syntax to specify the type of the arguments.

```js
/** @param {...number} args */
function sum(/* numbers */) {
  var total = 0;
  for (var i = 0; i < arguments.length; i++) {
    total += arguments[i];
  }
  return total;
}
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/javascript/Type Checking JavaScript Files.html. Licence: CC BY 4.0, code MIT.
