# Import Attributes: Settings to Prefer type Auto-Imports

Previously when TypeScript generated auto-imports for something in a type position, it would add a `type` modifier based on your settings.
For example, when getting an auto-import on `Person` in the following:

```ts
export let p: Person
```

TypeScript's editing experience would usually add an import for `Person` as:

```ts
import { Person } from "./types";

export let p: Person
```

and under certain settings like `verbatimModuleSyntax`, it would add the `type` modifier:

```ts
import { type Person } from "./types";

export let p: Person
```

However, maybe your codebase isn't able to use some of these options; or you just have a preference for explicit `type` imports when possible.

[With a recent change](https://github.com/microsoft/TypeScript/pull/56090), TypeScript now enables this to be an editor-specific option.
In Visual Studio Code, you can enable it in the UI under "TypeScript › Preferences: Prefer Type Only Auto Imports", or as the JSON configuration option `typescript.preferences.preferTypeOnlyAutoImports`

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.3.html. Licence: CC BY 4.0, code MIT.
