# _UMD_: _Global Plugin_

A _global plugin_ is global code that changes the shape of some global.
As with _global-modifying modules_, these raise the possibility of runtime conflict.

For example, some libraries add new functions to `Array.prototype` or `String.prototype`.

### Identifying global plugins

Global plugins are generally easy to identify from their documentation.

You'll see examples that look like this:

```js
var x = "hello, world";
// Creates new methods on built-in types
console.log(x.startsWithHello());

var y = [1, 2, 3];
// Creates new methods on built-in types
console.log(y.reverseAndSort());
```

### Template

Use the [`global-plugin.d.ts`](/docs/handbook/declaration-files/templates/global-plugin-d-ts.html) template.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/declaration-files/templates/global-plugin.d.ts.html. Licence: CC BY 4.0, code MIT.
