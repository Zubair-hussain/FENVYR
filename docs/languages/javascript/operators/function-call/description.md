# Function call expression: Description

When evaluating a function call, the `fn` expression is evaluated first, and then each argument expression in order, expanding spread arguments as they are encountered. Only when all expressions are evaluated does it check whether `fn` is callable. For example:

```js
1(console.log("Hi")); // Logs "Hi"
// Uncaught TypeError: 1 is not a function
```

Although `1` is not callable, the side effect of the argument is still generated.

This contrasts with [optional chaining](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Optional_chaining), which does not evaluate the arguments if `fn` is already `null` or `undefined`.

```js
null?.(console.log("Hi")); // Nothing logged
```

The arguments list may not match the [parameters](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Functions#function_parameters) the function has declared to accept. If fewer arguments are provided than the function expects, those parameters get the value `undefined`. If more arguments are provided, they are still evaluated and are accessible inside the function via the `arguments` object.

Arguments are always [_passed by value_](https://en.wikipedia.org/wiki/Evaluation_strategy#Call_by_value) and never [_passed by reference_](https://en.wikipedia.org/wiki/Evaluation_strategy#Call_by_reference). This means that if a function reassigns a parameter, the value won't change outside the function. More precisely, object arguments are [_passed by sharing_](https://en.wikipedia.org/wiki/Evaluation_strategy#Call_by_sharing), which means if the object's properties are mutated, the change will impact the outside of the function. See the [functions guide](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Functions#passing_arguments) for more information.

The call expression supplies the `this` context to the function body. The `this` context is established by using a (possibly parenthesized) [property accessor](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Property_accessors). For example, in `[].push(1);`, `[].push` is the function value that gets called, while `[]` is the `this` value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/Function_call. Licence: CC BY-SA 2.5, code examples CC0.
