# io --- Core tools for working with streams: Static typing

The following protocols can be used for annotating function and method
arguments for simple stream reading or writing operations. They are decorated
with `typing.runtime_checkable`.

**`Reader[T]`**

   Generic protocol for reading from a file or other input stream. `T` will
   usually be `str` or `bytes`, but can be any type that is
   read from the stream.

   New in version 3.14

   **`read()`**

               read(size, /)

      Read data from the input stream and return it. If *size* is
      specified, it should be an integer, and at most *size* items
      (bytes/characters) will be read.

   For example:

```python
def read_it(reader: Reader[str]):
    data = reader.read(11)
    assert isinstance(data, str)
```

**`Writer[T]`**

   Generic protocol for writing to a file or other output stream. `T` will
   usually be `str` or `bytes`, but can be any type that can be
   written to the stream.

   New in version 3.14

   **`write(data, /)`**

      Write *data* to the output stream and return the number of items
      (bytes/characters) written.

   For example:

```python
def write_binary(writer: Writer[bytes]):
    writer.write(b"Hello world!\n")
```

See `typing-io` for other I/O related protocols and classes that can be
used for static type checking.

---
Source: Python documentation, https://docs.python.org/3/library/io.html. Licence: PSF License 2, examples 0BSD.
