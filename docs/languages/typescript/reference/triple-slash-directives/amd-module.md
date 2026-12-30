# Triple-Slash Directives: /// <amd-module />

> Applies to TypeScript 6.0 and below.

By default AMD modules are generated anonymous.
This can lead to problems when other tools are used to process the resulting modules, such as bundlers (e.g. `r.js`).

The `amd-module` directive allows passing an optional module name to the compiler:

### amdModule.ts

```ts
/// <amd-module name="NamedModule"/>
export class C {}
```

Will result in assigning the name `NamedModule` to the module as part of calling the AMD `define`:

### amdModule.js

```js
define("NamedModule", ["require", "exports"], function (require, exports) {
  var C = (function () {
    function C() {}
    return C;
  })();
  exports.C = C;
});
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Triple-Slash Directives.html. Licence: CC BY 4.0, code MIT.
