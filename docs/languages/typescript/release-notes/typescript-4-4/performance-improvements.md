# Control Flow Analysis of Aliased Conditions and Discriminants: Performance Improvements

### Faster Declaration Emit

TypeScript now caches whether internal symbols are accessible in different contexts, along with how specific types should be printed.
These changes can improve TypeScript's general performance in code with fairly complex types, and is especially observed when emitting `.d.ts` files under the [`declaration`](/tsconfig#declaration) flag.

[See more details here](https://github.com/microsoft/TypeScript/pull/43973).

### Faster Path Normalization

TypeScript often has to do several types of "normalization" on file paths to get them into a consistent format that the compiler can use everywhere.
This involves things like replacing backslashes with slashes, or removing intermediate `/./` and `/../` segments of paths.
When TypeScript has to operate over millions of these paths, these operations end up being a bit slow.
In TypeScript 4.4, paths first undergo quick checks to see whether they need any normalization in the first place.
These improvements together reduce project load time by 5-10% on bigger projects, and significantly more in massive projects that we've tested internally.

For more details, you can [view the PR for path segment normalization](https://github.com/microsoft/TypeScript/pull/44173) along with [the PR for slash normalization](https://github.com/microsoft/TypeScript/pull/44100).

### Faster Path Mapping

TypeScript now caches the way it constructs path-mappings (using the [`paths`](/tsconfig#paths) option in `tsconfig.json`).
For projects with several hundred mappings, the reduction is significant.
You can see more [on the change itself](https://github.com/microsoft/TypeScript/pull/44078).

### Faster Incremental Builds with `--strict`

In what was effectively a bug, TypeScript would end up redoing type-checking work under [`incremental`](/tsconfig#incremental) compilations if [`strict`](/tsconfig#strict) was on.
This led to many builds being just as slow as if [`incremental`](/tsconfig#incremental) was turned off.
TypeScript 4.4 fixes this, though the change has also been back-ported to TypeScript 4.3.

See more [here](https://github.com/microsoft/TypeScript/pull/44394).

### Faster Source Map Generation for Big Outputs

TypeScript 4.4 adds an optimization for source map generation on extremely large output files.
When building an older version of the TypeScript compiler, this results in around an 8% reduction in emit time.

We'd like to extend our thanks to [David Michon](https://github.com/dmichon-msft) who provided a [simple and clean change](https://github.com/microsoft/TypeScript/pull/44031) to enable this performance win.

### Faster `--force` Builds

When using `--build` mode on project references, TypeScript has to perform up-to-date checks to determine which files need to be rebuilt.
When performing a [`--force`](/tsconfig#force) build, however, that information is irrelevant since every project dependency will be rebuilt from scratch.
In TypeScript 4.4, [`--force`](/tsconfig#force) builds avoid those unnecessary steps and start a full build.
See more about the change [here](https://github.com/microsoft/TypeScript/pull/43666).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.4.html. Licence: CC BY 4.0, code MIT.
