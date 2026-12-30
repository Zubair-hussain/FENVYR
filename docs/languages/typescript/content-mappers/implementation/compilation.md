# Implementing content mappers: Compilation

Content mappers also interact with TypeScript's compilation process in other ways:

### Emit

Content-mapped virtual files are not emitted to JavaScript.
When `--declaration` is enabled, however, declaration files are emitted from the transformed content.
The declaration file name for `App.svelte` by default is `App.d.svelte.ts`;
if the content mapper manifest specifies `outputExtensions`, then the declaration file name will match the specified output extension.
Declaration files for supplemental outputs of a file named `App.svelte` are emitted as `App.svelte.0.d.ts`, `App.svelte.1.d.ts`, etc., and are automatically referenced by `App.d.svelte.ts`.
Declaration maps are also supported when enabled in a project. They map between the declaration file and the original file by combining the mapping between the declaration file and the virtual file with the mapping between the virtual file and the original file.

### Incremental, build, watch, and process consolidation

Each project has a content mapper transform identity that includes the resolved content mapper package name and version, the tsconfig entry's `options`, and the values of compiler options named by `typescript.contentMapper.compilerOptions`.
For a content mapper declaring `dynamicConfig: true`, the transform identity also includes the `configIdentity` that a mapper returns on `openProject`.

TypeScript records those transform identities in `.tsbuildinfo`, and compares them during up-to-date checks.
Changing a transform identity forces files handled by that mapper to be transformed again.
This allows TypeScript to support content mappers in `--incremental`, `--build`, and `--watch` modes.

For a content mapper without `dynamicConfig: true`, the transform identity is computed without starting its process, but for a mapper declaring `dynamicConfig: true`, TypeScript uses `openProject` to obtain `configIdentity` before an up-to-date decision.
The mapper is therefore responsible for returning a different `configIdentity` whenever dynamically discovered configuration that can affect transforms changes.

When a content mapper declares `dynamicConfig: true` and registers `watchedFiles` for a project, TypeScript watches these files for changes.
A change in one of these paths causes TypeScript to invalidate the project that reported that path, close the project via the `closeProject` request, and open a new project via `openProject`.
Other projects using the same content mapper continue using their existing project handles and the shared process.

> **Note:** Modifying a static-config content mapper implementation during local development will not change its identity, so you'll need to bump the local package.json version, or use `--force` or `--clean` to clear cached outputs if testing with `--incremental` or `--build`.

In `--build` mode with project references, and in some instances in the language server, it's possible to have a project graph with many projects all defining the same content mapper. To avoid excessive spawning of child processes, TypeScript deduplicates content mapper processes by resolved package name and version. One process may have many open project handles. Mappers must isolate project-specific state by `projectHandle`, accept requests for different projects in any order, and release that state on `closeProject`. Content mapper processes' lifetimes are up to TypeScript's discretion.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/content-mappers/Implementation.html. Licence: CC BY 4.0, code MIT.
