# Test runner: Class: MockFunctionContext

The `MockFunctionContext` class is used to inspect or manipulate the behavior of
mocks created via the [`MockTracker`][] APIs.

### `ctx.calls`

* Type: {Array}

A getter that returns a copy of the internal array used to track calls to the
mock. Each entry in the array is an object with the following properties.

* `arguments` {Array} An array of the arguments passed to the mock function.
* `error` {any} If the mocked function threw then this property contains the
  thrown value. **Default:** `undefined`.
* `result` {any} The value returned by the mocked function.
* `stack` {Error} An `Error` object whose stack can be used to determine the
  callsite of the mocked function invocation.
* `target` {Function|undefined} If the mocked function is a constructor, this
  field contains the class being constructed. Otherwise this will be
  `undefined`.
* `this` {any} The mocked function's `this` value.

### `ctx.callCount()`

* Returns: {integer} The number of times that this mock has been invoked.

This function returns the number of times that this mock has been invoked. This
function is more efficient than checking `ctx.calls.length` because `ctx.calls`
is a getter that creates a copy of the internal call tracking array.

### `ctx.mockImplementation(implementation)`

* `implementation` {Function|AsyncFunction} The function to be used as the
  mock's new implementation.

This function is used to change the behavior of an existing mock.

The following example creates a mock function using `t.mock.fn()`, calls the
mock function, and then changes the mock implementation to a different function.

```js
test('changes a mock behavior', (t) => {
  let cnt = 0;

  function addOne() {
    cnt++;
    return cnt;
  }

  function addTwo() {
    cnt += 2;
    return cnt;
  }

  const fn = t.mock.fn(addOne);

  assert.strictEqual(fn(), 1);
  fn.mock.mockImplementation(addTwo);
  assert.strictEqual(fn(), 3);
  assert.strictEqual(fn(), 5);
});
```

### `ctx.mockImplementationOnce(implementation[, onCall])`

* `implementation` {Function|AsyncFunction} The function to be used as the
  mock's implementation for the invocation number specified by `onCall`.
* `onCall` {integer} The invocation number that will use `implementation`. If
  the specified invocation has already occurred then an exception is thrown.
  **Default:** The number of the next invocation.

This function is used to change the behavior of an existing mock for a single
invocation. Once invocation `onCall` has occurred, the mock will revert to
whatever behavior it would have used had `mockImplementationOnce()` not been
called.

The following example creates a mock function using `t.mock.fn()`, calls the
mock function, changes the mock implementation to a different function for the
next invocation, and then resumes its previous behavior.

```js
test('changes a mock behavior once', (t) => {
  let cnt = 0;

  function addOne() {
    cnt++;
    return cnt;
  }

  function addTwo() {
    cnt += 2;
    return cnt;
  }

  const fn = t.mock.fn(addOne);

  assert.strictEqual(fn(), 1);
  fn.mock.mockImplementationOnce(addTwo);
  assert.strictEqual(fn(), 3);
  assert.strictEqual(fn(), 4);
});
```

### `ctx.mockRejectedValue(reason)`

* `reason` {any} The value the returned promise rejects with.

Changes the mock's implementation to a function that returns a promise rejected
with `reason`. This is shorthand for
`ctx.mockImplementation(() => Promise.reject(reason))`.

```js
test('mocks a rejected value', async (t) => {
  const fn = t.mock.fn();

  fn.mock.mockRejectedValue(new Error('boom'));
  await assert.rejects(fn(), { message: 'boom' });
});
```

### `ctx.mockResolvedValue(value)`

* `value` {any} The value the returned promise resolves with.

Changes the mock's implementation to a function that returns a promise resolved
with `value`. This is shorthand for
`ctx.mockImplementation(() => Promise.resolve(value))`.

```js
test('mocks a resolved value', async (t) => {
  const fn = t.mock.fn();

  fn.mock.mockResolvedValue(42);
  assert.strictEqual(await fn(), 42);
});
```

### `ctx.mockReturnValue(value)`

* `value` {any} The value returned by the mock.

Changes the mock's implementation to a function that returns `value`. This is
shorthand for `ctx.mockImplementation(() => value)`.

```js
test('mocks a return value', (t) => {
  const fn = t.mock.fn();

  fn.mock.mockReturnValue(42);
  assert.strictEqual(fn(), 42);
  assert.strictEqual(fn(), 42);
});
```

### `ctx.mockThrownValue(value)`

* `value` {any} The value thrown by the mock.

Changes the mock's implementation to a function that throws `value`. This is
shorthand for `ctx.mockImplementation(() => { throw value; })`.

```js
test('mocks a thrown value', (t) => {
  const fn = t.mock.fn();

  fn.mock.mockThrownValue(new Error('boom'));
  assert.throws(fn, { message: 'boom' });
});
```

### `ctx.resetCalls()`

Resets the call history of the mock function.

### `ctx.restore()`

Resets the implementation of the mock function to its original behavior. The
mock can still be used after calling this function.

---
Source: Node.js documentation, https://nodejs.org/api/test.html. Licence: MIT.
