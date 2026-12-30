# dbm --- Interfaces to Unix "databases": Key and value types

The accepted types for keys and values vary by backend. Keys and values are
handled the same way, except where noted below:

* **Traditional backends:**

  * `dbm.gnu` and `dbm.ndbm`: Accept `str` and `bytes`
    objects.
  * `dbm.dumb`: Accepts `str` and `bytes` objects;
    `bytearray` is acceptable as a value, but not as a key.

* **SQLite backend** (`dbm.sqlite3`): Accepts `str`, `bytes`,
  `int`, `float`, `bool`, `bytearray`,
  `memoryview`, and `array.array` objects.

**Storage format:**

All keys and values are stored as `bytes` objects in the database.
When retrieving, you'll always get bytes back, regardless of the original
type stored.

**Type conversion examples:**

* `db['key'] = 'string'` stored as `b'string'`
* `db['key'] = bytearray(b'data')` stored as `b'data'`
  (`dbm.dumb` and `dbm.sqlite3` only)
* `db['key'] = 42` stored as `b'42'` (`dbm.sqlite3` only)
* `db['key'] = 3.14` stored as `b'3.14'` (`dbm.sqlite3` only)
* `db['key'] = True` stored as `b'1'` (`dbm.sqlite3` only)
* `db['key'] = False` stored as `b'0'` (`dbm.sqlite3` only)
* `db['key'] = memoryview(b'data')` stored as `b'data'`
  (`dbm.sqlite3` only)
* `db['key'] = array.array('i', [1, 2, 3])` stored as bytes (for example, on
  little-endian: `b'\x01\x00\x00\x00\x02\x00\x00\x00\x03\x00\x00\x00'`)
  (`dbm.sqlite3` only)

The following example records some hostnames and a corresponding title,  and
then prints out the contents of the database:

```python
import dbm

# Open database, creating it if necessary.
with dbm.open('cache', 'c') as db:

    # Record some values
    db[b'hello'] = b'there'
    db['www.python.org'] = 'Python Website'
    db['www.cnn.com'] = 'Cable News Network'

    # Note that the keys are considered bytes now.
    assert db[b'www.python.org'] == b'Python Website'
    # Notice how the value is now in bytes.
    assert db['www.cnn.com'] == b'Cable News Network'

    # Often-used methods of the dict interface work too.
    print(db.get('python.org', b'not present'))

    # Storing a non-string key or value behavior depends on the backend:
    # - Traditional backends (ndbm, gnu, dumb) will raise a TypeError
    # - The sqlite3 backend accepts it and converts to bytes
    db['www.yahoo.com'] = 4

# db is automatically closed when leaving the with statement.
```

**See also:**

   Module `shelve`
      Persistence module which stores non-string data.

The individual submodules are described in the following sections.

---
Source: Python documentation, https://docs.python.org/3/library/dbm.html. Licence: PSF License 2, examples 0BSD.
