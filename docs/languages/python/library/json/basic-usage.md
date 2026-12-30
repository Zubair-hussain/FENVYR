# json --- JSON encoder and decoder: Basic Usage

**`dump(obj, fp, *, skipkeys=False, ensure_ascii=True, \`**

                   check_circular=True, allow_nan=True, cls=None, \
                   indent=None, separators=None, default=None, \
                   sort_keys=False, **kw)

   Serialize *obj* as a JSON formatted stream to *fp* (a `.write()`-supporting
   `file-like object`) using this `Python-to-JSON conversion table`.

   **Note:**

      Unlike `pickle` and `marshal`, JSON is not a framed protocol,
      so trying to serialize multiple objects with repeated calls to
      `dump` using the same *fp* will result in an invalid JSON file.

   :param object obj:
      The Python object to be serialized.

   :param fp:
      The file-like object *obj* will be serialized to.
      The `json` module always produces `str` objects,
      not `bytes` objects,
      therefore `fp.write()` must support `str` input.
   :type fp: `file-like object`

   :param bool skipkeys:
      If `True`, keys that are not of a basic type
      (`str`, `int`, `float`, `bool`, `None`)
      will be skipped instead of raising a `TypeError`.
      Default `False`.

   :param bool ensure_ascii:
      If `True` (the default), the output is guaranteed to
      have all incoming non-ASCII and non-printable characters escaped.
      If `False`, all characters will be outputted as-is, except for
      the characters that must be escaped: quotation mark, reverse solidus,
      and the control characters U+0000 through U+001F.

   :param bool check_circular:
      If `False`, the circular reference check for container types is skipped
      and a circular reference will result in a `RecursionError` (or worse).
      Default `True`.

   :param bool allow_nan:
      If `False`, serialization of out-of-range `float` values
      (`nan`, `inf`, `-inf`) will result in a `ValueError`,
      in strict compliance with the JSON specification.
      If `True` (the default), their JavaScript equivalents
      (`NaN`, `Infinity`, `-Infinity`) are used.

   :param cls:
      If set, a custom JSON encoder with the
      `JSONEncoder.default` method overridden,
      for serializing into custom datatypes.
      If `None` (the default), `JSONEncoder` is used.
   :type cls: a `JSONEncoder` subclass

   :param indent:
      If a positive integer or string, JSON array elements and
      object members will be pretty-printed with that indent level.
      A positive integer indents that many spaces per level;
      a string (such as `"\t"`) is used to indent each level.
      If zero, negative, or `""` (the empty string),
      only newlines are inserted.
      If `None` (the default), no newlines are inserted.
   :type indent: int | str | None

   :param separators:
      A two-tuple: `(item_separator, key_separator)`.
      If `None` (the default), *separators* defaults to
      `(', ', ': ')` if *indent* is `None`,
      and `(',', ': ')` otherwise.
      For the most compact JSON,
      specify `(',', ':')` to eliminate whitespace.
   :type separators: tuple | None

   :param default:
      A function that is called for objects that can't otherwise be serialized.
      It should return a JSON encodable version of the object
      or raise a `TypeError`.
      If `None` (the default), `TypeError` is raised.
   :type default: `callable` | None

   :param bool sort_keys:
      If `True`, dictionaries will be outputted sorted by key.
      Default `False`.

   **Note:**

      Keys in key/value pairs of JSON are always of the type `str`. When
      a dictionary is converted into JSON, all the keys of the dictionary are
      converted to strings. As a result of this, if a dictionary is converted
      into JSON and then back into a dictionary, the dictionary may not equal
      the original one. That is, `loads(dumps(x)) != x` if x has non-string
      keys. *sort_keys* sorts the keys before they are converted to strings,
      so numeric keys are sorted by value, not by their string representation.

   Changed in version 3.2
      Allow strings for *indent* in addition to integers.

   Changed in version 3.4
      Use `(',', ': ')` as default if *indent* is not `None`.

   Changed in version 3.6
      All optional parameters are now `keyword-only`.

**`dumps(obj, *, skipkeys=False, ensure_ascii=True, \`**

                    check_circular=True, allow_nan=True, cls=None, \
                    indent=None, separators=None, default=None, \
                    sort_keys=False, **kw)

   Serialize *obj* to a JSON formatted `str` using this `conversion
   table`.  The arguments have the same meaning as in
   `dump`.

**`load(fp, *, cls=None, object_hook=None, parse_float=None, \`**

                   parse_int=None, parse_constant=None, \
                   object_pairs_hook=None, array_hook=None, **kw)

   Deserialize *fp* to a Python object
   using the `JSON-to-Python conversion table`.

   :param fp:
      A `.read()`-supporting `text file` or `binary file`
      containing the JSON document to be deserialized.
   :type fp: `file-like object`

   :param cls:
      If set, a custom JSON decoder.
      Additional keyword arguments to `load`
      will be passed to the constructor of *cls*.
      If `None` (the default), `JSONDecoder` is used.
   :type cls: a `JSONDecoder` subclass

   :param object_hook:
      If set, a function that is called with the result of
      any JSON object literal decoded (a `dict`).
      The return value of this function will be used
      instead of the `dict`.
      This feature can be used to implement custom decoders,
      for example [JSON-RPC](https://www.jsonrpc.org) class hinting.
      Default `None`.
   :type object_hook: `callable` | None

   :param object_pairs_hook:
      If set, a function that is called with the result of
      any JSON object literal decoded with an ordered list of pairs.
      The return value of this function will be used
      instead of the `dict`.
      This feature can be used to implement custom decoders.
      If *object_hook* is also set, *object_pairs_hook* takes priority.
      Default `None`.
   :type object_pairs_hook: `callable` | None

   :param array_hook:
      If set, a function that is called with the result of
      any JSON array literal decoded as a Python list.
      The return value of this function will be used
      instead of the `list`.
      This feature can be used to implement custom decoders.
      Default `None`.
   :type array_hook: `callable` | None

   :param parse_float:
      If set, a function that is called with
      the string of every JSON float to be decoded.
      If `None` (the default), it is equivalent to `float(num_str)`.
      This can be used to parse JSON floats into custom datatypes,
      for example `decimal.Decimal`.
   :type parse_float: `callable` | None

   :param parse_int:
      If set, a function that is called with
      the string of every JSON int to be decoded.
      If `None` (the default), it is equivalent to `int(num_str)`.
      This can be used to parse JSON integers into custom datatypes,
      for example `float`.
   :type parse_int: `callable` | None

   :param parse_constant:
      If set, a function that is called with one of the following strings:
      `'-Infinity'`, `'Infinity'`, or `'NaN'`.
      This can be used to raise an exception
      if invalid JSON numbers are encountered.
      Default `None`.
   :type parse_constant: `callable` | None

   :raises JSONDecodeError:
      When the data being deserialized is not a valid JSON document.

   :raises UnicodeDecodeError:
      When the data being deserialized does not contain
      UTF-8, UTF-16 or UTF-32 encoded data.

   Changed in version 3.1

      * Added the optional *object_pairs_hook* parameter.
      * *parse_constant* doesn't get called on 'null', 'true', 'false' anymore.

   Changed in version 3.6

      * All optional parameters are now `keyword-only`.
      * *fp* can now be a `binary file`.
        The input encoding should be UTF-8, UTF-16 or UTF-32.

   Changed in version 3.11
      The default *parse_int* of `int` now limits the maximum length of
      the integer string via the interpreter's `integer string
      conversion length limitation` to help avoid denial
      of service attacks.

   Changed in version 3.15
      Added the optional *array_hook* parameter.

**`loads(s, *, cls=None, object_hook=None, parse_float=None, parse_int=None, parse_constant=None, object_pairs_hook=None, array_hook=None, **kw)`**

   Identical to `load`, but instead of a file-like object,
   deserialize *s* (a `str`, `bytes` or `bytearray`
   instance containing a JSON document) to a Python object using this
   `conversion table`.

   Changed in version 3.6
      *s* can now be of type `bytes` or `bytearray`. The
      input encoding should be UTF-8, UTF-16 or UTF-32.

   Changed in version 3.9
      The keyword argument *encoding* has been removed.

---
Source: Python documentation, https://docs.python.org/3/library/json.html. Licence: PSF License 2, examples 0BSD.
