# `async`/`await` support in ES6 targets (Node v4+): Support for --target ES6 with --module

TypeScript 1.7 adds `ES6` to the list of options available for the [`module`](/tsconfig#module) option and allows you to specify the module output when targeting `ES6`.
This provides more flexibility to target exactly the features you want in specific runtimes.

##### Example

```json
{
  "compilerOptions": {
    "module": "amd",
    "target": "es6"
  }
}
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 1.7.html. Licence: CC BY 4.0, code MIT.
