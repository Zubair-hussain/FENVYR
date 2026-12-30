# pickle --- Python object serialization

**`pickle`**

**Source code:** `Lib/pickle.py`

--------------

The `pickle` module implements binary protocols for serializing and
de-serializing a Python object structure.  *"Pickling"* is the process
whereby a Python object hierarchy is converted into a byte stream, and
*"unpickling"* is the inverse operation, whereby a byte stream
(from a `binary file` or `bytes-like object`) is converted
back into an object hierarchy.  Pickling (and unpickling) is alternatively
known as "serialization", "marshalling," [#]_ or "flattening"; however, to
avoid confusion, the terms used here are "pickling" and "unpickling".

**Warning:**

   The `pickle` module **is not secure**. Only unpickle data you trust.

   It is possible to construct malicious pickle data which will **execute
   arbitrary code during unpickling**.  For more detail, read the
   `security considerations`.

---
Source: Python documentation, https://docs.python.org/3/library/pickle.html. Licence: PSF License 2, examples 0BSD.
