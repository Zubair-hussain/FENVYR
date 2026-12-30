# An introduction to the ipaddress module: Comparisons

`ipaddress` provides some simple, hopefully intuitive ways to compare
objects, where it makes sense:

```python
>>> ipaddress.ip_address('192.0.2.1') < ipaddress.ip_address('192.0.2.2')
True
```

A `TypeError` exception is raised if you try to compare objects of
different versions or different types.

---
Source: Python documentation, https://docs.python.org/3/howto/ipaddress.html. Licence: PSF License 2, examples 0BSD.
