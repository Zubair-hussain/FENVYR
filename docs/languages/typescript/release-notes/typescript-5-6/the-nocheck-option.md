# Disallowed Nullish and Truthy Checks: The --noCheck Option

TypeScript 5.6 introduces a new compiler option, `--noCheck`, which allows you to skip type checking for all input files.
This avoids unnecessary type-checking when performing any semantic analysis necessary for emitting output files.

One scenario for this is to separate JavaScript file generation from type-checking so that the two can be run as separate phases.
For example, you could run `tsc --noCheck` while iterating, and then `tsc --noEmit` for a thorough type check.
You could also run the two tasks in parallel, even in `--watch` mode, though note you'd probably want to specify a separate `--tsBuildInfoFile` path if you're truly running them at the same time.

`--noCheck` is also useful for emitting declaration files in a similar fashion.
In a project where `--noCheck` is specified on a project that conforms to `--isolatedDeclarations`, TypeScript can quickly generate declaration files without  a type-checking pass.
The generated declaration files will rely purely on quick syntactic transformations.

Note that in cases where `--noCheck` is specified, but a project does *not* use `--isolatedDeclarations`, TypeScript may still perform as much type-checking as necessary to generate `.d.ts` files.
In this sense, `--noCheck` is a bit of a misnomer; however, the process will be lazier than a full type-check, only calculating the types of unannotated declarations.
This should be much faster than a full type-check.

`noCheck` is also available via the TypeScript API as a standard option.
Internally, `transpileModule` and `transpileDeclaration` already used `noCheck` to speed things up (at least as of TypeScript 5.5).
Now any build tool should be able to leverage the flag, taking a variety of custom strategies to coordinate and speed up builds.

For more information, see [the work done in TypeScript 5.5 to power up `noCheck` internally](https://github.com/microsoft/TypeScript/pull/58364), along with the relevant work to make it publicly available [on the command line](https://github.com/microsoft/TypeScript/pull/58839) and

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.6.html. Licence: CC BY 4.0, code MIT.
