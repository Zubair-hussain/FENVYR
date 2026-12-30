# Type Object Structures: Buffer Object Structures

**`PyBufferProcs`**

   This structure holds pointers to the functions required by the
   `Buffer protocol`. The protocol defines how
   an exporter object can expose its internal data to consumer objects.

**`getbufferproc PyBufferProcs.bf_getbuffer`**

   The signature of this function is:

```python
int (PyObject *exporter, Py_buffer *view, int flags);
```

   Handle a request to *exporter* to fill in *view* as specified by *flags*.
   Except for point (3), an implementation of this function MUST take these
   steps:

   (1) Check if the request can be met. If not, raise `BufferError`,
       set `view->obj` to `NULL` and return `-1`.

   (2) Fill in the requested fields.

   (3) Increment an internal counter for the number of exports.

   (4) Set `view->obj` to *exporter* and increment `view->obj`.

   (5) Return `0`.

   **Thread safety:**

   In the `free-threaded build`, implementations must ensure:

   * The export counter increment in step (3) is atomic.

   * The underlying buffer data remains valid and at a stable memory
     location for the lifetime of all exports.

   * For objects that support resizing or reallocation (such as
     `bytearray`), the export counter is checked atomically before
     such operations, and `BufferError` is raised if exports exist.

   * The function is safe to call concurrently from multiple threads.

   See also `thread-safety-memoryview` for the Python-level
   thread safety guarantees of `memoryview` objects.

   If *exporter* is part of a chain or tree of buffer providers, two main
   schemes can be used:

   * Re-export: Each member of the tree acts as the exporting object and
     sets `view->obj` to a new reference to itself.

   * Redirect: The buffer request is redirected to the root object of the
     tree. Here, `view->obj` will be a new reference to the root
     object.

   The individual fields of *view* are described in section
   `Buffer structure`, the rules how an exporter
   must react to specific requests are in section
   `Buffer request types`.

   All memory pointed to in the `Py_buffer` structure belongs to
   the exporter and must remain valid until there are no consumers left.
   `Py_buffer.format`, `Py_buffer.shape`,
   `Py_buffer.strides`, `Py_buffer.suboffsets`
   and `Py_buffer.internal`
   are read-only for the consumer.

   `PyBuffer_FillInfo` provides an easy way of exposing a simple
   bytes buffer while dealing correctly with all request types.

   `PyObject_GetBuffer` is the interface for the consumer that
   wraps this function.

**`releasebufferproc PyBufferProcs.bf_releasebuffer`**

   The signature of this function is:

```python
void (PyObject *exporter, Py_buffer *view);
```

   Handle a request to release the resources of the buffer. If no resources
   need to be released, `PyBufferProcs.bf_releasebuffer` may be
   `NULL`. Otherwise, a standard implementation of this function will take
   these optional steps:

   (1) Decrement an internal counter for the number of exports.

   (2) If the counter is `0`, free all memory associated with *view*.

   **Thread safety:**

   In the `free-threaded build`:

   * The export counter decrement in step (1) must be atomic.

   * Resource cleanup when the counter reaches zero must be done atomically,
     as the final release may race with concurrent releases from other
     threads and deallocation must only happen once.

   The exporter MUST use the `Py_buffer.internal` field to keep
   track of buffer-specific resources. This field is guaranteed to remain
   constant, while a consumer MAY pass a copy of the original buffer as the
   *view* argument.

   This function MUST NOT decrement `view->obj`, since that is
   done automatically in `PyBuffer_Release` (this scheme is
   useful for breaking reference cycles).

   `PyBuffer_Release` is the interface for the consumer that
   wraps this function.

---
Source: Python documentation, https://docs.python.org/3/c-api/typeobj.html. Licence: PSF License 2, examples 0BSD.
