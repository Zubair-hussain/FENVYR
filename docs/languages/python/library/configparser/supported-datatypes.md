# configparser --- Configuration file parser: Supported Datatypes

Config parsers do not guess datatypes of values in configuration files, always
storing them internally as strings.  This means that if you need other
datatypes, you should convert on your own:

```python
>>> int(topsecret['Port'])
50022
>>> float(topsecret['CompressionLevel'])
9.0
```

Since this task is so common, config parsers provide a range of handy getter
methods to handle integers, floats and booleans.  The last one is the most
interesting because simply passing the value to `bool()` would do no good
since `bool('False')` is still `True`.  This is why config parsers also
provide `ConfigParser.getboolean`.  This method is case-insensitive and
recognizes Boolean values from `'yes'`/`'no'`, `'on'`/`'off'`,
`'true'`/`'false'` and `'1'`/`'0'` [1]_.  For example:

```python
>>> topsecret.getboolean('ForwardX11')
False
>>> config['forge.example'].getboolean('ForwardX11')
True
>>> config.getboolean('forge.example', 'Compression')
True
```

Apart from `ConfigParser.getboolean`, config parsers also
provide equivalent `ConfigParser.getint` and
`ConfigParser.getfloat` methods.  You can register your own
converters and customize the provided ones. [1]_

---
Source: Python documentation, https://docs.python.org/3/library/configparser.html. Licence: PSF License 2, examples 0BSD.
