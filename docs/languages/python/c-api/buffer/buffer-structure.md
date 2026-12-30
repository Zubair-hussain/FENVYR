# Buffer Protocol: Buffer structure

Buffer structures (or simply "buffers") are useful as a way to expose the
binary data from another object to the Python programmer.  They can also be
used as a zero-copy slicing mechanism.  Using their ability to reference a
block of memory, it is possible to expose any data to the Python programmer
quite easily.  The memory could be a large, constant array in a C extension,
it could be a raw block of memory for manipulation before passing to an
operating system library, or it could be used to pass around structured data
in its native, in-memory format.

Contrary to most data types exposed by the Python interpreter, buffers
are not `PyObject` pointers but rather simple C structures.  This
allows them to be created and copied very simply.  When a generic wrapper
around a buffer is needed, a `memoryview` object
can be created.

For short instructions how to write an exporting object, see
`Buffer Object Structures`. For obtaining
a buffer, see `PyObject_GetBuffer`.

**`Py_buffer`**

   **`void *buf`**

      A pointer to the start of the logical structure described by the buffer
      fields. This can be any location within the underlying physical memory
      block of the exporter. For example, with negative `Py_buffer.strides`
      the value may point to the end of the memory block.

      For `contiguous` arrays, the value points to the beginning of
      the memory block.

   **`PyObject *obj`**

      A new reference to the exporting object. The reference is owned by
      the consumer and automatically released
      (i.e. reference count decremented)
      and set to `NULL` by
      `PyBuffer_Release`. The field is the equivalent of the return
      value of any standard C-API function.

      As a special case, for *temporary* buffers that are wrapped by
      `PyMemoryView_FromBuffer` or `PyBuffer_FillInfo`
      this field is `NULL`. In general, exporting objects MUST NOT
      use this scheme.

   **`Py_ssize_t len`**

      `product(shape) * itemsize`. For contiguous arrays, this is the length
      of the underlying memory block. For non-contiguous arrays, it is the length
      that the logical structure would have if it were copied to a contiguous
      representation.

      Accessing `((char *)buf)[0] up to ((char *)buf)[len-1]` is only valid
      if the buffer has been obtained by a request that guarantees contiguity. In
      most cases such a request will be `PyBUF_SIMPLE` or `PyBUF_WRITABLE`.

   **`int readonly`**

      An indicator of whether the buffer is read-only. This field is controlled
      by the `PyBUF_WRITABLE` flag.

   **`Py_ssize_t itemsize`**

      Item size in bytes of a single element. Same as the value of `struct.calcsize`
      called on non-`NULL` `Py_buffer.format` values.

      Important exception: If a consumer requests a buffer without the
      `PyBUF_FORMAT` flag, `Py_buffer.format` will
      be set to  `NULL`,  but `Py_buffer.itemsize` still has
      the value for the original format.

      If `Py_buffer.shape` is present, the equality
      `product(shape) * itemsize == len` still holds and the consumer
      can use `Py_buffer.itemsize` to navigate the buffer.

      If `Py_buffer.shape` is `NULL` as a result of a `PyBUF_SIMPLE`
      or a `PyBUF_WRITABLE` request, the consumer must disregard
      `Py_buffer.itemsize` and assume `itemsize == 1`.

   **`char *format`**

      A *NULL* terminated string in `struct` module style syntax describing
      the contents of a single item. If this is `NULL`, `"B"` (unsigned bytes)
      is assumed.

      This field is controlled by the `PyBUF_FORMAT` flag.

   **`int ndim`**

      The number of dimensions the memory represents as an n-dimensional array.
      If it is `0`, `Py_buffer.buf` points to a single item representing
      a scalar. In this case, `Py_buffer.shape`, `Py_buffer.strides`
      and `Py_buffer.suboffsets` MUST be `NULL`.
      The maximum number of dimensions is given by `PyBUF_MAX_NDIM`.

   **`Py_ssize_t *shape`**

      An array of `Py_ssize_t` of length `Py_buffer.ndim`
      indicating the shape of the memory as an n-dimensional array. Note that
      `shape[0] * ... * shape[ndim-1] * itemsize` MUST be equal to
      `Py_buffer.len`.

      Shape values are restricted to `shape[n] >= 0`. The case
      `shape[n] == 0` requires special attention. See complex arrays
      for further information.

      The shape array is read-only for the consumer.

   **`Py_ssize_t *strides`**

      An array of `Py_ssize_t` of length `Py_buffer.ndim`
      giving the number of bytes to skip to get to a new element in each
      dimension.

      Stride values can be any integer. For regular arrays, strides are
      usually positive, but a consumer MUST be able to handle the case
      `strides[n] <= 0`. See complex arrays for further information.

      The strides array is read-only for the consumer.

   **`Py_ssize_t *suboffsets`**

      An array of `Py_ssize_t` of length `Py_buffer.ndim`.
      If `suboffsets[n] >= 0`, the values stored along the nth dimension are
      pointers and the suboffset value dictates how many bytes to add to each
      pointer after de-referencing. A suboffset value that is negative
      indicates that no de-referencing should occur (striding in a contiguous
      memory block).

      If all suboffsets are negative (i.e. no de-referencing is needed), then
      this field must be `NULL` (the default value).

      This type of array representation is used by the Python Imaging Library
      (PIL). See complex arrays for further information how to access elements
      of such an array.

      The suboffsets array is read-only for the consumer.

   **`void *internal`**

      This is for use internally by the exporting object. For example, this
      might be re-cast as an integer by the exporter and used to store flags
      about whether or not the shape, strides, and suboffsets arrays must be
      freed when the buffer is released. The consumer MUST NOT alter this
      value.

Constants:

**`PyBUF_MAX_NDIM`**

   The maximum number of dimensions the memory represents.
   Exporters MUST respect this limit, consumers of multi-dimensional
   buffers SHOULD be able to handle up to `PyBUF_MAX_NDIM` dimensions.
   Currently set to 64.

---
Source: Python documentation, https://docs.python.org/3/c-api/buffer.html. Licence: PSF License 2, examples 0BSD.
