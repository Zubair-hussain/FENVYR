# Union types: AMD Module names

By default AMD modules are generated anonymous. This can lead to problems when other tools are used to process the resulting modules like bundlers (e.g. `r.js`).

The new `amd-module name` tag allows passing an optional module name to the compiler:

```ts
//// [amdModule.ts]
///<amd-module name='NamedModule'/>
export class C {}
```

Will result in assigning the name `NamedModule` to the module as part of calling the AMD `define`:

```js
//// [amdModule.js]
define("NamedModule", ["require", "exports"], function(require, exports) {
  var C = (function() {
    function C() {}
    return C;
  })();
  exports.C = C;
});
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 1.4.html. Licence: CC BY 4.0, code MIT.
