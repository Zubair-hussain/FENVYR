# ctypes --- A foreign function library for Python: ctypes reference

### Loading shared libraries

There are several ways to load shared libraries into the Python process.  One
way is to instantiate `CDLL` or one of its subclasses:

**`CDLL(name, mode=DEFAULT_MODE, handle=None, use_errno=False, use_last_error=False, winmode=None)`**

   Represents a loaded shared library.

   Functions in this library use the standard C calling convention, and are
   assumed to return `int`.
   The Python `global interpreter lock` is released before calling any
   function exported by these libraries, and reacquired afterwards.
   For different function behavior, use a subclass: `ctypes.OleDLL`,
   `ctypes.WinDLL`, or `ctypes.PyDLL`.

   If you have an existing `handle` to an already
   loaded shared library, it can be passed as the *handle* argument to wrap
   the opened library in a new `CDLL` object.
   In this case, *name* is only used to set the `ctypes.CDLL._name`
   attribute, but it may be adjusted and/or validated.

   If *handle* is `None`, the underlying platform's `dlopen(3)` or
   LoadLibraryExW function is used to load the library into
   the process, and to get a handle to it.

   *name* is the pathname of the shared library to open.
   If *name* does not contain a path separator, the library is found
   in a platform-specific way.

   On Windows, the `.DLL` suffix may be missing. (For details, see
   LoadLibraryExW documentation.)
   Other platform-specific prefixes and suffixes (for example, `lib`,
   `.so`, `.dylib`, or version numbers) must be present in *name*;
   they are not added automatically.
   See `ctypes-finding-shared-libraries` for more information.

   On non-Windows systems, *name* can  be `None`. In this case,
   `dlopen` is called with `NULL`, which opens the main program
   as a "library".
   (Some systems do the same if *name* is empty; `None`/`NULL` is more
   portable.)

   **Admonition:** CPython implementation detail

      Since CPython is linked to `libc`, a `None` *name* is often used
      to access the C standard library:

```python
>>> printf = ctypes.CDLL(None).printf
>>> printf.argtypes = [ctypes.c_char_p]
>>> printf(b"hello\n")
hello
6
```

      To access the Python C API, prefer `ctypes.pythonapi` which
      works across platforms.

   The *mode* parameter can be used to specify how the library is loaded.  For
   details, consult the `dlopen(3)` manpage.  On Windows, *mode* is
   ignored.  On posix systems, RTLD_NOW is always added, and is not
   configurable.

   The *use_errno* parameter, when set to true, enables a ctypes mechanism that
   allows accessing the system `errno` error number in a safe way.
   `ctypes` maintains a thread-local copy of the system's `errno`
   variable; if you call foreign functions created with `use_errno=True` then the
   `errno` value before the function call is swapped with the ctypes private
   copy, the same happens immediately after the function call. This mechanism only
   works for libraries that use the same C runtime library as the interpreter itself.
   A library linked against a different C runtime (for example, a different CRT on
   Windows) has its own `errno`, which `ctypes` cannot observe.

   The function `ctypes.get_errno` returns the value of the ctypes private
   copy, and the function `ctypes.set_errno` changes the ctypes private copy
   to a new value and returns the former value.

   The *use_last_error* parameter, when set to true, enables the same mechanism for
   the Windows error code which is managed by the `GetLastError` and
   `SetLastError` Windows API functions; `ctypes.get_last_error` and
   `ctypes.set_last_error` are used to request and change the ctypes private
   copy of the windows error code.

   The *winmode* parameter is used on Windows to specify how the library is loaded
   (since *mode* is ignored). It takes any value that is valid for the Win32 API
   LoadLibraryExW flags parameter. When omitted, the default is to use the
   flags that result in the most secure DLL load, which avoids issues such as DLL
   hijacking. Passing the full path to the DLL is the safest way to ensure the
   correct library and dependencies are loaded.

   On Windows creating a `CDLL` instance may fail even if the DLL name
   exists. When a dependent DLL of the loaded DLL is not found, a
   `OSError` error is raised with the message *"[WinError 126] The
   specified module could not be found".* This error message does not contain
   the name of the missing DLL because the Windows API does not return this
   information making this error hard to diagnose. To resolve this error and
   determine which DLL is not found, you need to find the list of dependent
   DLLs and determine which one is not found using Windows debugging and
   tracing tools.

   **See also:**

      [Microsoft DUMPBIN tool](https://learn.microsoft.com/en-us/cpp/build/reference/dumpbin-reference?view=msvc-170)
      -- A tool to find DLL dependents.

   Changed in version 3.8
      Added *winmode* parameter.

   Changed in version 3.12

      The *name* parameter can now be a `path-like object`.

   Instances of this class have no public methods.  Functions exported by the
   shared library can be accessed as attributes or by index.  Please note that
   accessing the function through an attribute caches the result and therefore
   accessing it repeatedly returns the same object each time.  On the other hand,
   accessing it through an index returns a new object each time:

```python
>>> from ctypes import CDLL
>>> libc = CDLL("libc.so.6")  # On Linux
>>> libc.time == libc.time
True
>>> libc['time'] == libc['time']
False
```

   The following public attributes are available. Their name starts with an
   underscore to not clash with exported function names:

   **`_handle`**

      The system handle used to access the library.

   **`_name`**

      The name of the library passed in the constructor.

**`OleDLL`**

   See `ctypes.CDLL`, the superclass, for common information.

   Functions in this library use the `stdcall` calling convention, and are
   assumed to return the windows specific `HRESULT` code.  `HRESULT`
   values contain information specifying whether the function call failed or
   succeeded, together with additional error code.  If the return value signals a
   failure, an `OSError` is automatically raised.

   Changed in version 3.3
      `WindowsError` used to be raised,
      which is now an alias of `OSError`.

**`WinDLL`**

   See `ctypes.CDLL`, the superclass, for common information.

   Functions in these libraries use the `stdcall` calling convention, and are
   assumed to return `int` by default.

**`PyDLL`**

   See `ctypes.CDLL`, the superclass, for common information.

   When functions in this library are called, the
   Python GIL is *not* released during the function call, and after the function
   execution the Python error flag is checked. If the error flag is set, a Python
   exception is raised.

   Thus, this is only useful to call Python C API functions directly.

**`RTLD_GLOBAL`**

   Flag to use as *mode* parameter.  On platforms where this flag is not available,
   it is defined as the integer zero.

**`RTLD_LOCAL`**

   Flag to use as *mode* parameter.  On platforms where this is not available, it
   is the same as *RTLD_GLOBAL*.

**`DEFAULT_MODE`**

   The default mode which is used to load shared libraries.  On OSX 10.3, this is
   *RTLD_GLOBAL*, otherwise it is the same as *RTLD_LOCAL*.

Shared libraries can also be loaded by using one of the prefabricated objects,
which are instances of the `LibraryLoader` class, either by calling the
`LibraryLoader.LoadLibrary` method, or by retrieving the library as
attribute of the loader instance.

**`LibraryLoader(dlltype)`**

   Class which loads shared libraries.  *dlltype* should be one of the
   `CDLL`, `PyDLL`, `WinDLL`, or `OleDLL` types.

   `__getattr__` has special behavior: It allows loading a shared library by
   accessing it as attribute of a library loader instance.  The result is cached,
   so repeated attribute accesses return the same library each time.

   **`LoadLibrary(name)`**

      Load a shared library into the process and return it.  This method always
      returns a new instance of the library.

These prefabricated library loaders are available:

   **`cdll`**

      Creates `CDLL` instances.

   **`windll`**

      Creates `WinDLL` instances.

   **`oledll`**

      Creates `OleDLL` instances.

   **`pydll`**

      Creates `PyDLL` instances.

   **`pythonapi`**

      An instance of `PyDLL` that exposes Python C API functions as
      attributes.  Note that all these functions are assumed to return C
      `int`, which is of course not always the truth, so you have to assign
      the correct `restype` attribute to use these functions.

      **Note:**

         If the Python interpreter is statically linked, this may be `None`.

### Finding shared libraries

When programming in a compiled language, shared libraries are accessed when
compiling/linking a program, and when the program is run.
The programmer specifies a short name; the C compiler, linker, and
runtime dynamic library loader then interact in system-specific ways to find
the filename of the library to load.

While the mapping from short names to filenames is not consistently exposed
by platforms, the `ctypes.util` module provides a function,
`find_library`, that attempts to match it.
However, as backwards compatibility concerns make it difficult to adjust
its behavior for new platforms and configurations, the function
is `soft deprecated`.

If wrapping a shared library with `ctypes`, consider determining the
shared library name at development time, and hardcoding it into the wrapper
module instead of using `find_library` to locate the library
at runtime.
Also consider adding a configuration option or environment variable to let
users select a library to use, and then perhaps use `find_library`
as a default or fallback.

**`find_library(name)`**

   :module: ctypes.util

   Try to find a library and return a pathname.

   *name* is the "short" library name without any prefix like `lib`,
   suffix like `.so`, `.dylib` or version number.
   (This is the form used for the posix linker option `-l`.)
   The result is in a format suitable for passing to `ctypes.CDLL`.

   If no library can be found, return `None`.

   The exact functionality is system dependent, and is *not guaranteed*
   to match the behavior of the compiler, linker, and loader used for
   (or by) Python.
   It is recommended to only use this function as a default or fallback,

      This function is kept for use in cases where it works, but not expected to
      be updated for additional platforms and configurations.

On Linux, `find_library` tries to run external
programs (`/sbin/ldconfig`, `gcc`, `objdump` and `ld`) to find the
library file.
If the output of these programs does not correspond to the dynamic
linker used by Python, the result of this function may be misleading.

Changed in version 3.6
   On Linux, the value of the environment variable `LD_LIBRARY_PATH` is used
   when searching for libraries, if a library cannot be found by any other means.

Here are some examples:

```python
>>> from ctypes.util import find_library
>>> find_library("m")
'libm.so.6'
>>> find_library("c")
'libc.so.6'
>>> find_library("bz2")
'libbz2.so.1.0'
>>>
```

On macOS and Android, `find_library` uses the system's
standard naming schemes and paths to locate the library, and returns a full
pathname if successful:

```python
>>> from ctypes.util import find_library
>>> find_library("c")
'/usr/lib/libc.dylib'
>>> find_library("m")
'/usr/lib/libm.dylib'
>>> find_library("bz2")
'/usr/lib/libbz2.dylib'
>>> find_library("AGL")
'/System/Library/Frameworks/AGL.framework/AGL'
>>>
```

On Windows, `find_library` searches along the system search path, and
returns the full pathname, but since there is no predefined naming scheme a call
like `find_library("c")` will fail and return `None`.

**`find_msvcrt()`**

   :module: ctypes.util

   Returns the filename of the VC runtime library used by Python,
   and by the extension modules.

   If the name of the library cannot be determined, `None` is returned.
   Notably, this will happen for recent versions of the VC runtime library,
   which are not directly loadable.

   If you need to free memory, for example, allocated by an extension module
   with a call to the `free(void *)`, it is important that you use the
   function in the same library that allocated the memory.

      This function now always returns `None`, as there are no more
      VC runtime DLLs that are a single file and supported by Microsoft.

### Listing loaded shared libraries

When writing code that relies on code loaded from shared libraries, it can be
useful to know which shared libraries have already been loaded into the current
process.

The `ctypes.util` module provides the `ctypes.util.dllist` function,
which calls the different APIs provided by the various platforms to help determine
which shared libraries have already been loaded into the current process.

The exact output of this function will be system dependent. On most platforms,
the first entry of this list represents the current process itself, which may
be an empty string.
For example, on glibc-based Linux, the return may look like:

```python
>>> from ctypes.util import dllist
>>> dllist()
['', 'linux-vdso.so.1', '/lib/x86_64-linux-gnu/libm.so.6', '/lib/x86_64-linux-gnu/libc.so.6', ... ]
```

### Foreign functions

As explained in the previous section, foreign functions can be accessed as
attributes of loaded shared libraries.  The function objects created in this way
by default accept any number of arguments, accept any ctypes data instances as
arguments, and return the default result type specified by the library loader.

They are instances of a private local class `_FuncPtr` (not exposed
in `ctypes`) which inherits from the private `_CFuncPtr` class:

```python
>>> import ctypes
>>> lib = ctypes.CDLL(None)
>>> issubclass(lib._FuncPtr, ctypes._CFuncPtr)
True
>>> lib._FuncPtr is ctypes._CFuncPtr
False
```

**`_CFuncPtr`**

   Base class for C callable foreign functions.

   Instances of foreign functions are also C compatible data types; they
   represent C function pointers.

   This behavior can be customized by assigning to special attributes of the
   foreign function object.

   **`restype`**

      Assign a ctypes type to specify the result type of the foreign function.
      Use `None` for `void`, a function not returning anything.

      It is possible to assign a callable Python object that is not a ctypes
      type, in this case the function is assumed to return a C `int`, and
      the callable will be called with this integer, allowing further
      processing or error checking.  Using this is deprecated, for more flexible
      post processing or error checking use a ctypes data type as
      `restype` and assign a callable to the `errcheck` attribute.

   **`argtypes`**

      Assign a tuple of ctypes types to specify the argument types that the
      function accepts. `TypeError` is raised if the function is called
      with fewer arguments than the length of this tuple. Functions using the
      `stdcall` calling convention also raise `TypeError` if called with
      more arguments; functions using the `cdecl` calling convention accept
      additional, unspecified arguments as well.

      When a foreign function is called, each actual argument is passed to the
      `_CData.from_param` class method of the items in the `argtypes`
      tuple, this method allows adapting the actual argument to an object that
      the foreign function accepts.  For example, a `c_char_p` item in
      the `argtypes` tuple will adapt a bytes object passed as an argument
      to a C pointer to its contents. It does not accept a `str` object.

      New: It is now possible to put items in argtypes which are not ctypes
      types, but each item must have a `_CData.from_param` method which returns a
      value usable as argument (integer, string, ctypes instance).  This allows
      defining adapters that can adapt custom objects as function parameters.

   **`errcheck`**

      Assign a Python function or another callable to this attribute. The
      callable will be called with three or more arguments:

      **`callable(result, func, arguments)`**

         :module:

         *result* is what the foreign function returns, as specified by the
         `restype` attribute.

         *func* is the foreign function object itself, this allows reusing the
         same callable object to check or post process the results of several
         functions.

         *arguments* is a tuple containing the parameters passed to the
         function call, including any output parameters that `ctypes`
         created for the call; this allows specializing the behavior on the
         arguments used.

      If the callable returns the *arguments* tuple it received, unchanged,
      `ctypes` continues its normal processing of the result, which
      includes returning output parameters (see
      `ctypes-function-prototypes`). Any other object returned by the
      callable is returned from the foreign function call instead. The
      callable can also check the result value and raise an exception if the
      foreign function call failed.

      For example, this callable raises an exception when the foreign function
      signals failure with a negative return value, and otherwise leaves the
      result to `ctypes`:

```python
def errcheck(result, func, arguments):
    if result < 0:
        raise RuntimeError(f"call failed with error {result}")
    return arguments
```

      This one instead replaces the result, converting a C `int` used as a
      boolean into a `bool`:

```python
def errcheck(result, func, arguments):
    return result != 0
```

### Function prototypes

Foreign functions can also be created by instantiating function prototypes.
Function prototypes are similar to function prototypes in C; they describe a
function (return type, argument types, calling convention) without defining an
implementation.  The factory functions must be called with the desired result
type and the argument types of the function, and can be used as decorator
factories, and as such, be applied to functions through the `@wrapper` syntax.
See `ctypes-callback-functions` for examples.

**`CFUNCTYPE(restype, *argtypes, use_errno=False, use_last_error=False)`**

   The returned function prototype creates functions that use the standard C
   calling convention.  The function will release the GIL during the call.  If
   *use_errno* is set to true, the ctypes private copy of the system
   `errno` variable is exchanged with the real `errno` value before
   and after the call; *use_last_error* does the same for the Windows error
   code.

**`WINFUNCTYPE(restype, *argtypes, use_errno=False, use_last_error=False)`**

   The returned function prototype creates functions that use the
   `stdcall` calling convention.  The function will
   release the GIL during the call.  *use_errno* and *use_last_error* have the
   same meaning as above.

**`PYFUNCTYPE(restype, *argtypes)`**

   The returned function prototype creates functions that use the Python calling
   convention.  Unlike `CFUNCTYPE` and `WINFUNCTYPE`, ctypes does
   *not* release the GIL before calling the foreign function, so the function
   may safely use the Python C API. Note that this does not prevent the GIL
   from being released *during* the call.

Function prototypes created by these factory functions can be instantiated in
different ways, depending on the type and number of the parameters in the call:

**`prototype(address)`**

   :module:

   Returns a foreign function at the specified address which must be an integer.

**`prototype(callable)`**

   :module:

   Create a C callable function (a callback function) from a Python *callable*.

**`prototype(func_spec[, paramflags])`**

   :module:

   Returns a foreign function exported by a shared library. *func_spec* must
   be a 2-tuple `(name_or_ordinal, library)`. The first item is the name of
   the exported function as string, or the ordinal of the exported function
   as small integer.  The second item is the shared library instance.

**`prototype(vtbl_index, name[, paramflags[, iid]])`**

   :module:

   Returns a foreign function that will call a COM method. *vtbl_index* is
   the index into the virtual function table, a small non-negative
   integer. *name* is name of the COM method. *iid* is an optional pointer to
   the interface identifier which is used in extended error reporting.

   If *iid* is not specified, an `OSError` is raised if the COM method
   call fails. If *iid* is specified, a `ctypes.COMError` is raised
   instead.

   COM methods use a special calling convention: They require a pointer to
   the COM interface as first argument, in addition to those parameters that
   are specified in the `argtypes` tuple.

The optional *paramflags* parameter creates foreign function wrappers with much
more functionality than the features described above.

*paramflags* must be a tuple of the same length as `_CFuncPtr.argtypes`.

Each item in this tuple contains further information about a parameter, it must
be a tuple containing one, two, or three items.

The first item is an integer containing a combination of direction
flags for the parameter:

   1
      Specifies an input parameter to the function.

   2
      Output parameter.  The foreign function fills in a value.

   4
      Input parameter which defaults to the integer zero.

The optional second item is the parameter name as string.  If this is specified,
the foreign function can be called with named parameters.

The optional third item is the default value for this parameter.

The following example demonstrates how to wrap the Windows `MessageBoxW` function so
that it supports default parameters and named arguments. The C declaration from
the windows header file is this:

```python
WINUSERAPI int WINAPI
MessageBoxW(
    HWND hWnd,
    LPCWSTR lpText,
    LPCWSTR lpCaption,
    UINT uType);
```

Here is the wrapping with `ctypes`:

```python
>>> from ctypes import c_int, WINFUNCTYPE, windll
>>> from ctypes.wintypes import HWND, LPCWSTR, UINT
>>> prototype = WINFUNCTYPE(c_int, HWND, LPCWSTR, LPCWSTR, UINT)
>>> paramflags = (1, "hwnd", 0), (1, "text", "Hi"), (1, "caption", "Hello from ctypes"), (1, "flags", 0)
>>> MessageBox = prototype(("MessageBoxW", windll.user32), paramflags)
```

The `MessageBox` foreign function can now be called in these ways:

```python
>>> MessageBox()
>>> MessageBox(text="Spam, spam, spam")
>>> MessageBox(flags=2, text="foo bar")
```

A second example demonstrates output parameters.  The win32 `GetWindowRect`
function retrieves the dimensions of a specified window by copying them into
`RECT` structure that the caller has to supply.  Here is the C declaration:

```python
WINUSERAPI BOOL WINAPI
GetWindowRect(
     HWND hWnd,
     LPRECT lpRect);
```

Here is the wrapping with `ctypes`:

```python
>>> from ctypes import POINTER, WINFUNCTYPE, windll, WinError
>>> from ctypes.wintypes import BOOL, HWND, RECT
>>> prototype = WINFUNCTYPE(BOOL, HWND, POINTER(RECT))
>>> paramflags = (1, "hwnd"), (2, "lprect")
>>> GetWindowRect = prototype(("GetWindowRect", windll.user32), paramflags)
>>>
```

Functions with output parameters will automatically return the output parameter
value if there is a single one, or a tuple containing the output parameter
values when there are more than one, so the GetWindowRect function now returns a
RECT instance, when called.

Output parameters can be combined with the `_CFuncPtr.errcheck` protocol to do
further output processing and error checking.  The win32 `GetWindowRect` api
function returns a `BOOL` to signal success or failure, so this function could
do the error checking, and raises an exception when the api call failed:

```python
>>> def errcheck(result, func, args):
...     if not result:
...         raise WinError()
...     return args
...
>>> GetWindowRect.errcheck = errcheck
>>>
```

If the `_CFuncPtr.errcheck` function returns the argument tuple it receives
unchanged, `ctypes` continues the normal processing it does on the output
parameters.  If you want to return a tuple of window coordinates instead of a
`RECT` instance, you can retrieve the fields in the function and return them
instead, the normal processing will no longer take place:

```python
>>> def errcheck(result, func, args):
...     if not result:
...         raise WinError()
...     rc = args[1]
...     return rc.left, rc.top, rc.bottom, rc.right
...
>>> GetWindowRect.errcheck = errcheck
>>>
```

### Utility functions

**`addressof(obj)`**

   Returns the address of the memory buffer as integer.  *obj* must be an
   instance of a ctypes type.

**`alignment(obj_or_type)`**

   Returns the alignment requirements of a ctypes type. *obj_or_type* must be a
   ctypes type or instance.

**`byref(obj[, offset])`**

   Returns a light-weight pointer to *obj*, which must be an instance of a
   ctypes type.  *offset* defaults to zero, and must be an integer that will be
   added to the internal pointer value.

   `byref(obj, offset)` corresponds to this C code:

```python
(((char *)&obj) + offset)
```

   The returned object can only be used as a foreign function call parameter.
   It behaves similar to `pointer(obj)`, but the construction is a lot faster.

**`CopyComPointer(src, dst)`**

   Copies a COM pointer from *src* to *dst* and returns the Windows specific
   `HRESULT` value.

   If *src* is not `NULL`, its `AddRef` method is called, incrementing the
   reference count.

   In contrast, the reference count of *dst* will not be decremented before
   assigning the new value. Unless *dst* is `NULL`, the caller is responsible
   for decrementing the reference count by calling its `Release` method when
   necessary.

   New in version 3.14

**`cast(obj, type)`**

   This function is similar to the cast operator in C. It returns a new instance
   of *type* which points to the same memory block as *obj*.  *type* must be a
   pointer type, and *obj* must be an object that can be interpreted as a
   pointer.

**`create_string_buffer(init, size=None)`**

              create_string_buffer(size)

   This function creates a mutable character buffer. The returned object is a
   ctypes array of `c_char`.

   If *size* is given (and not `None`), it must be an `int`.
   It specifies the size of the returned array.

   If the *init* argument is given, it must be `bytes`. It is used
   to initialize the array items. Bytes not initialized this way are
   set to zero (NUL).

   If *size* is not given (or if it is `None`), the buffer is made one element
   larger than *init*, effectively adding a NUL terminator.

   If both arguments are given, *size* must not be less than `len(init)`.

   **Warning:**

      If *size* is equal to `len(init)`, a NUL terminator is
      not added. Do not treat such a buffer as a C string.

   For example:

```python
>>> bytes(create_string_buffer(2))
b'\x00\x00'
>>> bytes(create_string_buffer(b'ab'))
b'ab\x00'
>>> bytes(create_string_buffer(b'ab', 2))
b'ab'
>>> bytes(create_string_buffer(b'ab', 4))
b'ab\x00\x00'
>>> bytes(create_string_buffer(b'abcdef', 2))
Traceback (most recent call last):
   ...
ValueError: byte string too long
```

**`create_unicode_buffer(init, size=None)`**

              create_unicode_buffer(size)

   This function creates a mutable unicode character buffer. The returned object is
   a ctypes array of `c_wchar`.

   The function takes the same arguments as `create_string_buffer` except
   *init* must be a string and *size* counts `c_wchar`.

**`DllCanUnloadNow()`**

   This function is a hook which allows implementing in-process
   COM servers with ctypes.  It is called from the DllCanUnloadNow function that
   the _ctypes extension dll exports.

**`DllGetClassObject()`**

   This function is a hook which allows implementing in-process
   COM servers with ctypes.  It is called from the DllGetClassObject function
   that the `_ctypes` extension dll exports.

**`dllist()`**

   :module: ctypes.util

   Try to provide a list of paths of the shared libraries loaded into the current
   process.  These paths are not normalized or processed in any way.  The function
   can raise `OSError` if the underlying platform APIs fail.
   The exact functionality is system dependent.

   On most platforms, the first element of the list represents the current
   executable file. It may be an empty string.

   New in version 3.14

**`FormatError([code])`**

   Returns a textual description of the error code *code*.  If no error code is
   specified, the last error code is used by calling the Windows API function
   `GetLastError`.

**`GetLastError()`**

   Returns the last error code set by Windows in the calling thread.
   This function calls the Windows `GetLastError()` function directly,
   it does not return the ctypes-private copy of the error code.

**`get_errno()`**

   Returns the current value of the ctypes-private copy of the system
   `errno` variable in the calling thread.

**`get_last_error()`**

   Returns the current value of the ctypes-private copy of the system
   `LastError` variable in the calling thread.

**`memmove(dst, src, count)`**

   Same as the standard C memmove library function: copies *count* bytes from
   *src* to *dst*. *dst* and *src* must be integers or ctypes instances that can
   be converted to pointers.

**`memset(dst, c, count)`**

   Same as the standard C memset library function: fills the memory block at
   address *dst* with *count* bytes of value *c*. *dst* must be an integer
   specifying an address, or a ctypes instance.

**`POINTER(type, /)`**

   Create or return a ctypes pointer type. Pointer types are cached and
   reused internally, so calling this function repeatedly is cheap.
   *type* must be a ctypes type.

   **CPython detail:**

      The resulting pointer type is cached in the `__pointer_type__`
      attribute of *type*.
      It is possible to set this attribute before the first call to
      `POINTER` in order to set a custom pointer type.
      However, doing this is discouraged: manually creating a suitable
      pointer type is difficult without relying on implementation
      details that may change in future Python versions.

**`pointer(obj, /)`**

   Create a new pointer instance, pointing to *obj*.
   The returned object is of the type `POINTER(type(obj))`.

   Note: If you just want to pass a pointer to an object to a foreign function
   call, you should use `byref(obj)` which is much faster.

**`resize(obj, size)`**

   This function resizes the internal memory buffer of *obj*, which must be an
   instance of a ctypes type.  It is not possible to make the buffer smaller
   than the native size of the objects type, as given by `sizeof(type(obj))`,
   but it is possible to enlarge the buffer.

**`set_errno(value)`**

   Set the current value of the ctypes-private copy of the system `errno`
   variable in the calling thread to *value* and return the previous value.

**`set_last_error(value)`**

   Sets the current value of the ctypes-private copy of the system
   `LastError` variable in the calling thread to *value* and return the
   previous value.

**`sizeof(obj_or_type)`**

   Returns the size in bytes of a ctypes type or instance memory buffer.
   Does the same as the C `sizeof` operator.

**`string_at(ptr, size=-1)`**

   Return the byte string at *void \*ptr*.
   If *size* is specified, it is used as size, otherwise the string is assumed
   to be zero-terminated.

**`WinError(code=None, descr=None)`**

   Creates an instance of `OSError`.  If *code* is not specified,
   `GetLastError` is called to determine the error code. If *descr* is not
   specified, `FormatError` is called to get a textual description of the
   error.

   Changed in version 3.3
      An instance of `WindowsError` used to be created, which is now an
      alias of `OSError`.

**`wstring_at(ptr, size=-1)`**

   Return the wide-character string at *void \*ptr*.
   If *size* is specified, it is used as the number of
   characters of the string, otherwise the string is assumed to be
   zero-terminated.

**`memoryview_at(ptr, size, readonly=False)`**

   Return a `memoryview` object of length *size* that references memory
   starting at *void \*ptr*.

   If *readonly* is true, the returned `memoryview` object can
   not be used to modify the underlying memory.
   (Changes made by other means will still be reflected in the returned
   object.)

   This function is similar to `string_at` with the key
   difference of not making a copy of the specified memory.
   It is a semantically equivalent (but more efficient) alternative to
   `memoryview((c_byte * size).from_address(ptr))`.
   (While `_CData.from_address` only takes integers, *ptr* can also
   be given as a `ctypes.POINTER` or a `ctypes.byref` object.)

   New in version 3.14

### Data types

**`_CData`**

   This non-public class is the common base class of all ctypes data types.
   Among other things, all ctypes type instances contain a memory block that
   hold C compatible data; the address of the memory block is returned by the
   `addressof` helper function. Another instance variable is exposed as
   `_objects`; this contains other Python objects that need to be kept
   alive in case the memory block contains pointers.

   Common methods of ctypes data types, these are all class methods (to be
   exact, they are methods of the `metaclass`):

   **`_CData.from_buffer(source[, offset])`**

      This method returns a ctypes instance that shares the buffer of the
      *source* object.  The *source* object must support the writeable buffer
      interface.  The optional *offset* parameter specifies an offset into the
      source buffer in bytes; the default is zero.  If the source buffer is not
      large enough a `ValueError` is raised.

   **`_CData.from_buffer_copy(source[, offset])`**

      This method creates a ctypes instance, copying the buffer from the
      *source* object buffer which must be readable.  The optional *offset*
      parameter specifies an offset into the source buffer in bytes; the default
      is zero.  If the source buffer is not large enough a `ValueError` is
      raised.

   **`from_address(address)`**

      This method returns a ctypes type instance using the memory specified by
      *address* which must be an integer.

   **`from_param(obj)`**

      This method adapts *obj* to a ctypes type.  It is called with the actual
      object used in a foreign function call when the type is present in the
      foreign function's `_CFuncPtr.argtypes` tuple;
      it must return an object that can be used as a function call parameter.

      All ctypes data types have a default implementation of this classmethod
      that normally returns *obj* if that is an instance of the type.  Some
      types accept other objects as well.

   **`in_dll(library, name)`**

      This method returns a ctypes type instance exported by a shared
      library. *name* is the name of the symbol that exports the data, *library*
      is the loaded shared library.

   Common class variables of ctypes data types:

   **`__pointer_type__`**

      The pointer type that was created by calling
      `POINTER` for corresponding ctypes data type. If a pointer type
      was not yet created, the attribute is missing.

      New in version 3.14

   Common instance variables of ctypes data types:

   **`_b_base_`**

      Sometimes ctypes data instances do not own the memory block they contain,
      instead they share part of the memory block of a base object.  The
      `_b_base_` read-only member is the root ctypes object that owns the
      memory block.

   **`_b_needsfree_`**

      This read-only variable is true when the ctypes data instance has
      allocated the memory block itself, false otherwise.

   **`_objects`**

      This member is either `None` or a dictionary containing Python objects
      that need to be kept alive so that the memory block contents is kept
      valid.  This object is only exposed for debugging; never modify the
      contents of this dictionary.

### Fundamental data types

**`_SimpleCData`**

   This non-public class is the base class of all fundamental ctypes data
   types. It is mentioned here because it contains the common attributes of the
   fundamental ctypes data types.  `_SimpleCData` is a subclass of
   `_CData`, so it inherits their methods and attributes. ctypes data
   types that are not and do not contain pointers can now be pickled.

   Instances have a single attribute:

   **`value`**

      This attribute contains the actual value of the instance. For integer and
      pointer types, it is an integer, for character types, it is a single
      character bytes object or string, for character pointer types it is a
      Python bytes object or string.

      When the `value` attribute is retrieved from a ctypes instance, usually
      a new object is returned each time.  `ctypes` does *not* implement
      original object return, always a new object is constructed.  The same is
      true for all other ctypes object instances.

   Each subclass has a class attribute:

   **`_type_`**

      Class attribute that contains an internal type code, as a string.
      See `ctypes-fundamental-data-types` for a summary.

      Types marked \* in the summary may be (or always are) aliases of a
      different `_SimpleCData` subclass, and will not necessarily
      use the listed type code.
      For example, if the platform's `long`, `long long`
      and `time_t` C types are the same, then `c_long`,
      `c_longlong` and `c_time_t` all refer to a single class,
      `c_long`, whose `_type_` code is `'l'`.
      The `'q'` code will be unused.

      **See also:**

         The `array` and `struct` modules,
         as well as third-party modules like [numpy](https://numpy.org/doc/stable/reference/arrays.interface.html#object.__array_interface__),
         use similar -- but slightly different -- type codes.

Fundamental data types, when returned as foreign function call results, or, for
example, by retrieving structure field members or array items, are transparently
converted to native Python types.  In other words, if a foreign function has a
`_CFuncPtr.restype` of `c_char_p`, you will receive a Python bytes
object or `None` for a `NULL` pointer, *not* a `c_char_p` instance.

Subclasses of fundamental data types do *not* inherit this behavior. So, if a
foreign functions `restype` is a subclass of `c_void_p`, you will
receive an instance of this subclass from the function call. Of course, you can
get the value of the pointer by accessing the `value` attribute.

These are the fundamental ctypes data types:

**`c_byte`**

   Represents the C `signed char` datatype, and interprets the value as
   small integer.  The constructor accepts an optional integer initializer; no
   overflow checking is done.

**`c_char`**

   Represents the C `char` datatype, and interprets the value as a single
   character.  The constructor accepts an optional string initializer, the
   length of the string must be exactly one character.

**`c_char_p`**

   Represents the C `char *` datatype when it points to a zero-terminated
   string.  For a general character pointer that may also point to binary data,
   `POINTER(c_char)` must be used.  The constructor accepts an integer
   address, or a bytes object.

**`c_double`**

   Represents the C `double` datatype.  The constructor accepts an
   optional float initializer.

**`c_longdouble`**

   Represents the C `long double` datatype.  The constructor accepts an
   optional float initializer.  On platforms where ``sizeof(long double) ==
   sizeof(double)`` it is an alias to `c_double`.

**`c_float`**

   Represents the C `float` datatype.  The constructor accepts an
   optional float initializer.

**`c_double_complex`**

   Represents the C `double complex` datatype, if available.  The
   constructor accepts an optional `complex` initializer.

   New in version 3.14

**`c_float_complex`**

   Represents the C `float complex` datatype, if available.  The
   constructor accepts an optional `complex` initializer.

   New in version 3.14

**`c_longdouble_complex`**

   Represents the C `long double complex` datatype, if available.  The
   constructor accepts an optional `complex` initializer.

   New in version 3.14

**`c_int`**

   Represents the C `signed int` datatype.  The constructor accepts an
   optional integer initializer; no overflow checking is done.  On platforms
   where `sizeof(int) == sizeof(long)` it is an alias to `c_long`.

**`c_int8`**

   Represents the C 8-bit `signed int` datatype.  It is an alias for
   `c_byte`.

**`c_int16`**

   Represents the C 16-bit `signed int` datatype.  Usually an alias for
   `c_short`.

**`c_int32`**

   Represents the C 32-bit `signed int` datatype.  Usually an alias for
   `c_int`.

**`c_int64`**

   Represents the C 64-bit `signed int` datatype.  Usually an alias for
   `c_longlong`.

**`c_long`**

   Represents the C `signed long` datatype.  The constructor accepts an
   optional integer initializer; no overflow checking is done.

**`c_longlong`**

   Represents the C `signed long long` datatype.  The constructor accepts
   an optional integer initializer; no overflow checking is done.
   On platforms where `sizeof(long long) == sizeof(long)` it is an alias
   to `c_long`.

**`c_short`**

   Represents the C `signed short` datatype.  The constructor accepts an
   optional integer initializer; no overflow checking is done.

**`c_size_t`**

   Represents the C `size_t` datatype.
   Usually an alias for another unsigned integer type.

**`c_ssize_t`**

   Represents the `Py_ssize_t` datatype.
   This is a signed version of `size_t`;
   that is, the POSIX `ssize_t` type.
   Usually an alias for another integer type.

   New in version 3.2

**`c_time_t`**

   Represents the C `time_t` datatype.
   Usually an alias for another integer type.

   New in version 3.12

**`c_ubyte`**

   Represents the C `unsigned char` datatype, it interprets the value as
   small integer.  The constructor accepts an optional integer initializer; no
   overflow checking is done.

**`c_uint`**

   Represents the C `unsigned int` datatype.  The constructor accepts an
   optional integer initializer; no overflow checking is done.  On platforms
   where `sizeof(int) == sizeof(long)` it is an alias for `c_ulong`.

**`c_uint8`**

   Represents the C 8-bit `unsigned int` datatype.  It is an alias for
   `c_ubyte`.

**`c_uint16`**

   Represents the C 16-bit `unsigned int` datatype.  Usually an alias for
   `c_ushort`.

**`c_uint32`**

   Represents the C 32-bit `unsigned int` datatype.  Usually an alias for
   `c_uint`.

**`c_uint64`**

   Represents the C 64-bit `unsigned int` datatype.  Usually an alias for
   `c_ulonglong`.

**`c_ulong`**

   Represents the C `unsigned long` datatype.  The constructor accepts an
   optional integer initializer; no overflow checking is done.

**`c_ulonglong`**

   Represents the C `unsigned long long` datatype.  The constructor
   accepts an optional integer initializer; no overflow checking is done.
   On platforms where `sizeof(long long) == sizeof(long)` it is an alias
   to `c_ulong`.

**`c_ushort`**

   Represents the C `unsigned short` datatype.  The constructor accepts
   an optional integer initializer; no overflow checking is done.

**`c_void_p`**

   Represents the C `void *` type.  The value is represented as integer.
   The constructor accepts an optional integer initializer.

**`c_wchar`**

   Represents the C `wchar_t` datatype, and interprets the value as a
   single character unicode string.  The constructor accepts an optional string
   initializer, the length of the string must be exactly one character.

**`c_wchar_p`**

   Represents the C `wchar_t *` datatype, which must be a pointer to a
   zero-terminated wide character string.  The constructor accepts an integer
   address, or a string.

**`c_bool`**

   Represent the C `bool` datatype (more accurately, `_Bool` from
   C99).  Its value can be `True` or `False`, and the constructor accepts any object
   that has a truth value.

**`HRESULT`**

   Represents a `HRESULT` value, which contains success or
   error information for a function or method call.

**`py_object`**

   Represents the C `PyObject *` datatype.  Calling this without an
   argument creates a `NULL` `PyObject *` pointer.

   Changed in version 3.14
      `py_object` is now a `generic type`.

### Windows data types

**`ctypes.wintypes`**

**Source code:** `Lib/ctypes/wintypes.py`

The `ctypes.wintypes` module provides types for use with Windows APIs.
Most are aliases for types defined in `ctypes`.
See Microsoft's [Windows data types](https://learn.microsoft.com/en-us/windows/win32/winprog/windows-data-types)
documentation for the corresponding C definitions.
On non-Windows platforms, the sizes and layouts of these types may differ
from their Windows counterparts.

Changed in version 3.14
   Added `HCONV`, `HCONVLIST`, `HCURSOR`,
   `HDDEDATA`, `HDROP`, `HFILE`, `HRESULT`,
   and `HSZ`.

For example:

```python
>>> from ctypes import POINTER
>>> from ctypes.wintypes import LPRECT, RECT, SHORT
>>> SHORT(-1).value
-1
>>> rect = RECT(0, 0, 100, 50)
>>> rect.right, rect.bottom
(100, 50)
>>> LPRECT is POINTER(RECT)
True
```

#### Simple types

The following names are aliases for fundamental `ctypes` types:

   * - Windows types
     - `ctypes` type

   * - .. class:: BYTE
                  BOOLEAN
     - `ctypes.c_ubyte`

   * - .. class:: CHAR
     - `ctypes.c_char`

   * - .. class:: WCHAR
     - `ctypes.c_wchar`

   * - .. class:: WORD
                  USHORT
                  ATOM
                  LANGID
     - `ctypes.c_ushort`

   * - .. class:: DWORD
                  ULONG
                  COLORREF
                  LCID
                  LCTYPE
                  LGRPID
     - `ctypes.c_ulong`

   * - .. class:: BOOL
                  LONG
                  HRESULT
     - `ctypes.c_long`

   * - .. class:: INT
                  HFILE
     - `ctypes.c_int`

   * - .. class:: UINT
     - `ctypes.c_uint`

   * - .. class:: SHORT
     - `ctypes.c_short`

   * - .. class:: DOUBLE
     - `ctypes.c_double`

   * - .. class:: FLOAT
     - `ctypes.c_float`

   * - .. class:: LARGE_INTEGER
     - `ctypes.c_longlong`

   * - .. class:: ULARGE_INTEGER
     - `ctypes.c_ulonglong`

   * - .. class:: LPCSTR
                  LPSTR
     - `ctypes.c_char_p`

   * - .. class:: LPCOLESTR
                  LPOLESTR
                  OLESTR
                  LPCWSTR
                  LPWSTR
     - `ctypes.c_wchar_p`

   * - .. class:: LPCVOID
                  LPVOID
     - `ctypes.c_void_p`

`LARGE_INTEGER` and `ULARGE_INTEGER` expose an integer
`value` attribute, with no `LowPart`, `HighPart`, or `QuadPart`
fields.

**`WPARAM`**

   An unsigned integer type with the same size as `ctypes.c_void_p`.

**`LPARAM`**

   A signed integer type with the same size as `ctypes.c_void_p`.

**`VARIANT_BOOL`**

   A 16-bit Boolean type whose `value` attribute is a Python
   `bool`.  Assigning to `value` stores `-1` for a true value
   and `0` for a false value.

#### Handle types

**`HANDLE`**

   An alias for `ctypes.c_void_p`, used to represent Windows handles.

**`HACCEL`**

           HBITMAP
           HBRUSH
           HCOLORSPACE
           HCONV
           HCONVLIST
           HCURSOR
           HDC
           HDDEDATA
           HDESK
           HDROP
           HDWP
           HENHMETAFILE
           HFONT
           HGDIOBJ
           HGLOBAL
           HHOOK
           HICON
           HINSTANCE
           HKEY
           HKL
           HLOCAL
           HMENU
           HMETAFILE
           HMODULE
           HMONITOR
           HPALETTE
           HPEN
           HRGN
           HRSRC
           HSTR
           HSZ
           HTASK
           HWINSTA
           HWND
           SC_HANDLE
           SERVICE_STATUS_HANDLE

   Aliases for `HANDLE` for use with specific Windows APIs.
   `HFILE` is an alias for `INT` and is listed among the
   simple types above.

#### Structures

The following types are subclasses of `ctypes.Structure`.

**`RECT`**

           RECTL
           tagRECT

   A rectangle with `left`, `top`, `right`, and `bottom` fields,
   all of type `LONG`.

**`SMALL_RECT`**

   A rectangle with `Left`, `Top`, `Right`, and `Bottom` fields,
   all of type `SHORT`.

**`POINT`**

           POINTL
           tagPOINT

   A point with `x` and `y` fields, both of type `LONG`.

**`SIZE`**

           SIZEL
           tagSIZE

   Dimensions with `cx` and `cy` fields, both of type `LONG`.

**`FILETIME`**

   A file time with `dwLowDateTime` and `dwHighDateTime` fields,
   both of type `DWORD`.

**`MSG`**

           tagMSG

   A Windows message with the following fields:

      * - Field
        - Type
      * - `hWnd`
        - `HWND`
      * - `message`
        - `UINT`
      * - `wParam`
        - `WPARAM`
      * - `lParam`
        - `LPARAM`
      * - `time`
        - `DWORD`
      * - `pt`
        - `POINT`

**`WIN32_FIND_DATAA`**

           WIN32_FIND_DATAW

   Structures used by Windows file-search functions, with the following
   fields.  `WIN32_FIND_DATAA` uses `CHAR` for its file names,
   and `WIN32_FIND_DATAW` uses `WCHAR`.

      * - Fields
        - Type
      * - `dwFileAttributes`
        - `DWORD`
      * - `ftCreationTime`, `ftLastAccessTime`, `ftLastWriteTime`
        - `FILETIME`
      * - `nFileSizeHigh`, `nFileSizeLow`
        - `DWORD`
      * - `dwReserved0`, `dwReserved1`
        - `DWORD`
      * - `cFileName`
        - An array of `MAX_PATH` characters
      * - `cAlternateFileName`
        - An array of 14 characters

#### Pointer types

The following names are aliases for `ctypes.POINTER(T)`, where *T* is the
type in the second column:

   * - Pointer types
     - Referenced type

   * - .. class:: LPBOOL
                  PBOOL
     - `BOOL`

   * - .. class:: PBOOLEAN
     - `BOOLEAN`

   * - .. class:: LPBYTE
                  PBYTE
     - `BYTE`

   * - .. class:: PCHAR
     - `CHAR`

   * - .. class:: LPCOLORREF
     - `COLORREF`

   * - .. class:: LPDWORD
                  PDWORD
     - `DWORD`

   * - .. class:: LPFILETIME
                  PFILETIME
     - `FILETIME`

   * - .. class:: PFLOAT
     - `FLOAT`

   * - .. class:: LPHANDLE
                  PHANDLE
     - `HANDLE`

   * - .. class:: PHKEY
     - `HKEY`

   * - .. class:: LPHKL
     - `HKL`

   * - .. class:: LPINT
                  PINT
     - `INT`

   * - .. class:: PLARGE_INTEGER
     - `LARGE_INTEGER`

   * - .. class:: PLCID
     - `LCID`

   * - .. class:: LPLONG
                  PLONG
     - `LONG`

   * - .. class:: LPMSG
                  PMSG
     - `MSG`

   * - .. class:: LPPOINT
                  PPOINT
     - `POINT`

   * - .. class:: PPOINTL
     - `POINTL`

   * - .. class:: LPRECT
                  PRECT
     - `RECT`

   * - .. class:: LPRECTL
                  PRECTL
     - `RECTL`

   * - .. class:: LPSC_HANDLE
     - `SC_HANDLE`

   * - .. class:: PSHORT
     - `SHORT`

   * - .. class:: LPSIZE
                  PSIZE
     - `SIZE`

   * - .. class:: LPSIZEL
                  PSIZEL
     - `SIZEL`

   * - .. class:: PSMALL_RECT
     - `SMALL_RECT`

   * - .. class:: LPUINT
                  PUINT
     - `UINT`

   * - .. class:: PULARGE_INTEGER
     - `ULARGE_INTEGER`

   * - .. class:: PULONG
     - `ULONG`

   * - .. class:: PUSHORT
     - `USHORT`

   * - .. class:: PWCHAR
     - `WCHAR`

   * - .. class:: LPWIN32_FIND_DATAA
                  PWIN32_FIND_DATAA
     - `WIN32_FIND_DATAA`

   * - .. class:: LPWIN32_FIND_DATAW
                  PWIN32_FIND_DATAW
     - `WIN32_FIND_DATAW`

   * - .. class:: LPWORD
                  PWORD
     - `WORD`

#### Constants and functions

**`MAX_PATH`**

   The value `260`, used as the size of the file-name arrays in
   `WIN32_FIND_DATAA` and `WIN32_FIND_DATAW`.

**`RGB(red, green, blue)`**

   Return a `COLORREF` value as a Python integer.  The *red*, *green*,
   and *blue* arguments are integers from `0` to `255`, specifying the
   intensity of each color component:

```python
>>> from ctypes.wintypes import RGB
>>> hex(RGB(255, 128, 0))
'0x80ff'
```

### Structured data types

**`Union(*args, **kw)`**

   Abstract base class for unions in native byte order.

   Unions share common attributes and behavior with structures;
   see `Structure` documentation for details.

**`BigEndianUnion(*args, **kw)`**

   Abstract base class for unions in *big endian* byte order.

   New in version 3.11

**`LittleEndianUnion(*args, **kw)`**

   Abstract base class for unions in *little endian* byte order.

   New in version 3.11

**`BigEndianStructure(*args, **kw)`**

   Abstract base class for structures in *big endian* byte order.

**`LittleEndianStructure(*args, **kw)`**

   Abstract base class for structures in *little endian* byte order.

Structures and unions with non-native byte order cannot contain pointer type
fields, or any other data types containing pointer type fields.

**`Structure(*args, **kw)`**

   Abstract base class for structures in *native* byte order.

   Concrete structure and union types must be created by subclassing one of these
   types, and at least define a `_fields_` class variable. `ctypes` will
   create `descriptor`\s which allow reading and writing the fields by direct
   attribute accesses.

   **`_fields_`**

      A sequence defining the structure fields.  The items must be 2-tuples or
      3-tuples.  The first item is the name of the field, the second item
      specifies the type of the field; it can be any ctypes data type.

      For integer type fields like `c_int`, a third optional item can be
      given.  It must be a small positive integer defining the bit width of the
      field.

      Field names must be unique within one structure or union.  This is not
      checked, only one field can be accessed when names are repeated.

      It is possible to define the `_fields_` class variable *after* the
      class statement that defines the Structure subclass, this allows creating
      data types that directly or indirectly reference themselves:

```python
class List(Structure):
    pass
List._fields_ = [("pnext", POINTER(List)),
                 ...
                ]
```

      The `_fields_` class variable can only be set once.
      Later assignments will raise an `AttributeError`.

      Additionally, the `_fields_` class variable must be defined before
      the structure or union type is first used, for example when an instance
      or subclass is created.
      Later assignments to `_fields_` will raise an `AttributeError`.
      If `_fields_` has not been set before such use,
      the structure or union will have no own fields, as if `_fields_`
      was empty.

      Sub-subclasses of structure types inherit the fields of the base class
      plus the `_fields_` defined in the sub-subclass, if any.

   **`_pack_`**

      An optional small integer that allows overriding the alignment of
      structure fields in the instance.

      This is only implemented for the MSVC-compatible memory layout
      (see `_layout_`).

      Setting `_pack_` to 0 is the same as not setting it at all.
      Otherwise, the value must be a positive power of two.
      The effect is equivalent to `#pragma pack(N)` in C, except
      `ctypes` may allow larger *n* than what the compiler accepts.

      `_pack_` must already be defined
      when `_fields_` is assigned, otherwise it will have no effect.

         For historical reasons, if `_pack_` is non-zero,
         the MSVC-compatible layout will be used by default.
         On non-Windows platforms, this default is deprecated and is slated to
         become an error in Python 3.19.
         If it is intended, set `Structure._layout_` to `'ms'`
         explicitly.

   **`_align_`**

      An optional small integer that allows increasing the alignment of
      the structure when being packed or unpacked to/from memory.

      The value must not be negative.
      The effect is equivalent to `__attribute__((aligned(N)))` on GCC
      or `#pragma align(N)` on MSVC, except `ctypes` may allow
      values that the compiler would reject.

      `_align_` can only *increase* a structure's alignment
      requirements. Setting it to 0 or 1 has no effect.

      Using values that are not powers of two is discouraged and may lead to
      surprising behavior.

      `_align_` must already be defined
      when `_fields_` is assigned, otherwise it will have no effect.

      New in version 3.13

   **`_layout_`**

      An optional string naming the struct/union layout. It can currently
      be set to:

      - `"ms"`: the layout used by the Microsoft compiler (MSVC).
        On GCC and Clang, this layout can be selected with
        `__attribute__((ms_struct))`.
      - `"gcc-sysv"`: the layout used by GCC with the System V or “SysV-like”
        data model, as used on Linux and macOS.
        With this layout, `Structure._pack_` must be unset or zero.

      If not set explicitly, `ctypes` will use a default that
      matches the platform conventions. This default may change in future
      Python releases (for example, when a new platform gains official support,
      or when a difference between similar platforms is found).
      Currently the default will be:

      - On Windows: `"ms"`
      - When `Structure._pack_` is specified: `"ms"`.
        (This is deprecated; see `Structure._pack_` documentation.)
      - Otherwise: `"gcc-sysv"`

      `_layout_` must already be defined when
      `Structure._fields_` is assigned, otherwise it will have no effect.

      New in version 3.14

   **`_anonymous_`**

      An optional sequence that lists the names of unnamed (anonymous) fields.
      `_anonymous_` must be already defined when `_fields_` is
      assigned, otherwise it will have no effect.

      The fields listed in this variable must be structure or union type fields.
      `ctypes` will create descriptors in the structure type that allows
      accessing the nested fields directly, without the need to create the
      structure or union field.

      Here is an example type (Windows):

```python
class TYPEDESC(Structure):
    pass

class _U(Union):
    _fields_ = [("lptdesc", POINTER(TYPEDESC)),
                ("lpadesc", POINTER(ARRAYDESC)),
                ("hreftype", HREFTYPE)]

TYPEDESC._anonymous_ = ("u",)
TYPEDESC._fields_ = [("u", _U),
                    ("vt", VARTYPE)]
```

      The `TYPEDESC` structure describes a COM data type, the `vt` field
      specifies which one of the union fields is valid.  Since the `u` field
      is defined as anonymous field, it is now possible to access the members
      directly off the TYPEDESC instance. `td.lptdesc` and `td.u.lptdesc`
      are equivalent, but the former is faster since it does not need to create
      a temporary union instance:

```python
some_type = TYPEDESC()
td = TYPEDESC()
td.vt = VT_PTR
td.lptdesc = pointer(some_type)
td.u.lptdesc = pointer(some_type)
```

   It is possible to define sub-subclasses of structures, they inherit the
   fields of the base class.  If the subclass definition has a separate
   `_fields_` variable, the fields specified in this are appended to the
   fields of the base class.

   Structure and union constructors accept both positional and keyword
   arguments.  Positional arguments are used to initialize member fields in the
   same order as they are appear in `_fields_`.  Keyword arguments in the
   constructor are interpreted as attribute assignments, so they will initialize
   `_fields_` with the same name, or create new attributes for names not
   present in `_fields_`.

**`CField(*args, **kw)`**

   Descriptor for fields of a `Structure` and `Union`.
   For example:

```python
>>> class Color(Structure):
...     _fields_ = (
...         ('red', c_uint8),
...         ('green', c_uint8),
...         ('blue', c_uint8),
...         ('intense', c_bool, 1),
...         ('blinking', c_bool, 1),
...    )
...
>>> Color.red
<ctypes.CField 'red' type=c_ubyte, ofs=0, size=1>
>>> Color.green.type
<class 'ctypes.c_ubyte'>
>>> Color.blue.byte_offset
2
>>> Color.intense
<ctypes.CField 'intense' type=c_bool, ofs=3, bit_size=1, bit_offset=0>
>>> Color.blinking.bit_offset
1
```

   All attributes are read-only.

   `CField` objects are created via `Structure._fields_`;
   do not instantiate the class directly.

   New in version 3.14

      Previously, descriptors only had `offset` and `size` attributes
      and a readable string representation; the `CField` class was not
      available directly.

   **`name`**

      Name of the field, as a string.

   **`type`**

      Type of the field, as a `ctypes class`.

   **`offset`**

                  byte_offset

      Offset of the field, in bytes.

      For bitfields, this is the offset of the underlying byte-aligned
      *storage unit*; see `CField.bit_offset`.

   **`byte_size`**

      Size of the field, in bytes.

      For bitfields, this is the size of the underlying *storage unit*.
      Typically, it has the same size as the bitfield's type.

   **`size`**

      For non-bitfields, equivalent to `CField.byte_size`.

      For bitfields, this contains a backwards-compatible bit-packed
      value that combines `CField.bit_size` and
      `CField.bit_offset`.
      Prefer using the explicit attributes instead.

   **`is_bitfield`**

      True if this is a bitfield.

   **`bit_offset`**

                  bit_size

      The location of a bitfield within its *storage unit*, that is, within
      `CField.byte_size` bytes of memory starting at
      `CField.byte_offset`.

      To get the field's value, read the storage unit as an integer,
      `shift right` by `bit_offset` and
      take the `bit_size` least significant bits.

      For non-bitfields, `bit_offset` is zero
      and `bit_size` is equal to `byte_size * 8`.

   **`is_anonymous`**

      True if this field is anonymous, that is, it contains nested sub-fields
      that should be merged into a containing structure or union.

**`struct(*, align=None, layout=None, endian='native', pack=None)`**

   :module: ctypes.util

   A `decorator` that allows generating structure types using an
   annotation-based syntax, similar to the `dataclasses` module.

   For example:

```python
from ctypes.util import struct
from ctypes import c_int

@struct
class Point:
    x: c_int
    y: c_int

point = Point(1, 2)
```

   **Note:**

      Calling `super` without arguments in methods of the decorated
      class raises a `TypeError`. Use the two-argument form instead, for example
      `super(Point, self).__init__(x, y)`.

   *align*, *layout*, and *pack* supply the value for the `ctypes.Structure._align_`,
   `ctypes.Structure._layout_`, and `ctypes.Structure._pack_`
   attributes, respectively.

   *endian* controls which structure class will be used as the base.

   - If *endian* is `'native'`, `ctypes.Structure` will be used.
   - If *endian* is `'big'`, `ctypes.BigEndianStructure` will be used.
   - If *endian* is `'little'`, `ctypes.LittleEndianStructure` will be used.

   Any other value will raise a `ValueError`.

   For controlling field-specific data, wrap the annotation in `typing.Annotated`
   with `CFieldInfo` as the second argument, like so:

```python
from typing import Annotated
from ctypes import c_ssize_t, c_void_p
from ctypes.util import struct, CFieldInfo

@struct
class PyObject:
    ob_refcnt: c_ssize_t
    ob_type: c_void_p

@struct
class PyHovercraftObject:
    ob_base: Annotated[PyObject, CFieldInfo(anonymous=True)]
```

   New in version 3.16

**`CFieldInfo(anonymous=False, bit_width=None)`**

   :module: ctypes.util

   Information regarding a structure field defined by the
   `ctypes.util.struct` decorator. This should be used in the second
   argument of a `typing.Annotated` wrapping a ctypes type.

   *anonymous* specifies whether the field will be present in the
   `ctypes.Structure._anonymous_` attribute of the generated class.

   If *bit_width* is non-`None`, the annotated field will be *bit_width*
   number of bits in the generated structure. This is equivalent to passing
   a third item in `ctypes.Structure._fields_`.

   New in version 3.16

### Arrays and pointers

**`Array(*args)`**

   Abstract base class for arrays.

   The recommended way to create concrete array types is by multiplying any
   `ctypes` data type with a non-negative integer.  Alternatively, you can subclass
   this type and define `_length_` and `_type_` class variables.
   Array elements can be read and written using standard
   subscript and slice accesses; for slice reads, the resulting object is
   *not* itself an `Array`.

   Arrays are `generic` over the type of their elements.

   **`_length_`**

        A positive integer specifying the number of elements in the array.
        Out-of-range subscripts result in an `IndexError`. Will be
        returned by `len`.

   **`_type_`**

        Specifies the type of each element in the array.

   Array subclass constructors accept positional arguments, used to
   initialize the elements in order.

**`ARRAY(type, length)`**

   Create an array.
   Equivalent to `type * length`, where *type* is a
   `ctypes` data type and *length* an integer.

      In favor of multiplication.

**`_Pointer`**

   Private, abstract base class for pointers.

   Concrete pointer types are created by calling `POINTER` with the
   type that will be pointed to; this is done automatically by
   `pointer`.

   If a pointer points to an array, its elements can be read and
   written using standard subscript and slice accesses.  Pointer objects
   have no size, so `len` will raise `TypeError`.  Negative
   subscripts will read from the memory *before* the pointer (as in C), and
   out-of-range subscripts will probably crash with an access violation (if
   you're lucky).

   **`_type_`**

        Specifies the type pointed to.

   **`contents`**

        Returns the object to which to pointer points.  Assigning to this
        attribute changes the pointer to point to the assigned object.

### Exceptions

**`ArgumentError`**

   This exception is raised when a foreign function call cannot convert one of the
   passed arguments.

**`COMError(hresult, text, details)`**

   This exception is raised when a COM method call failed.

   **`hresult`**

      The integer value representing the error code.

   **`text`**

      The error message.

   **`details`**

      The 5-tuple `(descr, source, helpfile, helpcontext, progid)`.

      *descr* is the textual description.  *source* is the language-dependent
      `ProgID` for the class or application that raised the error.  *helpfile*
      is the path of the help file.  *helpcontext* is the help context
      identifier.  *progid* is the `ProgID` of the interface that defined the
      error.

   New in version 3.14

### Library version

The following constants are only available if `ctypes` was built with
libffi 3.5 or later, which is the first version providing this information.

**`LIBFFI_VERSION`**

   The version string of the libffi library that was used for building
   the module, like `'3.5.2'`.
   This may be different from the libffi library actually used at runtime,
   which is available as `libffi_version`.

   New in version 3.16

**`libffi_version`**

   The version string of the libffi library actually loaded by the interpreter.

   New in version 3.16

**`LIBFFI_VERSION_INFO`**

   A named tuple containing the three components of the libffi library
   version that was used for building the module:
   *major*, *minor*, and *patch*.
   All values are integers.
   The components can also be accessed by name,
   so `ctypes.LIBFFI_VERSION_INFO[0]` is equivalent to
   `ctypes.LIBFFI_VERSION_INFO.major` and so on.
   This may be different from the libffi library actually used at runtime,
   which is available as `libffi_version_info`.

   New in version 3.16

**`libffi_version_info`**

   A named tuple containing the version of the libffi library
   actually loaded by the interpreter,
   with the same fields as `LIBFFI_VERSION_INFO`.

   New in version 3.16

---
Source: Python documentation, https://docs.python.org/3/library/ctypes.html. Licence: PSF License 2, examples 0BSD.
