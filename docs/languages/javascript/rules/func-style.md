# func-style

There are two ways of defining functions in JavaScript: `function` declarations and function expressions assigned to variables. Function declarations are statements that begin with the `function` keyword. Function expressions can either be arrow functions or use the `function` keyword with an optional name. Here are some examples:

```js
// function declaration
function doSomething() {
    // ...
}

// arrow function expression assigned to a variable
const doSomethingElse = () => {
    // ...
};

// function expression assigned to a variable
const doSomethingAgain = function() {
    // ...
};
```

The primary difference between `function` declarations and function expressions is that declarations are *hoisted* to the top of the scope in which they are defined, which allows you to write code that uses the function before its declaration. For example:

```js
doSomething(); // ok

function doSomething() {
    // ...
}
```

For function expressions, you must define the function before it is used, otherwise it causes an error. Example:

```js
doSomething();  // error!

const doSomething = function() {
    // ...
};
```

In this case, `doSomething` is `undefined` at the time of invocation and so causes a runtime error.

Due to these different behaviors, it is common to have guidelines as to which style of function should be used. There is really no correct or incorrect choice here, it is just a preference.

---
Source: ESLint, https://eslint.org/docs/latest/rules/func-style. Licence: MIT.
