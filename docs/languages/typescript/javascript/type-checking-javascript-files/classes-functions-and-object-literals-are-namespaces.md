# Type Checking JavaScript Files: Classes, functions, and object literals are namespaces

Classes are namespaces in `.js` files.
This can be used to nest classes, for example:

```js
class C {}
C.D = class {};
```

And, for pre-ES2015 code, it can be used to simulate static methods:

```js
function Outer() {
  this.y = 2;
}

Outer.Inner = function () {
  this.yy = 2;
};

Outer.Inner();
```

It can also be used to create simple namespaces:

```js
var ns = {};
ns.C = class {};
ns.func = function () {};

ns;
```

Other variants are allowed as well:

```js
// IIFE
var ns = (function (n) {
  return n || {};
})();
ns.CONST = 1;

// defaulting to global
var assign =
  assign ||
  function () {
    // code goes here
  };
assign.extra = 1;
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/javascript/Type Checking JavaScript Files.html. Licence: CC BY 4.0, code MIT.
