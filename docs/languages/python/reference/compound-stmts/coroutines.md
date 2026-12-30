# Compound statements: Coroutines

New in version 3.5

### Coroutine function definition

```python
async_funcdef: [`decorators`] "async" "def" `funcname` "(" [`parameter_list`] ")"
             : ["->" `expression`] ":" `suite`
```

Execution of Python coroutines can be suspended and resumed at many points
(see `coroutine`). `await` expressions, `async for` and
`async with` can only be used in the body of a coroutine function.

Functions defined with `async def` syntax are always coroutine functions,
even if they do not contain `await` or `async` keywords.

It is a `SyntaxError` to use a `yield from` expression inside the body
of a coroutine function.

An example of a coroutine function:

```python
async def func(param1, param2):
    do_stuff()
    await some_coroutine()
```

Changed in version 3.7
   `await` and `async` are now keywords; previously they were only
   treated as such inside the body of a coroutine function.

### The `async for` statement

```python
async_for_stmt: "async" `for_stmt`
```

An `asynchronous iterable` provides an `__aiter__` method that directly
returns an `asynchronous iterator`, which can call asynchronous code in
its `__anext__` method.

The `async for` statement allows convenient iteration over asynchronous
iterables.

The following code:

```python
async for TARGET in ITER:
    SUITE
else:
    SUITE2
```

Is semantically equivalent to:

```python
iter = (ITER).__aiter__()
running = True

while running:
    try:
        TARGET = await iter.__anext__()
    except StopAsyncIteration:
        running = False
    else:
        SUITE
else:
    SUITE2
```

except that implicit `special method lookup` is used
for `object.__aiter__` and `object.__anext__`.

It is a `SyntaxError` to use an `async for` statement outside the
body of a coroutine function.

### The `async with` statement

```python
async_with_stmt: "async" `with_stmt`
```

An `asynchronous context manager` is a `context manager` that is
able to suspend execution in its *enter* and *exit* methods.

The following code:

```python
async with EXPRESSION as TARGET:
    SUITE
```

is semantically equivalent to:

```python
manager = (EXPRESSION)
aenter = manager.__aenter__
aexit = manager.__aexit__
value = await aenter()
hit_except = False

try:
    TARGET = value
    SUITE
except:
    hit_except = True
    if not await aexit(*sys.exc_info()):
        raise
finally:
    if not hit_except:
        await aexit(None, None, None)
```

except that implicit `special method lookup` is used
for `object.__aenter__` and `object.__aexit__`.

It is a `SyntaxError` to use an `async with` statement outside the
body of a coroutine function.

**See also:**

   `492` - Coroutines with async and await syntax
      The proposal that made coroutines a proper standalone concept in Python,
      and added supporting syntax.

---
Source: Python documentation, https://docs.python.org/3/reference/compound_stmts.html. Licence: PSF License 2, examples 0BSD.
