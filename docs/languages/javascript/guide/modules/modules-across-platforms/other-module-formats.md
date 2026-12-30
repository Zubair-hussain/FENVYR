# Modules across platforms: Other module formats

ECMAScript modules (ESM) were standardized and implemented almost 20 years after the birth of JavaScript. By that time most applications were already complicated enough to need module systems, so various alternatives have been implemented by runtimes and bundlers.

In essence, every module system needs three parts:

- The module code, with its own scope to encapsulate variables, such as a wrapper function.
- Some protocol for letting the module declare its exports.
- An importing mechanism to identify another module and access its exports.

### CommonJS

Node.js popularized the [CommonJS](https://nodejs.org/api/modules.html) system. In Node.js's implementation of CommonJS, each module is implicitly wrapped in a function. This function passes five things into the module scope: `exports`, `module`, `require`, `__dirname`, and `__filename`. Each module's exported value is a single JavaScript value contained in `module.exports`. You can obtain this value by calling `require()` with the module's ID.

```js
// -- rectangle.cjs --
module.exports = {
  area: (a, b) => a * b,
};
```

```js
// -- square.cjs --
const rectangle = require("./rectangle.cjs");
// `rectangle` contains the `module.exports` object of rectangle.cjs

module.exports = {
  area: (side) => rectangle.area(side, side),
};
```

Unlike ESM which leaves [specifier resolution](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules/Modules_on_the_web#module_specifiers_on_the_web) entirely host-defined, CommonJS defines [some semantics](https://wiki.commonjs.org/wiki/Modules/1.1.1#Module_Identifiers) for the module ID. It defines that relative IDs, starting with `.` or `..`, should be resolved relative to the current module, while top-level IDs starting with neither should be resolved relative to some "module name space root". Node.js picks up where the CommonJS spec left off and defines a [formal resolution algorithm](https://nodejs.org/api/modules.html#all-together), which is used as the basis for resolution by many tools that recognize CJS, including bundlers and TypeScript. Most notably, the resolution logic of Node.js defines the `node_modules` folder and how to import paths pointing to directories (it uses the directory's `package.json` or `index.js`).

### AMD

CommonJS works well in Node.js, but it's synchronous, which is detrimental for browsers because loading dependencies may involve network requests. [Asynchronous Module Definition (AMD)](https://github.com/amdjs/amdjs-api/blob/master/AMD.md) is more popular in browsers because its imports are asynchronous. In AMD, each module calls `define()` with an array of dependency IDs and a factory function. The loader resolves the dependencies before calling the factory, passing their exported values as arguments in the same order. The factory can return a value to export from the module.

```js
// -- rectangle.js --
define([], function () {
  return {
    area: (a, b) => a * b,
  };
});
```

```js
// -- square.js --
define(["./rectangle"], function (rectangle) {
  // `rectangle` contains the value returned by rectangle.js's factory
  return {
    area: (side) => rectangle.area(side, side),
  };
});
```

The `define()` function is provided by an AMD loader, such as [RequireJS](https://requirejs.org/docs/api.html), rather than by the runtime (browsers don't natively understand AMD). AMD supports relative and top-level module IDs, similar to CommonJS. How these IDs map to files depends on the loader and its configuration. For example, RequireJS normally resolves top-level IDs against a configured `baseUrl` and adds the `.js` extension, so module IDs usually omit it.

### UMD

Before ESM, there was already the desire to make modules cross-platform! [Universal Module Definition (UMD)](https://github.com/umdjs/umd) is a set of wrapper patterns that allow the same file to work with different module systems. A typical UMD wrapper checks for an AMD loader, then for a CommonJS environment, and otherwise exposes the module as a global variable. Each branch uses the same factory function to create the module's exported value.

```js
// -- rectangle.js --
(function (root, factory) {
  if (typeof define === "function" && define.amd) {
    define([], factory);
  } else if (typeof module === "object" && module.exports) {
    module.exports = factory();
  } else {
    root.rectangle = factory();
  }
})(globalThis, function () {
  return {
    area: (a, b) => a * b,
  };
});
```

```js
// -- square.js --
(function (root, factory) {
  if (typeof define === "function" && define.amd) {
    define(["./rectangle"], factory);
  } else if (typeof module === "object" && module.exports) {
    module.exports = factory(require("./rectangle.js"));
  } else {
    root.square = factory(root.rectangle);
  }
})(globalThis, function (rectangle) {
  return {
    area: (side) => rectangle.area(side, side),
  };
});
```

Now this same file can be imported in both Node.js running CommonJS and browsers running AMD, without any modification to the source code. In the global-variable branch, you must load the dependencies yourself, in the correct order, just like [good old global scripts](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules#whats_a_module).

UMD does not define its own dependency resolution rules; it's handled by the AMD/CommonJS branches. People rarely hand-write UMD; it is usually generated by [bundlers](#bundlers) and [transpilers](#transpilers).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Modules/Modules_across_platforms. Licence: CC BY-SA 2.5, code examples CC0.
