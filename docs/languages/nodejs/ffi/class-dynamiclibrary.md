# FFI: Class: DynamicLibrary

Represents a loaded dynamic library.

### `new DynamicLibrary(path)`

* `path` {string|null} Path to a dynamic library, or `null` to resolve symbols
  from the current process image.

Loads the dynamic library without resolving any functions eagerly.

On Windows passing `null` is not supported.

A `path` inside a mounted [virtual file system][] loads the same way as
with [`ffi.dlopen()`][].

```cjs
const { DynamicLibrary, suffix } = require('node:ffi');

const lib = new DynamicLibrary(`./mylib.${suffix}`);
```

### `library.path`

* {string}

The path used to load the library.

### `library.functions`

* {Object}

An object containing previously resolved function wrappers.

### `library.symbols`

* {Object}

An object containing previously resolved symbol addresses as `bigint` values.

### `library.close()`

Closes the library handle.

`DynamicLibrary` implements the explicit resource management protocol, so a
library instance can be managed with the [`using`][] declaration. Leaving the
enclosing scope invokes `library.close()` automatically.

```mjs
import { DynamicLibrary, suffix } from 'node:ffi';

{
  using lib = new DynamicLibrary(`./mylib.${suffix}`);
  // Use `lib` here; `lib.close()` is called when the block exits.
}
```

Calling `library.close()` (or disposing the library) more than once is a no-op.

After a library has been closed:

* Resolved function wrappers become invalid.
* Further symbol and function resolution throws.
* Registered callbacks are invalidated.

Closing a library does not make previously exported callback pointers safe to
reuse. Node.js does not track or revoke callback pointers that have already
been handed to native code.

If native code still holds a callback pointer after `library.close()` or after
`library.unregisterCallback(pointer)`, invoking that pointer has undefined
behavior, is not allowed, and is dangerous: it can crash the process, produce
incorrect output, or corrupt memory. Native code must stop using callback
addresses before the library is closed or before the callback is unregistered.

Calling `library.close()` while the library has an active callback throws
[`ERR_INVALID_STATE`](errors.md#err_invalid_state) without closing the library.
The callback must return before the library can be closed.

### `library[Symbol.dispose]()`

Calls `library.close()`. This allows `DynamicLibrary` instances to be used with
the [`using`][] declaration for automatic cleanup when the enclosing scope
exits. It is a no-op on a library that has already been closed.

### `library.getFunction(name, signature)`

* `name` {string}
* `signature` {Object}
* Returns: {Function}

Resolves a symbol and returns a callable JavaScript wrapper.

The returned function has a `.pointer` property containing the native function
address as a `bigint`.

If the same symbol has already been resolved, requesting it again with a
different signature throws. Requesting it again with the same signature returns
the same function, as does reading it from [`library.functions`][].

```cjs
const { DynamicLibrary, suffix } = require('node:ffi');

const lib = new DynamicLibrary(`./mylib.${suffix}`);
const add = lib.getFunction('add_i32', {
  arguments: ['int32', 'int32'],
  return: 'int32',
});

console.log(add(20, 22));
console.log(add.pointer);
```

### `library.toFunction(pointer, signature)`

* `pointer` {bigint}
* `signature` {Object}
* Returns: {Function}

Creates a callable JavaScript wrapper for a native function address. The pointer
must be a nonzero, non-negative `bigint` that fits the platform's pointer width.
It can come from a resolved symbol, a native function's return value, or a
function pointer stored in native memory, such as a vtable slot.

```cjs
const { DynamicLibrary, suffix } = require('node:ffi');

const lib = new DynamicLibrary(`./mylib.${suffix}`);
try {
  const address = lib.getSymbol('add_i32');
  const add = lib.toFunction(address, {
    arguments: ['int32', 'int32'],
    return: 'int32',
  });
  console.log(add(20, 22));
  console.log(add.pointer === address);
} finally {
  lib.close();
}
```

Argument and return conversions follow the same rules as `getFunction()`.
This method supports fixed signatures using the platform's default calling
convention. Explicit calling convention selection and structures passed or
returned by value are not supported.

Each call creates a distinct wrapper. Multiple signatures can be associated
with the same address, but the caller is responsible for their correctness.
These wrappers do not appear in `library.functions`, `library.getFunctions()`,
`library.symbols`, or `library.getSymbols()` unless a symbol was separately
resolved by name. They use the generic libffi call path rather than Fast API
or SharedBuffer invokers.

The wrapper keeps the associated library alive. Calling it after
`library.close()` throws `ERR_FFI_LIBRARY_CLOSED`. FFI permission is required
when creating the wrapper, including after permission has been revoked on an
already-open library.

**The associated library does not establish ownership or validity of the
address.** Node.js cannot determine whether the pointer refers to executable
code, matches the signature, or is still valid. Passing a data pointer, using
an incorrect signature, or calling code that has been unloaded can crash the
process or corrupt memory.

The caller must keep the actual code and any native object used by the call
alive. For example, associating a COM vtable method with `ole32.dll` does not
retain the COM object or the module implementing that method. The caller must
manage its native references and lifetime. A wrapper for a callback pointer
also becomes unsafe if that callback is unregistered, even if the associated
library remains open.

### `library.getFunctions([definitions])`

* `definitions` {Object}
* Returns: {Object}

When `definitions` is provided, resolves each named symbol and returns an
object containing callable wrappers.

When `definitions` is omitted, returns wrappers for all functions that have
already been resolved on the library.

### `library.getSymbol(name)`

* `name` {string}
* Returns: {bigint}

Resolves a symbol and returns its native address as a `bigint`.

### `library.getSymbols()`

* Returns: {Object}

Returns an object containing all previously resolved symbol addresses.

### `library.registerCallback([signature,] callback)`

* `signature` {Object}
* `callback` {Function}
* Returns: {bigint}

Creates a native callback pointer backed by a JavaScript function.

If libffi cannot allocate a closure and executable memory is unavailable, this
method throws [`ERR_RX_MEMORY_NOT_SUPPORTED`](errors.md#err_rx_memory_not_supported).
Other closure allocation failures throw `ERR_FFI_CALL_FAILED`. Platform-specific
libffi implementations may provide callbacks without dynamically generated code.

When `signature` is omitted, the callback uses a default `void ()` signature.

The return value is the callback pointer address as a `bigint`. It can be
passed to native functions expecting a callback pointer.

While a library has registered callbacks, it is not garbage collected, even if
no JavaScript references to it remain. This keeps callback pointers held by
native code valid until `library.unregisterCallback(pointer)` or
`library.close()` is called. Unregister callbacks or close the library when
they are no longer needed to avoid leaking it.

```cjs
const { DynamicLibrary, suffix } = require('node:ffi');

const lib = new DynamicLibrary(`./mylib.${suffix}`);

const callback = lib.registerCallback(
  { arguments: ['int32'], return: 'int32' },
  (value) => value * 2,
);
```

Callbacks are subject to the following restrictions:

* They must be invoked on the same system thread where they were created.
* They must not throw exceptions.
* They must not return promises.
* They must return a value compatible with the declared return type.

If the thread running a callback is stopped while the callback executes, for
example by `worker.terminate()`, by `process.exit()` in a Worker, or by the
main thread exiting, only that thread stops. The callback returns to native
code without a value: non-void return values are zero-initialized, so native
code receives `0`, `false`, or a null pointer. Native code that does not
handle such a value, for example by dereferencing a returned null pointer, can
crash the process.

### `library.unregisterCallback(pointer)`

* `pointer` {bigint}

Releases a callback previously created with `library.registerCallback()`.

Calling `library.unregisterCallback(pointer)` for a callback that is currently
executing throws [`ERR_INVALID_STATE`](errors.md#err_invalid_state) without
releasing the callback. The callback must return before it can be unregistered.

After `library.unregisterCallback(pointer)` returns, invoking that callback
pointer from native code has undefined behavior, is not allowed, and is
dangerous: it can crash the process, produce incorrect output, or corrupt
memory.

### `library.refCallback(pointer)`

* `pointer` {bigint}

Keeps the callback strongly referenced by JavaScript.

Throws `ERR_INVALID_ARG_VALUE` if the callback function has already been
garbage collected after a previous `library.unrefCallback(pointer)` call, since
a collected function cannot be referenced again.

### `library.unrefCallback(pointer)`

* `pointer` {bigint}

Allows the callback to become weakly referenced by JavaScript.

If the callback function is later garbage collected, subsequent native
invocations become a no-op. Non-void return values are zero-initialized before
returning to native code.

Throws `ERR_INVALID_ARG_VALUE` if the callback function has already been
garbage collected.

---
Source: Node.js documentation, https://nodejs.org/api/ffi.html. Licence: MIT.
