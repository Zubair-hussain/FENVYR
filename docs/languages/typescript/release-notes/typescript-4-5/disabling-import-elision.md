# Supporting `lib` from `node_modules`: Disabling Import Elision

There are some cases where TypeScript can't detect that you're using an import.
For example, take the following code:

```ts
import { Animal } from "./animal.js";

eval("console.log(new Animal().isDangerous())");
```

By default, TypeScript always removes this import because it appears to be unused.
In TypeScript 4.5, you can enable a new flag called [`preserveValueImports`](/tsconfig#preserveValueImports) to prevent TypeScript from stripping out any imported values from your JavaScript outputs.
Good reasons to use `eval` are few and far between, but something very similar to this happens in Svelte:

```html

<script>
  import { someFunc } from "./some-module.js";
</script>

<button on:click="{someFunc}">Click me!</button>
```

along with in Vue.js, using its `<script setup>` feature:

```html

<script setup>
  import { someFunc } from "./some-module.js";
</script>

<button @click="someFunc">Click me!</button>
```

These frameworks generate some code based on markup outside of their `<script>` tags, but TypeScript _only_ sees code within the `<script>` tags.
That means TypeScript will automatically drop the import of `someFunc`, and the above code won't be runnable!
With TypeScript 4.5, you can use [`preserveValueImports`](/tsconfig#preserveValueImports) to avoid these situations.

Note that this flag has a special requirement when combined with [--isolatedModules`](/tsconfig#isolatedModules): imported
types _must_ be marked as type-only because compilers that process single files at a time have no way of knowing whether imports are values that appear unused, or a type that must be removed in order to avoid a runtime crash.

```ts
// Which of these is a value that should be preserved? tsc knows, but `ts.transpileModule`,
// ts-loader, esbuild, etc. don't, so `isolatedModules` gives an error.
import { someFunc, BaseType } from "./some-module.js";
//                 ^^^^^^^^
// Error: 'BaseType' is a type and must be imported using a type-only import
// when 'preserveValueImports' and 'isolatedModules' are both enabled.
```

That makes another TypeScript 4.5 feature, [`type` modifiers on import names](#type-on-import-names), especially important.

For more information, [see the pull request here](https://github.com/microsoft/TypeScript/pull/44619).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.5.html. Licence: CC BY 4.0, code MIT.
