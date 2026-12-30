# console: timeEnd() static method

The **`console.timeEnd()`** static method stops a timer that was previously started by calling `console.time()`.

See [Timers](https://developer.mozilla.org/en-US/docs/Web/API/console#timers) in the documentation for details and examples.

## Syntax

```js
console.timeEnd()
console.timeEnd(label)
```

### Parameters

- `label` (optional)
  - : A string representing the name of the timer to stop. Once stopped, the elapsed time is automatically displayed in the console along with an indicator that the time has ended. If omitted, the label "default" is used.

### Return value

None (`undefined`).

## Description

Developer tools may also include the interval between `console.time()` and `console.timeEnd()` in a performance recording. This profiling behavior is separate from the console output and is not specified by the Console API. For standard timing entries accessible to JavaScript, use `performance.mark()` and `performance.measure()`.

## Examples

```js
console.time("answer time");
alert("Click to continue");
console.timeLog("answer time");
alert("Do a bunch of other stuff…");
console.timeEnd("answer time");
```

The output from the example above shows the time taken by the user to dismiss the first alert box, followed by the cumulative time it took for the user to dismiss both alerts:

![Timer output in Firefox console](timer_output.png)

Notice that the timer's name is displayed when the timer value is logged using `console.timeLog()` and again when it's stopped. In addition, the call to `console.timeEnd()` has the additional information, "timer ended" to make it obvious that the timer is no
longer tracking time.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/console/timeEnd_static. Licence: CC BY-SA 2.5, code examples CC0.
