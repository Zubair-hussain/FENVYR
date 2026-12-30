# import source: Syntax

```js
import source x from "module-name";
```

- `x`
  - : Name that will refer to the module source object. Must be a valid JavaScript identifier.
- `module-name`
  - : The module to import from. Handled the same way as the [`module-name`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import#module-name) in regular `import` declarations.

[Import attributes](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import/with) are also supported, using a `with` clause after the module specifier.

`source` is not a reserved word. For example, `import source from "./module.js"` is still a regular default import whose local binding is named `source`.

### Exceptions

- `SyntaxError`
  - : Thrown if the target module does not support source phase imports.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Statements/import/source. Licence: CC BY-SA 2.5, code examples CC0.
