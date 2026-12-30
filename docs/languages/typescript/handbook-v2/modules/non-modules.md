# Modules: Non-modules

Before we start, it's important to understand what TypeScript considers a module.
The JavaScript specification declares that any JavaScript files without an `import` declaration, `export`, or top-level `await` should be considered a script and not a module.

Inside a script file variables and types are declared to be in the shared global scope, and it's assumed that you'll use multiple `<script>` tags in your HTML to load these files (in the correct order!), or bundle them with a build tool.

If you have a file that doesn't currently have any `import`s or `export`s, but you want to be treated as a module, add the line:

```ts
export {};
```

which will change the file to be a module exporting nothing. This syntax works regardless of your module target.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/handbook-v2/Modules.html. Licence: CC BY 4.0, code MIT.
