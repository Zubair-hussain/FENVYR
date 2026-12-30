# Design and History FAQ: How fast are exceptions?

A `try`/`except` block is extremely efficient if no exceptions
are raised.  Actually
catching an exception is expensive.  In versions of Python prior to 2.0 it was
common to use this idiom:

```python
try:
    value = mydict[key]
except KeyError:
    mydict[key] = getvalue(key)
    value = mydict[key]
```

This only made sense when you expected the dict to have the key almost all the
time.  If that wasn't the case, you coded it like this:

```python
if key in mydict:
    value = mydict[key]
else:
    value = mydict[key] = getvalue(key)
```

For this specific case, you could also use ``value = dict.setdefault(key,
getvalue(key))`, but only if the `getvalue()`` call is cheap enough because it
is evaluated in all cases.

---
Source: Python documentation, https://docs.python.org/3/faq/design.html. Licence: PSF License 2, examples 0BSD.
