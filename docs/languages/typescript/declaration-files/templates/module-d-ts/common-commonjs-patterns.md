# Comparing JavaScript to an example DTS: Common CommonJS Patterns

A module using CommonJS patterns uses `module.exports` to describe the exported values. For example, here is a module which exports a function and a numerical constant:

```js
const maxInterval = 12;

function getArrayLength(arr) {
  return arr.length;
}

module.exports = {
  getArrayLength,
  maxInterval,
};
```

This can be described by the following `.d.ts`:

```ts
export function getArrayLength(arr: any[]): number;
export const maxInterval: 12;
```

The TypeScript playground can show you the `.d.ts` equivalent for JavaScript code. You can [try it yourself here](/play?useJavaScript=true#code/GYVwdgxgLglg9mABAcwKZQIICcsEMCeAMqmMlABYAUuOAlIgN6IBQiiW6IWSNWAdABsSZcswC+zCAgDOURAFtcADwAq5GKUQBeRAEYATM2by4AExBC+qJQAc4WKNO2NWKdNjxFhFADSvFquqk4sxAA).

The `.d.ts` syntax intentionally looks like [ES Modules](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/import) syntax.
ES Modules was ratified by TC39 in 2015 as part of ES2015 (ES6), while it has been available via transpilers for a long time, however if you have a JavaScript codebase using ES Modules:

```js
export function getArrayLength(arr) {
  return arr.length;
}
```

This would have the following `.d.ts` equivalent:

```ts
export function getArrayLength(arr: any[]): number;
```

### Default Exports

In CommonJS you can export any value as the default export, for example here is a regular expression module:

```js
module.exports = /hello( world)?/;
```

Which can be described by the following .d.ts:

```ts
declare const helloWorld: RegExp;
export = helloWorld;
```

Or a number:

```js
module.exports = 3.142;
```

```ts
declare const pi: number;
export = pi;
```

One style of exporting in CommonJS is to export a function.
Because a function is also an object, then extra fields can be added and are included in the export.

```js
function getArrayLength(arr) {
  return arr.length;
}
getArrayLength.maxInterval = 12;

module.exports = getArrayLength;
```

Which can be described with:

```ts
declare function getArrayLength(arr: any[]): number;
declare namespace getArrayLength {
  declare const maxInterval: 12;
}

export = getArrayLength;
```

See [Module: Functions](/docs/handbook/declaration-files/templates/module-function-d-ts.html) for details of how that works, and the [Modules reference](/docs/handbook/modules.html) page.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/declaration-files/templates/module.d.ts.html. Licence: CC BY 4.0, code MIT.
