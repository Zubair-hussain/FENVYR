# JavaScript modules: Importing a module for its side effects

Sometimes you want to run a module's initialization code without importing any of its exports, for example, to install a polyfill. Use an import with only a module specifier:

```js
import "./modules/polyfills.js";
```

See the [`import` reference](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import#import_a_module_for_its_side_effects_only) for more information.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Modules. Licence: CC BY-SA 2.5, code examples CC0.
