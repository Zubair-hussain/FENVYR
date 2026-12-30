# Import Attributes

TypeScript 5.3 supports the latest updates to the [import attributes](https://github.com/tc39/proposal-import-attributes) proposal.

One use-case of import attributes is to provide information about the expected format of a module to the runtime.

```ts
// We only want this to be interpreted as JSON,
// not a runnable/malicious JavaScript file with a `.json` extension.
import obj from "./something.json" with { type: "json" };
```

The contents of these attributes are not checked by TypeScript since they're host-specific, and are simply left alone so that browsers and runtimes can handle them (and possibly error).

```ts
// TypeScript is fine with this.
// But your browser? Probably not.
import * as foo from "./foo.js" with { type: "fluffy bunny" };
```

Dynamic `import()` calls can also use import attributes through a second argument.

```ts
const obj = await import("./something.json", {
    with: { type: "json" }
});
```

The expected type of that second argument is defined by a type called `ImportCallOptions`, which by default just expects a property called `with`.

Note that import attributes are an evolution of an earlier proposal called ["import assertions", which were implemented in TypeScript 4.5](https://devblogs.microsoft.com/typescript/announcing-typescript-4-5/#import-assertions).
The most obvious difference is the use of the `with` keyword over the `assert` keyword.
But the less-visible difference is that runtimes are now free to use attributes to guide the resolution and interpretation of import paths, whereas import assertions could only assert some characteristics after loading a module.

Over time, TypeScript will be deprecating the old syntax for import assertions in favor of the proposed syntax for import attributes.
Existing code using `assert` should migrate towards the `with` keyword.
New code that needs an import attribute should use `with` exclusively.

We'd like to thank [Oleksandr Tarasiuk](https://github.com/a-tarasyuk) for [implementing this proposal](https://github.com/microsoft/TypeScript/pull/54242)!
And we'd also like to call out [Wenlu Wang](https://github.com/Kingwl) for their implementation of [import assertions](https://github.com/microsoft/TypeScript/pull/40698)!

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.3.html. Licence: CC BY 4.0, code MIT.
