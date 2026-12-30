# _UMD_: _Module Plugin_ or _UMD Plugin_

A _module plugin_ changes the shape of another module (either UMD or module).
For example, in Moment.js, `moment-range` adds a new `range` method to the `moment` object.

For the purposes of writing a declaration file, you'll write the same code whether the module being changed is a plain module or UMD module.

### Template

Use the [`module-plugin.d.ts`](/docs/handbook/declaration-files/templates/module-plugin-d-ts.html) template.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/declaration-files/templates/global-plugin.d.ts.html. Licence: CC BY 4.0, code MIT.
