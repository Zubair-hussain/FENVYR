# Decorators: Passing Emit-Specific Flags Under --build

TypeScript now allows the following flags to be passed under `--build` mode

* `--declaration`
* `--emitDeclarationOnly`
* `--declarationMap`
* `--sourceMap`
* `--inlineSourceMap`

This makes it way easier to customize certain parts of a build where you might have different development and production builds.

For example, a development build of a library might not need to produce declaration files, but a production build would.
A project can configure declaration emit to be off by default and simply be built with

```sh
tsc --build -p ./my-project-dir
```

Once you're done iterating in the inner loop, a "production" build can just pass the `--declaration` flag.

```sh
tsc --build -p ./my-project-dir --declaration
```

[More information on this change is available here](https://github.com/microsoft/TypeScript/pull/51241).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.0.html. Licence: CC BY 4.0, code MIT.
