# ES6 Modules: Destructuring in declarations and assignments

TypeScript 1.5 adds support to ES6 destructuring declarations and assignments.

#### Declarations

A destructuring declaration introduces one or more named variables and initializes them with values extracted from properties of an object or elements of an array.

For example, the following sample declares variables `x`, `y`, and `z`, and initializes them to `getSomeObject().x`, `getSomeObject().y` and `getSomeObject().z` respectively:

```ts
var { x, y, z } = getSomeObject();
```

Destructuring declarations also works for extracting values from arrays:

```ts
var [x, y, z = 10] = getSomeArray();
```

Similarly, destructuring can be used in function parameter declarations:

```ts
function drawText({ text = "", location: [x, y] = [0, 0], bold = false }) {
  // Draw text
}

// Call drawText with an object literal
var item = { text: "someText", location: [1, 2, 3], style: "italics" };
drawText(item);
```

#### Assignments

Destructuring patterns can also be used in regular assignment expressions.
For instance, swapping two variables can be written as a single destructuring assignment:

```ts
var x = 1;
var y = 2;
[x, y] = [y, x];
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 1.5.html. Licence: CC BY 4.0, code MIT.
