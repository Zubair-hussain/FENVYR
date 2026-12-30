# Buffer Protocol: Complex arrays

### NumPy-style: shape and strides

The logical structure of NumPy-style arrays is defined by `Py_buffer.itemsize`,
`Py_buffer.ndim`, `Py_buffer.shape` and `Py_buffer.strides`.

If `ndim == 0`, the memory location pointed to by `Py_buffer.buf` is
interpreted as a scalar of size `Py_buffer.itemsize`. In that case,
both `Py_buffer.shape` and `Py_buffer.strides` are `NULL`.

If `Py_buffer.strides` is `NULL`, the array is interpreted as
a standard n-dimensional C-array. Otherwise, the consumer must access an
n-dimensional array as follows:

```c
ptr = (char *)buf + indices[0] * strides[0] + ... + indices[n-1] * strides[n-1];
item = *((typeof(item) *)ptr);
```

As noted above, `Py_buffer.buf` can point to any location within
the actual memory block. An exporter can check the validity of a buffer with
this function:

```python
def verify_structure(memlen, itemsize, ndim, shape, strides, offset):
    """Verify that the parameters represent a valid array within
       the bounds of the allocated memory:
           char *mem: start of the physical memory block
           memlen: length of the physical memory block
           offset: (char *)buf - mem
    """
    if offset % itemsize:
        return False
    if offset < 0 or offset+itemsize > memlen:
        return False
    if any(v % itemsize for v in strides):
        return False

    if ndim <= 0:
        return ndim == 0 and not shape and not strides
    if 0 in shape:
        return True

    imin = sum(strides[j]*(shape[j]-1) for j in range(ndim)
               if strides[j] <= 0)
    imax = sum(strides[j]*(shape[j]-1) for j in range(ndim)
               if strides[j] > 0)

    return 0 <= offset+imin and offset+imax+itemsize <= memlen
```

### PIL-style: shape, strides and suboffsets

In addition to the regular items, PIL-style arrays can contain pointers
that must be followed in order to get to the next element in a dimension.
For example, the regular three-dimensional C-array `char v[2][2][3]` can
also be viewed as an array of 2 pointers to 2 two-dimensional arrays:
`char (*v[2])[2][3]`. In suboffsets representation, those two pointers
can be embedded at the start of `Py_buffer.buf`, pointing
to two `char x[2][3]` arrays that can be located anywhere in memory.

Here is a function that returns a pointer to the element in an N-D array
pointed to by an N-dimensional index when there are both non-`NULL` strides
and suboffsets:

```python
void *get_item_pointer(int ndim, void *buf, Py_ssize_t *strides,
                       Py_ssize_t *suboffsets, Py_ssize_t *indices) {
    char *pointer = (char*)buf;
    int i;
    for (i = 0; i < ndim; i++) {
        pointer += strides[i] * indices[i];
        if (suboffsets[i] >=0 ) {
            pointer = *((char**)pointer) + suboffsets[i];
        }
    }
    return (void*)pointer;
}
```

---
Source: Python documentation, https://docs.python.org/3/c-api/buffer.html. Licence: PSF License 2, examples 0BSD.
