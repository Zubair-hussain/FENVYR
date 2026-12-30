# tomllib --- Parse TOML files: Examples

Parsing a TOML file:

```python
import tomllib

with open("pyproject.toml", "rb") as f:
    data = tomllib.load(f)
```

Parsing a TOML string:

```python
import tomllib

toml_str = """
python-version = "3.11.0"
python-implementation = "CPython"
"""

data = tomllib.loads(toml_str)
```

---
Source: Python documentation, https://docs.python.org/3/library/tomllib.html. Licence: PSF License 2, examples 0BSD.
