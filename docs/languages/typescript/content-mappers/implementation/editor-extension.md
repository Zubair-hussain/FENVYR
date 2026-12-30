# Implementing content mappers: Editor extension

If you implement a content mapper and you want to support editors like VS Code, you should very likely also implement a companion editor extension for it.
To understand why, consider what happens when a user opens VS Code, and then opens a single `.vue` file.
At this point, the TypeScript extension isn't running yet, and VS Code doesn't know it should activate it, even if that `.vue` file belongs to a TypeScript project configured with a Vue content mapper; typically VS Code will only activate the TypeScript extension once a TypeScript file is opened.

To address this problem, you can implement an extension that tells VS Code to activate the TypeScript extension when a file supported by your content mapper is opened and your extension is activated:

```ts
const extension = vscode.extensions.getExtension("TypeScriptTeam.native-preview");
const tsAPI = await extension?.activate();

const registration = tsAPI?.registerContentMappers(
    "publisher.vue-language-features",
    [{ extensions: [".vue"] }],
);
```

This will activate the TypeScript extension, and TypeScript will inspect matching open documents and discover configured projects that provide a content mapper for them.

Your extension should also provide content mapper support for inferred projects (as opposed to configured projects).
Imagine the user opens, for example, a `.vue` file that doesn't belong to a configured TypeScript project: TypeScript won't know how to invoke your content mapper for that file and won't include it in the inferred project.
Your extension can register a content mapper contribution for inferred projects:

```ts
const registration = tsAPI?.registerContentMappers(
    "publisher.vue-language-features",
    [{
        extensions: [".vue"],
        inferredProjectContribution: {
            options: { strictTemplates: true }, // corresponds to tsconfig.json contentMappers options
            manifest: {                         // corresponds to a content mapper's package.json
                name: "@vue/content-mapper",
                version: "1.0.0",
                exec: [process.execPath, mapperEntryPoint],
                cwd: extension.extensionUri,
                compilerOptions: ["module", "jsx", "jsxImportSource"],
                dynamicConfig: true,
            },
        },
    }],
);
```

If your content mapper also accepts options in a project's tsconfig, your extension should also contribute a JSON schema for those options:

`content-mapper-extension/package.json`:
```jsonc
{
  // ...
  "contributes": {
    "jsonValidation": [{
      "fileMatch": [
        "tsconfig.json", "tsconfig.*.json", "tsconfig-*.json",
        "jsconfig.json", "jsconfig.*.json", "jsconfig-*.json"
      ],
      "url": "./schemas/mapper-tsconfig.schema.json"
    }]
  }
}
```

`content-mapper-extension/schemas/mapper-tsconfig.schema.json`:
```jsonc
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "properties": {
    "contentMappers": {
      "items": {
        "if": { // conditional schema: only applies if tsconfig content mapper package match your content mapper package
          "required": ["package"],
          "properties": { "package": { "const": "your-content-mapper-package" } } // e.g. "@vue/content-mapper"
        },
        "then": {
          "properties": {
            "options": { // your content mapper options schema; here we configure Vue as an example
              "type": "object",
              "additionalProperties": false,
              "properties": {
                "target": {
                  "anyOf": [{ "type": "number" }, { "const": "auto" }],
                  "description": "Vue target version, or \"auto\" to detect it."
                },
                "strictTemplates": { "type": "boolean" }
              }
            }
          }
        }
      }
    }
  }
}
```

Besides activating TypeScript on content-mapped files, providing content-mapper support for inferred projects, and supporting a schema for content mapper options, a companion extension can also customize language server features beyond what TypeScript's content mappers API allows.
A content mapper extension can register an LSP middleware with the TypeScript extension API, allowing it to intercept and modify TypeScript language server responses:

```ts
const disposable = tsAPI.registerLspMiddleware(
  "textDocument/hover",
  async (result, { params }) => {
    // ... adjust hover response ...
  }
);

// ...

disposable.dispose();
```

In the example above, the content mapper extension would be able to modify TypeScript's hover response before the response is processed by VS Code.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/content-mappers/Implementation.html. Licence: CC BY 4.0, code MIT.
