# Modules across platforms: Transpilers

Earlier sections mentioned transpilers in passing. They convert certain JavaScript syntaxes to other JavaScript syntaxes. Converting between module formats is, of course, a part of their job. Common transpilers, like [Babel](https://babeljs.io/), [SWC](https://swc.rs/), and [tsc](https://www.typescriptlang.org/), are all capable of taking modules written in native ESM syntax and emitting one of the [aforementioned module formats](#other_module_formats).

For example, take the following source code:

```js
// -- src/square.js --
import * as rectangle from "./rectangle";

export function area(side) {
  return rectangle.area(side, side);
}
```

And run a transpiler to produce CJS. It may output the following:

```js
// -- dist/square.js --
"use strict";
Object.defineProperty(exports, "__esModule", {
  value: true,
});
Object.defineProperty(exports, "area", {
  enumerable: true,
  get: function () {
    return area;
  },
});
const _rectangle = /*#__PURE__*/ _interop_require_wildcard(
  require("./rectangle"),
);
// ... definition for _interop_require_wildcard ...
function area(side) {
  return _rectangle.area(side, side);
}
```

Therefore, while you may feel like you are authoring ESM because you are writing `import` and `export` declarations, unless you configured your transpiler to emit native ESM, you may in fact still be writing CJS code (or some other module format). Transpilers typically work on single files only, preserving the module specifiers as-is. This is why code like `import * as rectangle from "./rectangle"` may still work despite the lack of extensions; it eventually gets compiled to `require("./rectangle")`, which is valid CJS.

The goal of transpilers is that you feel like you are writing native ESM as much as possible if both the target module and the importer module are transpiled. Specifically, most transpilers do not always convert `import rectangle from "./rectangle";` to load the whole `module.exports` object. In the output code above, notice the `__esModule` marker. The marker indicates that this CJS module was produced by transpiling ESM syntax. Most transpilers compile default-imports to read `module.exports.default` (i.e., the value exported by a transpiled `export default` declaration) if this marker is present, and `module.exports` otherwise.

The downside is that if only one side is transpiled while the other side is run in Node's native ESM, you may suddenly see rough edges (as mentioned in [ESM/CJS interop](#esmcjs_interop)). For example, a transpiled `export default` can no longer be imported using default-imports in native ESM.

You need to read the documentation for your transpiler or conduct experiments to understand specific rules about how different kinds of `import` and `export` declarations get transpiled.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Modules/Modules_across_platforms. Licence: CC BY-SA 2.5, code examples CC0.
