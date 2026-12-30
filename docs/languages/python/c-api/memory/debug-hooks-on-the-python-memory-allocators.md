# Memory Management: Debug hooks on the Python memory allocators

When `Python is built in debug mode`, the
`PyMem_SetupDebugHooks` function is called at the `Python
preinitialization` to setup debug hooks on Python memory allocators
to detect memory errors.

The `PYTHONMALLOC` environment variable can be used to install debug
hooks on a Python compiled in release mode (ex: `PYTHONMALLOC=debug`).

The `PyMem_SetupDebugHooks` function can be used to set debug hooks
after calling `PyMem_SetAllocator`.

These debug hooks fill dynamically allocated memory blocks with special,
recognizable bit patterns. Newly allocated memory is filled with the byte
`0xCD` (`PYMEM_CLEANBYTE`), freed memory is filled with the byte `0xDD`
(`PYMEM_DEADBYTE`). Memory blocks are surrounded by "forbidden bytes"
filled with the byte `0xFD` (`PYMEM_FORBIDDENBYTE`). Strings of these bytes
are unlikely to be valid addresses, floats, or ASCII strings.

Runtime checks:

- Detect API violations. For example, detect if `PyObject_Free` is
  called on a memory block allocated by `PyMem_Malloc`.
- Detect write before the start of the buffer (buffer underflow).
- Detect write after the end of the buffer (buffer overflow).
- Check that there is an `attached thread state` when
  allocator functions of `PYMEM_DOMAIN_OBJ` (ex:
  `PyObject_Malloc`) and `PYMEM_DOMAIN_MEM` (ex:
  `PyMem_Malloc`) domains are called.

On error, the debug hooks use the `tracemalloc` module to get the
traceback where a memory block was allocated. The traceback is only displayed
if `tracemalloc` is tracing Python memory allocations and the memory block
was traced.

Let *S* = `sizeof(size_t)`. `2*S` bytes are added at each end of each block
of *N* bytes requested.  The memory layout is like so, where p represents the
address returned by a malloc-like or realloc-like function (`p[i:j]` means
the slice of bytes from `*(p+i)` inclusive up to `*(p+j)` exclusive; note
that the treatment of negative indices differs from a Python slice):

`p[-2*S:-S]`
    Number of bytes originally asked for.  This is a size_t, big-endian (easier
    to read in a memory dump).
`p[-S]`
    API identifier (ASCII character):

    * `'r'` for `PYMEM_DOMAIN_RAW`.
    * `'m'` for `PYMEM_DOMAIN_MEM`.
    * `'o'` for `PYMEM_DOMAIN_OBJ`.

`p[-S+1:0]`
    Copies of PYMEM_FORBIDDENBYTE.  Used to catch under- writes and reads.

`p[0:N]`
    The requested memory, filled with copies of PYMEM_CLEANBYTE, used to catch
    reference to uninitialized memory.  When a realloc-like function is called
    requesting a larger memory block, the new excess bytes are also filled with
    PYMEM_CLEANBYTE.  When a free-like function is called, these are
    overwritten with PYMEM_DEADBYTE, to catch reference to freed memory.  When
    a realloc- like function is called requesting a smaller memory block, the
    excess old bytes are also filled with PYMEM_DEADBYTE.

`p[N:N+S]`
    Copies of PYMEM_FORBIDDENBYTE.  Used to catch over- writes and reads.

`p[N+S:N+2*S]`
    Only used if the `PYMEM_DEBUG_SERIALNO` macro is defined (not defined by
    default).

    A serial number, incremented by 1 on each call to a malloc-like or
    realloc-like function.  Big-endian `size_t`.  If "bad memory" is detected
    later, the serial number gives an excellent way to set a breakpoint on the
    next run, to capture the instant at which this block was passed out.  The
    static function bumpserialno() in obmalloc.c is the only place the serial
    number is incremented, and exists so you can set such a breakpoint easily.

A realloc-like or free-like function first checks that the PYMEM_FORBIDDENBYTE
bytes at each end are intact.  If they've been altered, diagnostic output is
written to stderr, and the program is aborted via Py_FatalError().  The other
main failure mode is provoking a memory error when a program reads up one of
the special bit patterns and tries to use it as an address.  If you get in a
debugger then and look at the object, you're likely to see that it's entirely
filled with PYMEM_DEADBYTE (meaning freed memory is getting used) or
PYMEM_CLEANBYTE (meaning uninitialized memory is getting used).

Changed in version 3.6
   The `PyMem_SetupDebugHooks` function now also works on Python
   compiled in release mode.  On error, the debug hooks now use
   `tracemalloc` to get the traceback where a memory block was allocated.
   The debug hooks now also check if there is an `attached thread state` when
   functions of `PYMEM_DOMAIN_OBJ` and `PYMEM_DOMAIN_MEM` domains are
   called.

Changed in version 3.8
   Byte patterns `0xCB` (`PYMEM_CLEANBYTE`), `0xDB` (`PYMEM_DEADBYTE`)
   and `0xFB` (`PYMEM_FORBIDDENBYTE`) have been replaced with `0xCD`,
   `0xDD` and `0xFD` to use the same values than Windows CRT debug
   `malloc()` and `free()`.

---
Source: Python documentation, https://docs.python.org/3/c-api/memory.html. Licence: PSF License 2, examples 0BSD.
