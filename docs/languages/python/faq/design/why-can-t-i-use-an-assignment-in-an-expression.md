# Design and History FAQ: Why can't I use an assignment in an expression?

Starting in Python 3.8, you can!

Assignment expressions using the walrus operator `:=` assign a variable in an
expression:

```python
while chunk := fp.read(200):
   print(chunk)
```

See `572` for more information.

---
Source: Python documentation, https://docs.python.org/3/faq/design.html. Licence: PSF License 2, examples 0BSD.
