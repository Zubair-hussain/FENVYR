# Implementing content mappers: Debugging

On the CLI, when the `TS_CONTENT_MAPPER_DEBUG` environment variable is set, JSON-RPC communication is logged and the mapper process’s STDERR is captured and redirected to tsc’s STDERR.

In the LSP, when the LSP log level is set to Trace, JSON-RPC communication and mapper STDERR flow to the LSP client (you can see the content mapper debug logs in the “TypeScript 7” output channel in VS Code, for example). At lower log levels, mapper STDERR is discarded.

There is also a [VS Code extension](https://marketplace.visualstudio.com/items?itemName=andrewbranch.vscode-content-mapper-inspector) that lets you see the virtual content and span mappings and can help with debugging your content mapper implementation.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/content-mappers/Implementation.html. Licence: CC BY 4.0, code MIT.
