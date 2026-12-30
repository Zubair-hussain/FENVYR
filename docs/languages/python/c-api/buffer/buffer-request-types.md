# Buffer Protocol: Buffer request types

Buffers are usually obtained by sending a buffer request to an exporting
object via `PyObject_GetBuffer`. Since the complexity of the logical
structure of the memory can vary drastically, the consumer uses the *flags*
argument to specify the exact buffer type it can handle.

All `Py_buffer` fields are unambiguously defined by the request
type.

### request-independent fields

The following fields are not influenced by *flags* and must always be filled in
with the correct values: `Py_buffer.obj`, `Py_buffer.buf`,
`Py_buffer.len`, `Py_buffer.itemsize`, `Py_buffer.ndim`.

### readonly, format

   **`PyBUF_WRITABLE`**

      Controls the `Py_buffer.readonly` field. If set, the exporter
      MUST provide a writable buffer or else report failure. Otherwise, the
      exporter MAY provide either a read-only or writable buffer, but the choice
      MUST be consistent for all consumers. For example, `PyBUF_SIMPLE | PyBUF_WRITABLE`
      can be used to request a simple writable buffer.

   **`PyBUF_WRITEABLE`**

      This is an alias to `PyBUF_WRITABLE`.

   **`PyBUF_FORMAT`**

      Controls the `Py_buffer.format` field. If set, this field MUST
      be filled in correctly. Otherwise, this field MUST be `NULL`.

`PyBUF_WRITABLE` can be \|'d to any of the flags in the next section.
Since `PyBUF_SIMPLE` is defined as 0, `PyBUF_WRITABLE`
can be used as a stand-alone flag to request a simple writable buffer.

`PyBUF_FORMAT` must be \|'d to any of the flags except `PyBUF_SIMPLE`, because
the latter already implies format `B` (unsigned bytes). `PyBUF_FORMAT` cannot be
used on its own.

### shape, strides, suboffsets

The flags that control the logical structure of the memory are listed
in decreasing order of complexity. Note that each flag contains all bits
of the flags below it.

   These values are available when compiling for the
   `Stable ABI` since version 3.11.

      :align: left

      * - Request
        - shape
        - strides
        - suboffsets
      * - .. c:macro:: PyBUF_INDIRECT
        - yes
        - yes
        - if needed
      * - .. c:macro:: PyBUF_STRIDES
        - yes
        - yes
        - NULL
      * - .. c:macro:: PyBUF_ND
        - yes
        - NULL
        - NULL
      * - .. c:macro:: PyBUF_SIMPLE
        - NULL
        - NULL
        - NULL

### contiguity requests

C or Fortran `contiguity` can be explicitly requested,
with and without stride information. Without stride information, the buffer
must be C-contiguous.

   These values are available when compiling for the
   `Stable ABI` since version 3.11.

      :align: left

      * - Request
        - shape
        - strides
        - suboffsets
        - contig
      * - .. c:macro:: PyBUF_C_CONTIGUOUS
        - yes
        - yes
        - NULL
        - C
      * - .. c:macro:: PyBUF_F_CONTIGUOUS
        - yes
        - yes
        - NULL
        - F
      * - .. c:macro:: PyBUF_ANY_CONTIGUOUS
        - yes
        - yes
        - NULL
        - C or F
      * - `PyBUF_ND`
        - yes
        - NULL
        - NULL
        - C

### compound requests

All possible requests are fully defined by some combination of the flags in
the previous section. For convenience, the buffer protocol provides frequently
used combinations as single flags.

In the following table *U* stands for undefined contiguity. The consumer would
have to call `PyBuffer_IsContiguous` to determine contiguity.

   These values are available when compiling for the
   `Stable ABI` since version 3.11.

      :align: left

      * - Request
        - shape
        - strides
        - suboffsets
        - contig
        - readonly
        - format
      * - .. c:macro:: PyBUF_FULL
        - yes
        - yes
        - if needed
        - U
        - 0
        - yes
      * - .. c:macro:: PyBUF_FULL_RO
        - yes
        - yes
        - if needed
        - U
        - 1 or 0
        - yes
      * - .. c:macro:: PyBUF_RECORDS
        - yes
        - yes
        - NULL
        - U
        - 0
        - yes
      * - .. c:macro:: PyBUF_RECORDS_RO
        - yes
        - yes
        - NULL
        - U
        - 1 or 0
        - yes
      * - .. c:macro:: PyBUF_STRIDED
        - yes
        - yes
        - NULL
        - U
        - 0
        - NULL
      * - .. c:macro:: PyBUF_STRIDED_RO
        - yes
        - yes
        - NULL
        - U
        - 1 or 0
        - NULL
      * - .. c:macro:: PyBUF_CONTIG
        - yes
        - NULL
        - NULL
        - C
        - 0
        - NULL
      * - .. c:macro:: PyBUF_CONTIG_RO
        - yes
        - NULL
        - NULL
        - C
        - 1 or 0
        - NULL

---
Source: Python documentation, https://docs.python.org/3/c-api/buffer.html. Licence: PSF License 2, examples 0BSD.
