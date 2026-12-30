# An introduction to the ipaddress module: Networks as lists of Addresses

It's sometimes useful to treat networks as lists.  This means it is possible
to index them like this:

```python
>>> net4[1]
IPv4Address('192.0.2.1')
>>> net4[-1]
IPv4Address('192.0.2.255')
>>> net6[1]
IPv6Address('2001:db8::1')
>>> net6[-1]
IPv6Address('2001:db8::ffff:ffff')
```

It also means that network objects lend themselves to using the list
membership test syntax like this:

```python
if address in network:
    # do something
```

Containment testing is done efficiently based on the network prefix:

```python
>>> addr4 = ipaddress.ip_address('192.0.2.1')
>>> addr4 in ipaddress.ip_network('192.0.2.0/24')
True
>>> addr4 in ipaddress.ip_network('192.0.3.0/24')
False
```

---
Source: Python documentation, https://docs.python.org/3/howto/ipaddress.html. Licence: PSF License 2, examples 0BSD.
