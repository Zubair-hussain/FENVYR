# Function call expression: Examples

### Calling a normal function

Normal functions return JavaScript values directly (which may be `undefined`).

```js
function completes(a, b) {
  console.log(a, b);
}

function returns(a, b) {
  return a + b;
}

function throws(a, b) {
  throw new Error(`${a} and ${b}`);
}

console.log(completes(1, 2)); // Logs 1 2; returns undefined
console.log(returns(3, 4)); // 7
console.log(throws(5, 6)); // Error: 5 and 6
```

### Calling an async function

Async functions return `Promise` objects.

```js
async function awaits(a, b) {
  console.log("awaits() starts");
  await new Promise((resolve) => setTimeout(resolve, 10));
  return a + b;
}

async function returns(a, b) {
  console.log("returns() starts");
  return a + b;
}

async function throws(a, b) {
  console.log("throws() starts");
  throw new Error(`${a} and ${b}`);
}

awaits(1, 2).then(console.log);
returns(3, 4).then(console.log);
throws(5, 6).catch(console.error);
Promise.resolve().then(() => console.log("Promise.resolve"));
console.log("All functions called");
```

This outputs:

```plain
awaits() starts
returns() starts
throws() starts
All functions called
7
Error: 5 and 6
Promise.resolve
3
```

As you can see, all functions start executing synchronously. The promises returned by `returns(3, 4)` and `throws(5, 6)` settle as soon as they return because they contain no `await`, so the output is logged before `Promise.resolve`. The settled result of `awaits()` is only received after the `setTimeout` finishes after 10ms.

### Calling a generator function

Generator functions return `Generator` objects. The function execution is suspended until `next()` is called.

```js
function* yieldTwo(a, b) {
  yield a;
  yield b;
  return "done";
}

const gen = yieldTwo(1, 2);
console.log(gen.next()); // {value: 1, done: false}
console.log(gen.next()); // {value: 2, done: false}
console.log(gen.next()); // {value: "done", done: true}
```

See the [Iterators and generators](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Iterators_and_generators) guide for more information about how they work.

### Calling an async generator function

Async generator functions return `AsyncGenerator` objects. The function execution is suspended until `next()` is called.

```js
async function* yieldTwo(a, b) {
  await new Promise((resolve) => setTimeout(resolve, 10));
  yield a;
  await new Promise((resolve) => setTimeout(resolve, 10));
  yield b;
  await new Promise((resolve) => setTimeout(resolve, 10));
  return "done";
}

const gen = yieldTwo(1, 2);
console.log(await gen.next()); // {value: 1, done: false}
console.log(await gen.next()); // {value: 2, done: false}
console.log(await gen.next()); // {value: "done", done: true}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/Function_call. Licence: CC BY-SA 2.5, code examples CC0.
