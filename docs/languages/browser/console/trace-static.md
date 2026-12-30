# console: trace() static method

The **`console.trace()`** static method outputs a stack trace to the console.

> [!NOTE]
> In some browsers, `console.trace()` may also output the sequence of calls and asynchronous events leading to the current `console.trace()` which are not on the call stack — to help identify the origin of the current event evaluation loop.

See [Stack traces](https://developer.mozilla.org/en-US/docs/Web/API/console#stack_traces) in the `console` documentation for details and examples.

## Syntax

```js
console.trace()
console.trace(object1, /* …, */ objectN)
```

### Parameters

- `objects` (optional)
  - : Zero or more objects to be output to console along with the trace. These are assembled and formatted the same way they would be if passed to the `console.log()` method.

### Return value

None (`undefined`).

## Examples

```js
function foo() {
  function bar() {
    console.trace();
  }
  bar();
}

foo();
```

In the console, the following trace will be displayed:

```plain
bar
foo
<anonymous>
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/console/trace_static. Licence: CC BY-SA 2.5, code examples CC0.
