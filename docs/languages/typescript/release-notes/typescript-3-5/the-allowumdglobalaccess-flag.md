# Speed improvements: The --allowUmdGlobalAccess flag

In TypeScript 3.5, you can now reference UMD global declarations like

```
export as namespace foo;
```

from anywhere - even modules - using the new [`allowUmdGlobalAccess`](/tsconfig#allowUmdGlobalAccess) flag.

This mode adds flexibility for mixing and matching the way 3rd party libraries, where globals that libraries declare can always be consumed, even from within modules.

For more details, [see the pull request on GitHub](https://github.com/Microsoft/TypeScript/pull/30776/files).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 3.5.html. Licence: CC BY 4.0, code MIT.
