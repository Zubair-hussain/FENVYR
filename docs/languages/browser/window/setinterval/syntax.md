# Window: setInterval() method: Syntax

```js
setInterval(code)
setInterval(code, delay)

setInterval(func)
setInterval(func, delay)
setInterval(func, delay, param1)
setInterval(func, delay, param1, param2)
setInterval(func, delay, param1, param2, /* …, */ paramN)
```

### Parameters

- `func`
  - : A `Function` to be executed every `delay` milliseconds.
    The first execution happens after `delay` milliseconds.
- `code`
  - : A `TrustedScript` or a string of arbitrary code that is compiled and executed every `delay` milliseconds.
    This can be used instead of passing a function, but is _strongly discouraged_ for the same reasons that make using `eval()` a security risk.
- `delay` (optional)
  - : The delay time between executions of the specified function or code, in milliseconds.
    Defaults to 0 if not specified.
    See [Delay restrictions](#delay_restrictions) below for details on the permitted range of `delay` values.
- `param1`, …, `paramN` (optional)
  - : Additional arguments which are passed through to the function specified by _func_ once the timer expires.

### Return value

A positive integer (typically within the range of 1 to 2,147,483,647) that uniquely identifies the interval timer created by the call.

This identifier, often referred to as an "interval ID", can be passed to `clearInterval()` to stop the repeated execution of the specified function.

### Exceptions

- `SyntaxError`
  - : The `code` can't be parsed as a script.
- `TypeError`
  - : Thrown if the `code` parameter is set to a string when [Trusted Types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API) are [enforced by a CSP](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types) and no default policy is defined.
    It is also thrown if the first parameter is not one of the supported types: a function, string or `TrustedScript`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/setInterval. Licence: CC BY-SA 2.5, code examples CC0.
