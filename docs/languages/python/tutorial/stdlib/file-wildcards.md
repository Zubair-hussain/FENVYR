# Brief tour of the standard library: File wildcards

The `glob` module provides a function for making file lists from directory
wildcard searches:

```python
>>> import glob
>>> glob.glob('*.py')
['primes.py', 'random.py', 'quote.py']
```

---
Source: Python documentation, https://docs.python.org/3/tutorial/stdlib.html. Licence: PSF License 2, examples 0BSD.
