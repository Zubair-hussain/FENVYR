# JavaScript modules: Module metadata

Scripts are executed in the global context, so they can get information about their environment with global variables, such as `Window.document` or `Window.location`. Each module also has its own execution context which is accessed via a module-specific [`import.meta`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/import.meta) object. The properties of this object are defined by the host environment; the core language spec does not define any properties. See [Using modules on the web](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules/Modules_on_the_web#the_import.meta_object) for information about browsers, and [Modules across platforms](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules/Modules_across_platforms) for information about Node.js, bundlers, and more.

Just as an example, in most web-like environments (browsers, Node.js, bundlers, etc.), `import.meta.url` provides the module's URL, which you can use to locate a resource relative to the module:

```js
// -- modules/getColors.js --
const colorsURL = new URL("../data/colors.json", import.meta.url);
```

This keeps the resource URL relative to `getColors.js` even when the module is imported from a page or module in another directory.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Modules. Licence: CC BY-SA 2.5, code examples CC0.
