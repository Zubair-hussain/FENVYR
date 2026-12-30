# Nightly Builds

A nightly build from the [TypeScript's `main`](https://github.com/Microsoft/TypeScript/tree/main) branch is published by midnight PST to npm.
Here is how you can get it and use it with your tools.

## Using npm

```shell
npm install -D typescript@next
```

## Updating your IDE to use the nightly builds

You can also update your editor/IDE to use the nightly drop.
You will typically need to install the package through npm.
The rest of this section mostly assumes `typescript@next` is already installed.

### Visual Studio Code

To run the nightly editing experience for JavaScript and TypeScript in Visual Studio Code, install the [JavaScript and TypeScript Nightly Extension](https://marketplace.visualstudio.com/items?itemName=TypeScriptTeam.vscode-typescript-nightly).

You can also point VS Code at a workspace `typescript` package via `.vscode/settings.json` (see the [VS Code documentation on selecting a workspace version of TypeScript](https://code.visualstudio.com/Docs/languages/typescript#_using-newer-typescript-versions)):

```json
"typescript.tsdk": "<path to your folder>/node_modules/typescript/lib"
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/Nightly Builds.html. Licence: CC BY 4.0, code MIT.
