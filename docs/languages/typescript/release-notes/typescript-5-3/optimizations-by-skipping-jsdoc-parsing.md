# Import Attributes: Optimizations by Skipping JSDoc Parsing

When running TypeScript via `tsc`, the compiler will now avoid parsing JSDoc.
This drops parsing time on its own, but also reduces memory usage to store comments along with time spent in garbage collection.
All-in-all, you should see slightly faster compiles and quicker feedback in `--watch` mode.

[The specific changes can be viewed here](https://github.com/microsoft/TypeScript/pull/52921).

Because not every tool using TypeScript will need to store JSDoc (e.g. typescript-eslint and Prettier), this parsing strategy has been surfaced as part of the API itself.
This can enable these tools to gain the same memory and speed improvements we've brought to the TypeScript compiler.
The new options for comment parsing strategy are described in `JSDocParsingMode`.
More information is available [on this pull request](https://github.com/microsoft/TypeScript/pull/55739).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.3.html. Licence: CC BY 4.0, code MIT.
