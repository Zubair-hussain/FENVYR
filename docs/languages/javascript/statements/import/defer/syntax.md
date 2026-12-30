# import defer: Syntax

```js
import defer * as name from "module-name";
```

- `name`
  - : Name that will refer to the deferred module namespace object. Must be a valid JavaScript identifier.
- `module-name`
  - : The module to import from. Handled the same way as the [`module-name`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import#module-name) in regular `import` declarations.

[Import attributes](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import/with) are also supported, using a `with` clause after the module specifier.

`defer` is not a reserved word. For example, `import defer from "./module.js"` is still a regular default import whose local binding is named `defer`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Statements/import/defer. Licence: CC BY-SA 2.5, code examples CC0.
