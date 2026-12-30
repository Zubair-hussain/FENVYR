# Exception Handling: Exception and warning types

All standard Python exceptions and warning categories are available as global
variables whose names are `PyExc_` followed by the Python exception name.
These have the type `PyObject*`; they are all class objects.

For completeness, here are all the variables:

### Exception types

   These pointers are part of the `Stable ABI` since the
   version in the *S.ABI* column (or since 3.2 when *S.ABI* is empty).
   Exceptions marked N/A are *not* part of the Stable ABI.

   When compiling for Stable ABI 3.16 and above, these are defined as
   macros that call `Py_GetConstantBorrowed`.

      :align: left

      * * C name
        * .. stable-abi-note:

```python
S.ABI
```

        * Python name
      * * .. c:var:: PyObject *PyExc_BaseException
        *
        * `BaseException`
      * * .. c:var:: PyObject *PyExc_BaseExceptionGroup
        * 3.11
        * `BaseExceptionGroup`
      * * .. c:var:: PyObject *PyExc_Exception
        *
        * `Exception`
      * * .. c:var:: PyObject *PyExc_ArithmeticError
        *
        * `ArithmeticError`
      * * .. c:var:: PyObject *PyExc_AssertionError
        *
        * `AssertionError`
      * * .. c:var:: PyObject *PyExc_AttributeError
        *
        * `AttributeError`
      * * .. c:var:: PyObject *PyExc_BlockingIOError
        * 3.7
        * `BlockingIOError`
      * * .. c:var:: PyObject *PyExc_BrokenPipeError
        * 3.7
        * `BrokenPipeError`
      * * .. c:var:: PyObject *PyExc_BufferError
        *
        * `BufferError`
      * * .. c:var:: PyObject *PyExc_ChildProcessError
        * 3.7
        * `ChildProcessError`
      * * .. c:var:: PyObject *PyExc_ConnectionAbortedError
        * 3.7
        * `ConnectionAbortedError`
      * * .. c:var:: PyObject *PyExc_ConnectionError
        * 3.7
        * `ConnectionError`
      * * .. c:var:: PyObject *PyExc_ConnectionRefusedError
        * 3.7
        * `ConnectionRefusedError`
      * * .. c:var:: PyObject *PyExc_ConnectionResetError
        * 3.7
        * `ConnectionResetError`
      * * .. c:var:: PyObject *PyExc_EOFError
        *
        * `EOFError`
      * * .. c:var:: PyObject *PyExc_FileExistsError
        * 3.7
        * `FileExistsError`
      * * .. c:var:: PyObject *PyExc_FileNotFoundError
        * 3.7
        * `FileNotFoundError`
      * * .. c:var:: PyObject *PyExc_FloatingPointError
        *
        * `FloatingPointError`
      * * .. c:var:: PyObject *PyExc_GeneratorExit
        *
        * `GeneratorExit`
      * * .. c:var:: PyObject *PyExc_ImportCycleError
        * N/A
        * `ImportCycleError`
      * * .. c:var:: PyObject *PyExc_ImportError
        *
        * `ImportError`
      * * .. c:var:: PyObject *PyExc_IndentationError
        *
        * `IndentationError`
      * * .. c:var:: PyObject *PyExc_IndexError
        *
        * `IndexError`
      * * .. c:var:: PyObject *PyExc_InterruptedError
        * 3.7
        * `InterruptedError`
      * * .. c:var:: PyObject *PyExc_IsADirectoryError
        * 3.7
        * `IsADirectoryError`
      * * .. c:var:: PyObject *PyExc_KeyError
        *
        * `KeyError`
      * * .. c:var:: PyObject *PyExc_KeyboardInterrupt
        *
        * `KeyboardInterrupt`
      * * .. c:var:: PyObject *PyExc_LookupError
        *
        * `LookupError`
      * * .. c:var:: PyObject *PyExc_MemoryError
        *
        * `MemoryError`
      * * .. c:var:: PyObject *PyExc_ModuleNotFoundError
        * 3.6
        * `ModuleNotFoundError`
      * * .. c:var:: PyObject *PyExc_NameError
        *
        * `NameError`
      * * .. c:var:: PyObject *PyExc_NotADirectoryError
        * 3.7
        * `NotADirectoryError`
      * * .. c:var:: PyObject *PyExc_NotImplementedError
        *
        * `NotImplementedError`
      * * .. c:var:: PyObject *PyExc_OSError
        *
        * `OSError`
      * * .. c:var:: PyObject *PyExc_OverflowError
        *
        * `OverflowError`
      * * .. c:var:: PyObject *PyExc_PermissionError
        * 3.7
        * `PermissionError`
      * * .. c:var:: PyObject *PyExc_ProcessLookupError
        * 3.7
        * `ProcessLookupError`
      * * .. c:var:: PyObject *PyExc_PythonFinalizationError
        *
        * `PythonFinalizationError`
      * * .. c:var:: PyObject *PyExc_RecursionError
        * 3.7
        * `RecursionError`
      * * .. c:var:: PyObject *PyExc_ReferenceError
        *
        * `ReferenceError`
      * * .. c:var:: PyObject *PyExc_RuntimeError
        *
        * `RuntimeError`
      * * .. c:var:: PyObject *PyExc_StopAsyncIteration
        * 3.7
        * `StopAsyncIteration`
      * * .. c:var:: PyObject *PyExc_StopIteration
        *
        * `StopIteration`
      * * .. c:var:: PyObject *PyExc_SyntaxError
        *
        * `SyntaxError`
      * * .. c:var:: PyObject *PyExc_SystemError
        *
        * `SystemError`
      * * .. c:var:: PyObject *PyExc_SystemExit
        *
        * `SystemExit`
      * * .. c:var:: PyObject *PyExc_TabError
        *
        * `TabError`
      * * .. c:var:: PyObject *PyExc_TimeoutError
        * 3.7
        * `TimeoutError`
      * * .. c:var:: PyObject *PyExc_TypeError
        *
        * `TypeError`
      * * .. c:var:: PyObject *PyExc_UnboundLocalError
        *
        * `UnboundLocalError`
      * * .. c:var:: PyObject *PyExc_UnicodeDecodeError
        *
        * `UnicodeDecodeError`
      * * .. c:var:: PyObject *PyExc_UnicodeEncodeError
        *
        * `UnicodeEncodeError`
      * * .. c:var:: PyObject *PyExc_UnicodeError
        *
        * `UnicodeError`
      * * .. c:var:: PyObject *PyExc_UnicodeTranslateError
        *
        * `UnicodeTranslateError`
      * * .. c:var:: PyObject *PyExc_ValueError
        *
        * `ValueError`
      * * .. c:var:: PyObject *PyExc_ZeroDivisionError
        *
        * `ZeroDivisionError`

New in version 3.3
   `PyExc_BlockingIOError`, `PyExc_BrokenPipeError`,
   `PyExc_ChildProcessError`, `PyExc_ConnectionError`,
   `PyExc_ConnectionAbortedError`, `PyExc_ConnectionRefusedError`,
   `PyExc_ConnectionResetError`, `PyExc_FileExistsError`,
   `PyExc_FileNotFoundError`, `PyExc_InterruptedError`,
   `PyExc_IsADirectoryError`, `PyExc_NotADirectoryError`,
   `PyExc_PermissionError`, `PyExc_ProcessLookupError`
   and `PyExc_TimeoutError` were introduced following `3151`.

New in version 3.5
   `PyExc_StopAsyncIteration` and `PyExc_RecursionError`.

New in version 3.6
   `PyExc_ModuleNotFoundError`.

New in version 3.11
   `PyExc_BaseExceptionGroup`.

### OSError aliases

The following are `soft deprecated` compatibility aliases
to `PyExc_OSError`.

   These pointers are part of the `Stable ABI` since the
   version in the *S.ABI* column (or since 3.2 when *S.ABI* is empty).

   When compiling for Stable ABI 3.16 and above, they are defined as
   aliases of `PyExc_OSError`.

   **`PyObject *PyExc_EnvironmentError`**

         Use `PyExc_OSError` instead.

   **`PyObject *PyExc_IOError`**

         Use `PyExc_OSError` instead.

   **`PyObject *PyExc_WindowsError`**

         Use `PyExc_OSError` instead.

### Warning types

   These pointers are part of the `Stable ABI` since the
   version in the *S.ABI* column (or since 3.2 when *S.ABI* is empty).

   When compiling for Stable ABI 3.16 and above, they are defined as
   macros that call `Py_GetConstantBorrowed`.

      :align: left

      * * C name
        * .. stable-abi-note:

```python
S.ABI
```

        * Python name
      * * .. c:var:: PyObject *PyExc_Warning
        *
        * `Warning`
      * * .. c:var:: PyObject *PyExc_BytesWarning
        *
        * `BytesWarning`
      * * .. c:var:: PyObject *PyExc_DeprecationWarning
        *
        * `DeprecationWarning`
      * * .. c:var:: PyObject *PyExc_EncodingWarning
        * 3.10
        * `EncodingWarning`
      * * .. c:var:: PyObject *PyExc_FutureWarning
        *
        * `FutureWarning`
      * * .. c:var:: PyObject *PyExc_ImportWarning
        *
        * `ImportWarning`
      * * .. c:var:: PyObject *PyExc_PendingDeprecationWarning
        *
        * `PendingDeprecationWarning`
      * * .. c:var:: PyObject *PyExc_ResourceWarning
        * 3.7
        * `ResourceWarning`
      * * .. c:var:: PyObject *PyExc_RuntimeWarning
        *
        * `RuntimeWarning`
      * * .. c:var:: PyObject *PyExc_SyntaxWarning
        *
        * `SyntaxWarning`
      * * .. c:var:: PyObject *PyExc_UnicodeWarning
        *
        * `UnicodeWarning`
      * * .. c:var:: PyObject *PyExc_UserWarning
        *
        * `UserWarning`

New in version 3.2
   `PyExc_ResourceWarning`.

New in version 3.10
   `PyExc_EncodingWarning`.

---
Source: Python documentation, https://docs.python.org/3/c-api/exceptions.html. Licence: PSF License 2, examples 0BSD.
