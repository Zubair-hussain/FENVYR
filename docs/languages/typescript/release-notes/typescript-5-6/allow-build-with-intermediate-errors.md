# Disallowed Nullish and Truthy Checks: Allow --build with Intermediate Errors

TypeScript's concept of *project references* allows you to organize your codebase into multiple projects and create dependencies between them.
Running the TypeScript compiler in `--build` mode (or `tsc -b` for short) is the built-in way of actually conducting that build across projects and figuring out which projects and files need to be compiled.

Previously, using `--build` mode would assume `--noEmitOnError` and immediately stop the build if any errors were encountered.
This meant that "downstream" projects could never be checked and built if any of their "upstream" dependencies had build errors.
In theory, this is a very cromulent approach - if a project has errors, it is not necessarily in a coherent state for its dependencies.

In reality, this sort of rigidity made things like upgrades a pain.
For example, if `projectB` depends on `projectA`, then people more familiar with `projectB` can't proactively upgrade their code until their dependencies are upgraded.
They are blocked by work on upgrading `projectA` first.

As of TypeScript 5.6, `--build` mode will continue to build projects even if there are intermediate errors in dependencies.
In the face of intermediate errors, they will be reported consistently and output files will be generated on a best-effort basis;
however, the build will continue to completion on the specified project.

If you want to stop the build on the first project with errors, you can use a new flag called `--stopOnBuildErrors`.
This can be useful when running in a CI environment, or when iterating on a project that's heavily depended upon by other projects.

Note that to accomplish this, TypeScript now always emits a `.tsbuildinfo` file for any project in a `--build` invocation (even if `--incremental`/`--composite` is not specified).
This is to keep track of the state of how `--build` was invoked and what work needs to be performed in the future.

You can [read more about this change here on the implementation](https://github.com/microsoft/TypeScript/pull/58838).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.6.html. Licence: CC BY 4.0, code MIT.
