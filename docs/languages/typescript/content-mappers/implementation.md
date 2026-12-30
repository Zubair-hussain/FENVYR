# Implementing content mappers

A content mapper is a child process spawned by the TypeScript compiler that receives and responds to JSON-RPC messages over STDIO.
It can be implemented in any language, but must be provided as a Node.js package with a `package.json` specifying how to launch it:

`package.json`:
```jsonc
{
  "name": "@vue/content-mapper",
  "version": "1.0.0",
  "typescript": {
    "contentMapper": {
      "exec": ["node", "dist/server.js"],
      "compilerOptions": ["module", "jsx", "jsxImportSource"],
      "extensions": [".vue"],
      "dynamicConfig": true
    }
  }
}
```
The `package.json` of the content mapper package must specify a `typescript` top-level field with a nested `contentMapper` field describing how to spawn the content mapper process (`exec`), which TypeScript compiler options can affect the content mapper's behavior (`compilerOptions`), and optionally, which file extensions are supported by default (`extensions`).
We'll call that configuration the content mapper's **manifest**.

A mapper that reads additional project-specific configuration from external sources beyond the specified compiler options must additionally declare `dynamicConfig: true`.
For more details, see [`openProject` requests](#openproject).

In addition to the options above, a content mapper manifest can optionally specify a mapping of output extensions:

```jsonc
{
  "name": "ember-content-mapper",
  "typescript": {
    "contentMapper": {
      "exec": ["node", "server.js"],
      "outputExtensions": {
        ".gts": ".js"
      }
    }
  }
}
```

This is useful when the original content mapped files will be emitted to a different format, rather than being left as-is.
In the example above, the `.gts` files are Ember components that Ember will emit to `.js` files.
With this information, TypeScript emits declaration files with the correct file extensions (i.e. `Component.gts` -> `Component.d.ts` instead of `Component.d.gts.ts`).
Relative imports of `.gts` files will also be emitted as `.js` imports (i.e. `import ... from "./Component.gts"` -> `import ... from "./Component.js"`) and therefore will resolve to the correct `.js` files; this is achieved by the TypeScript `--rewriteRelativeImportExtensions` flag, which is mandatory for projects using content mappers that specify output extensions.
For more details, see [the implementation PR](https://github.com/microsoft/TypeScript/pull/64581).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/content-mappers/Implementation.html. Licence: CC BY 4.0, code MIT.
