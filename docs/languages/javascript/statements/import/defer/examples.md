# import defer: Examples

### Evaluating a module on first use

The following module initializes a lookup table when its top-level code runs:

```js
// -- squares.js --
console.log("Initializing squares");
const squares = Array.from({ length: 10000 }, (_, index) => index ** 2);

export function getSquare(index) {
  return squares[index];
}
```

The importing module can expose a synchronous function without initializing the table until it is needed:

```js
// -- main.js --
import defer * as squares from "./squares.js";

console.log("Ready");

export function showSquare(index) {
  console.log(squares.getSquare(index));
}

showSquare(3); // Logs "Initializing squares", then 9
showSquare(4); // Logs 16; initialization is not repeated
```

`"Ready"` is logged before `"Initializing squares"`. If `showSquare()` is never called and no other import causes `squares.js` to be evaluated, the lookup table is never initialized.

### Deferring a module with an asynchronous dependency

In this example, `report.js` (which itself is synchronous) depends on both an asynchronous configuration module and a synchronous formatting module.

```js
// -- config.js --
export const locale = await Promise.resolve("en-US");
console.log("Configuration ready");
```

```js
// -- format.js --
console.log("Formatting module evaluated");

export function format(value, locale) {
  return new Intl.NumberFormat(locale).format(value);
}
```

```js
// -- report.js --
import { locale } from "./config.js";
import { format } from "./format.js";

console.log("Report module evaluated");

export function createReport(value) {
  return format(value, locale);
}
```

```js
// -- main.js --
import defer * as report from "./report.js";

console.log("Main module evaluated");
console.log(report.createReport(1000));
```

The output is:

```plain
Configuration ready
Main module evaluated
Formatting module evaluated
Report module evaluated
1,000
```

`config.js` is evaluated before `main.js` because it contains top-level `await`. Neither `format.js` nor `report.js` needs to run to evaluate `config.js`, so their evaluation is deferred until `report.createReport` is accessed.

### Catching evaluation errors

```js
// -- broken.js --
export const value = 1;
throw new Error("Initialization failed");
```

```js
// -- main.js --
import defer * as broken from "./broken.js";

for (let attempt = 0; attempt < 2; attempt++) {
  try {
    console.log(broken.value);
  } catch (error) {
    console.log(error.message); // "Initialization failed" on both attempts
  }
}
```

Even though `value` was initialized before the exception was thrown, accessing it through the deferred namespace throws the cached evaluation error.

### Exporting a deferred namespace

There is no `export defer` syntax (see [`export`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/export#re-exporting_aggregating) for more information). You can import a deferred namespace and then export its binding without triggering evaluation:

```js
// -- features.js --
import defer * as report from "./report.js";

export { report };
```

```js
// -- main.js --
import { report } from "./features.js";

// Accessing an export through report triggers its deferred evaluation.
console.log(report.createReport(1000));
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Statements/import/defer. Licence: CC BY-SA 2.5, code examples CC0.
