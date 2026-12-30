# Improved Intersection Reduction, Union Compatibility, and Narrowing: Exclude Specific Files from Auto-Imports

TypeScript 4.8 introduces an editor preference for excluding files from auto-imports.
In Visual Studio Code, file names or globs can be added under "Auto Import File Exclude Patterns" in the Settings UI, or in a `.vscode/settings.json` file:

```jsonc
{
    // Note that `javascript.preferences.autoImportFileExcludePatterns` can be specified for JavaScript too.
    "typescript.preferences.autoImportFileExcludePatterns": [
      "**/node_modules/@types/node"
    ]
}
```

This can be useful in cases where you can't avoid having certain modules or libraries in your compilation but you rarely want to import from them.
These modules might have lots of exports that can pollute the auto-imports list and make it harder to navigate, and this option can help in those situations.

You can [see more specifics about the implementation here](https://github.com/microsoft/TypeScript/pull/49578).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.8.html. Licence: CC BY 4.0, code MIT.
