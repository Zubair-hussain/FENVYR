# Frame objects: Frame locals proxies

New in version 3.13

The `frame.f_locals` attribute on a `frame object`
is an instance of a "frame-locals proxy". The proxy object exposes a
write-through view of the underlying locals dictionary for the frame. This
ensures that the variables exposed by `f_locals` are always up to date with
the live local variables in the frame itself.

See `667` for more information.

**`PyTypeObject PyFrameLocalsProxy_Type`**

   The type of frame `locals` proxy objects.

**`int PyFrameLocalsProxy_Check(PyObject *obj)`**

   Return non-zero if *obj* is a frame `locals` proxy.

---
Source: Python documentation, https://docs.python.org/3/c-api/frame.html. Licence: PSF License 2, examples 0BSD.
