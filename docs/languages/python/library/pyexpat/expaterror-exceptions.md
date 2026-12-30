# xml.parsers.expat --- Fast XML parsing using Expat: ExpatError Exceptions

`ExpatError` exceptions have a number of interesting attributes:

**`ExpatError.code`**

   Expat's internal error number for the specific error.  The
   `errors.messages` dictionary maps
   these error numbers to Expat's error messages.  For example:

```python
from xml.parsers.expat import ParserCreate, ExpatError, errors

p = ParserCreate()
try:
    p.Parse(some_xml_document)
except ExpatError as err:
    print("Error:", errors.messages[err.code])
```

   The `xml.parsers.expat.errors` module also provides error message
   constants and a dictionary `xml.parsers.expat.errors.codes` mapping
   these messages back to the error codes, see below.

**`ExpatError.lineno`**

   Line number on which the error was detected.  The first line is numbered `1`.

**`ExpatError.offset`**

   Character offset into the line where the error occurred.  The first column is
   numbered `0`.

---
Source: Python documentation, https://docs.python.org/3/library/pyexpat.html. Licence: PSF License 2, examples 0BSD.
