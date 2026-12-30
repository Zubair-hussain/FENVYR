# Thread states and the global interpreter lock: Detaching the thread state from extension code

Most extension code manipulating the `thread state` has the following simple
structure:

```python
Save the thread state in a local variable.
... Do some blocking I/O operation ...
Restore the thread state from the local variable.
```

This is so common that a pair of macros exists to simplify it:

```python
Py_BEGIN_ALLOW_THREADS
... Do some blocking I/O operation ...
Py_END_ALLOW_THREADS
```

The `Py_BEGIN_ALLOW_THREADS` macro opens a new block and declares a
hidden local variable; the `Py_END_ALLOW_THREADS` macro closes the
block.

The block above expands to the following code:

```python
PyThreadState *_save;

_save = PyEval_SaveThread();
... Do some blocking I/O operation ...
PyEval_RestoreThread(_save);
```

Here is how these functions work:

The attached thread state implies that the GIL is held for the interpreter.
To detach it, `PyEval_SaveThread` is called and the result is stored
in a local variable.

By detaching the thread state, the GIL is released, which allows other threads
to attach to the interpreter and execute while the current thread performs
blocking I/O. When the I/O operation is complete, the old thread state is
reattached by calling `PyEval_RestoreThread`, which will wait until
the GIL can be acquired.

**Note:**
   Performing blocking I/O is the most common use case for detaching
   the thread state, but it is also useful to call it over long-running
   native code that doesn't need access to Python objects or Python's C API.
   For example, the standard `zlib` and `hashlib` modules detach the
   `thread state` when compressing or hashing
   data.

On a `free-threaded build`, the `GIL` is usually out of the question,
but **detaching the thread state is still required**, because the interpreter
periodically needs to block all threads to get a consistent view of Python objects
without the risk of race conditions.
For example, CPython currently suspends all threads for a short period of time
while running the garbage collector.

**Warning:**

   Detaching the thread state can lead to unexpected behavior during interpreter
   finalization. See `cautions-regarding-runtime-finalization` for more
   details.

### APIs

The following macros are normally used without a trailing semicolon; look for
example usage in the Python source distribution.

**Note:**

    These macros are still necessary on the `free-threaded build` to prevent
    deadlocks.

**`Py_BEGIN_ALLOW_THREADS`**

   This macro expands to `{ PyThreadState *_save; _save = PyEval_SaveThread();`.
   Note that it contains an opening brace; it must be matched with a following
   `Py_END_ALLOW_THREADS` macro.  See above for further discussion of this
   macro.

**`Py_END_ALLOW_THREADS`**

   This macro expands to `PyEval_RestoreThread(_save); }`. Note that it contains
   a closing brace; it must be matched with an earlier
   `Py_BEGIN_ALLOW_THREADS` macro.  See above for further discussion of
   this macro.

**`Py_BLOCK_THREADS`**

   This macro expands to `PyEval_RestoreThread(_save);`: it is equivalent to
   `Py_END_ALLOW_THREADS` without the closing brace.

**`Py_UNBLOCK_THREADS`**

   This macro expands to `_save = PyEval_SaveThread();`: it is equivalent to
   `Py_BEGIN_ALLOW_THREADS` without the opening brace and variable
   declaration.

---
Source: Python documentation, https://docs.python.org/3/c-api/threads.html. Licence: PSF License 2, examples 0BSD.
