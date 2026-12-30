# strict: Options

This rule has a string option:

* `"safe"` (default) corresponds either of the following options:
    * `"global"` if ESLint considers a file to be a **CommonJS** module
    * `"function"` otherwise
* `"global"` requires one strict mode directive in the global scope (and disallows any other strict mode directives)
* `"function"` requires one strict mode directive in each top-level function declaration or expression (and disallows any other strict mode directives)
* `"never"` disallows strict mode directives

### safe

The `"safe"` option corresponds to the `"global"` option if ESLint considers a file to be a **Node.js** or **CommonJS** module because the configuration specifies either of the following:

* `"sourceType": "commonjs"` in [language options](../use/configure/language-options#specify-javascript-options)
* `"globalReturn": true` property in the `ecmaFeatures` object of [parser options](../use/configure/language-options#specify-parser-options)

Otherwise the `"safe"` option corresponds to the `"function"` option.

### global

Examples of **incorrect** code for this rule with the `"global"` option:

```js
/*eslint strict: ["error", "global"]*/

function foo() {
}
```

```js
/*eslint strict: ["error", "global"]*/

function foo() {
    "use strict";
}
```

```js
/*eslint strict: ["error", "global"]*/

"use strict";

function foo() {
    "use strict";
}
```

Examples of **correct** code for this rule with the `"global"` option:

```js
/*eslint strict: ["error", "global"]*/

"use strict";

function foo() {
}
```

### function

This option ensures that all function bodies are strict mode code, while global code is not. Particularly if a build step concatenates multiple scripts, a strict mode directive in global code of one script could unintentionally enable strict mode in another script that was not intended to be strict code.

Examples of **incorrect** code for this rule with the `"function"` option:

```js
/*eslint strict: ["error", "function"]*/

"use strict";

function foo() {
}
```

```js
/*eslint strict: ["error", "function"]*/

function foo() {
}

(function() {
    function bar() {
        "use strict";
    }
}());
```

```js
/*eslint strict: ["error", "function"]*/

// Illegal "use strict" directive in function with non-simple parameter list.
// This is a syntax error since ES2016.
function foo(a = 1) {
    "use strict";
}

// We cannot write "use strict" directive in this function.
// So we have to wrap this function with a function with "use strict" directive.
function foo(a = 1) {
}
```

Examples of **correct** code for this rule with the `"function"` option:

```js
/*eslint strict: ["error", "function"]*/

function foo() {
    "use strict";
}

(function() {
    "use strict";

    function bar() {
    }

    function baz(a = 1) {
    }
}());

const foo2 = (function() {
    "use strict";

    return function foo(a = 1) {
    };
}());
```

### never

Examples of **incorrect** code for this rule with the `"never"` option:

```js
/*eslint strict: ["error", "never"]*/

"use strict";

function foo() {
}
```

```js
/*eslint strict: ["error", "never"]*/

function foo() {
    "use strict";
}
```

Examples of **correct** code for this rule with the `"never"` option:

```js
/*eslint strict: ["error", "never"]*/

function foo() {
}
```

### earlier default (removed)

(removed) The default option (that is, no string option specified) for this rule was **removed** in ESLint v1.0. The `"function"` option is most similar to the removed option.

This option ensures that all functions are executed in strict mode. A strict mode directive must be present in global code or in every top-level function declaration or expression. It does not concern itself with unnecessary strict mode directives in nested functions that are already strict, nor with multiple strict mode directives at the same level.

Examples of **incorrect** code for this rule with the earlier default option which has been removed:

```js
// "strict": "error"

function foo() {
}
```

```js
// "strict": "error"

(function() {
    function bar() {
        "use strict";
    }
}());
```

Examples of **correct** code for this rule with the earlier default option which has been removed:

```js
// "strict": "error"

"use strict";

function foo() {
}
```

```js
// "strict": "error"

function foo() {
    "use strict";
}
```

```js
// "strict": "error"

(function() {
    "use strict";
    function bar() {
        "use strict";
    }
}());
```

---
Source: ESLint, https://eslint.org/docs/latest/rules/strict. Licence: MIT.
