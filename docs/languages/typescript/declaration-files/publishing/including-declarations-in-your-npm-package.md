# Publishing: Including declarations in your npm package

If your package has a main `.js` file, you will need to indicate the main declaration file in your `package.json` file as well.
Set the `types` property to point to your bundled declaration file.
For example:

```json
{
  "name": "awesome",
  "author": "Vandelay Industries",
  "version": "1.0.0",
  "main": "./lib/main.js",
  "types": "./lib/main.d.ts"
}
```

Note that the `"typings"` field is synonymous with `types`, and could be used as well.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/declaration-files/Publishing.html. Licence: CC BY 4.0, code MIT.
