# configparser --- Configuration file parser: Unnamed Sections

The name of the first section (or unique) may be omitted and values
retrieved by the `UNNAMED_SECTION` attribute.

```python
>>> config = """
... option = value
...
... [  Section 2  ]
... another = val
... """
>>> unnamed = configparser.ConfigParser(allow_unnamed_section=True)
>>> unnamed.read_string(config)
>>> unnamed.get(configparser.UNNAMED_SECTION, 'option')
'value'
```

---
Source: Python documentation, https://docs.python.org/3/library/configparser.html. Licence: PSF License 2, examples 0BSD.
