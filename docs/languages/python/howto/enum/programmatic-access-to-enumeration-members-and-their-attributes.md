# Enum guide: Programmatic access to enumeration members and their attributes

Sometimes it's useful to access members in enumerations programmatically (i.e.
situations where `Color.RED` won't do because the exact color is not known
at program-writing time).  `Enum` allows such access:

```python
>>> Color(1)
<Color.RED: 1>
>>> Color(3)
<Color.BLUE: 3>
```

If you want to access enum members by *name*, use item access:

```python
>>> Color['RED']
<Color.RED: 1>
>>> Color['GREEN']
<Color.GREEN: 2>
```

If you have an enum member and need its `name` or `value`:

```python
>>> member = Color.RED
>>> member.name
'RED'
>>> member.value
1
```

---
Source: Python documentation, https://docs.python.org/3/howto/enum.html. Licence: PSF License 2, examples 0BSD.
