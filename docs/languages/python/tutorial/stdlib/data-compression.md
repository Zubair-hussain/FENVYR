# Brief tour of the standard library: Data compression

Common data archiving and compression formats are directly supported by modules
including: `zlib`, `gzip`, `bz2`, `lzma`, `zipfile` and
`tarfile`.

```python
>>> import zlib
>>> s = b'witch which has which witches wrist watch'
>>> len(s)
41
>>> t = zlib.compress(s)
>>> len(t)
37
>>> zlib.decompress(t)
b'witch which has which witches wrist watch'
>>> zlib.crc32(s)
226805979
```

---
Source: Python documentation, https://docs.python.org/3/tutorial/stdlib.html. Licence: PSF License 2, examples 0BSD.
