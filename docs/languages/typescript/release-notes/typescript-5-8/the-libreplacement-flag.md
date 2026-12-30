# Granular Checks for Branches in Return Expressions: The --libReplacement Flag

In TypeScript 4.5, we introduced the possibility of substituting the default `lib` files with custom ones.
This was based on the possibility of resolving a library file from packages named `@typescript/lib-*`.
For example, you could lock your `dom` libraries onto a specific version of [the `@types/web` package](https://www.npmjs.com/package/@types/web?activeTab=readme) with the following `package.json`:

```json
{
    "devDependencies": {
       "@typescript/lib-dom": "npm:@types/web@0.0.199"
     }
}
```

When installed, a package called `@typescript/lib-dom` should exist, and TypeScript will currently always look it up when `dom` is implied by your settings.

This is a powerful feature, but it also incurs a bit of extra work.
Even if you're not using this feature, TypeScript always performs this lookup, and has to watch for changes in `node_modules` in case a `lib`-replacement package *begins* to exist.

TypeScript 5.8 introduces the `--libReplacement` flag, which allows you to disable this behavior.
If you're not using `--libReplacement`, you can now disable it with `--libReplacement false`.
In the future `--libReplacement false` may become the default, so if you currently rely on the behavior you should consider explicitly enabling it with `--libReplacement true`.

For more information, [see the change here](https://github.com/microsoft/TypeScript/issues/61023).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.8.html. Licence: CC BY 4.0, code MIT.
