# An introduction to the ipaddress module: Using IP Addresses with other modules

Other modules that use IP addresses (such as `socket`) usually won't
accept objects from this module directly. Instead, they must be coerced to
an integer or string that the other module will accept:

```python
>>> addr4 = ipaddress.ip_address('192.0.2.1')
>>> str(addr4)
'192.0.2.1'
>>> int(addr4)
3221225985
```

---
Source: Python documentation, https://docs.python.org/3/howto/ipaddress.html. Licence: PSF License 2, examples 0BSD.
