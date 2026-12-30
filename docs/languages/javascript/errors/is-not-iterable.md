# TypeError: 'x' is not iterable

The JavaScript exception "is not iterable" occurs when the value which is [spread](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Spread_syntax) into an array or function call, given as the
right-hand side of [`for...of`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Loops_and_iteration#for...of_statement),
as an argument of a function such as `Promise.all` or `Set()`,
or as the right-hand side of an array [destructuring](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Destructuring),
is not an [iterable object](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols). This error is also encountered when `Array.fromAsync()` or `for await...of` is used with a [non-async iterable](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols#the_async_iterator_and_async_iterable_protocols).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Errors/is_not_iterable. Licence: CC BY-SA 2.5, code examples CC0.
