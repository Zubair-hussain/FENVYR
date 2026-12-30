# Modules: TypeScript's Module Resolution Options

Module resolution is the process of taking a string from the `import` or `require` statement, and determining what file that string refers to.

TypeScript includes two primary module resolution strategies: `nodenext` (for Node.js ESM and CJS; implied when `module` is set to a Node mode such as `nodenext`, `node20`, or `node18`) and `bundler` (the default, for bundlers and runtimes that support `package.json` `exports`/`imports` without requiring extensions on relative imports).

There are several TSConfig flags which influence the module strategy within TypeScript: [`moduleResolution`](/tsconfig#moduleResolution), [`paths`](/tsconfig#paths), [`rootDirs`](/tsconfig#rootDirs), [`customConditions`](/tsconfig#customConditions).

For the full details on how these strategies work, you can consult the [Module Resolution](/docs/handbook/modules/reference.html#the-moduleresolution-compiler-option) reference page.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/handbook-v2/Modules.html. Licence: CC BY 4.0, code MIT.
