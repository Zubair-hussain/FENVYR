# Fetching internet resources with urllib: Proxies

**urllib** will auto-detect your proxy settings and use those. This is through
the `ProxyHandler`, which is part of the normal handler chain when a proxy
setting is detected.  Normally that's a good thing, but there are occasions
when it may not be helpful [#]_. One way to do this is to setup our own
`ProxyHandler`, with no proxies defined. This is done using similar steps to
setting up a Basic Authentication handler:

```python
>>> proxy_support = urllib.request.ProxyHandler({})
>>> opener = urllib.request.build_opener(proxy_support)
>>> urllib.request.install_opener(opener)
```

**Note:**

    Currently `urllib.request` *does not* support fetching of `https` locations
    through a proxy.  However, this can be enabled by extending urllib.request as
    shown in the recipe [#]_.

**Note:**

    `HTTP_PROXY` will be ignored if a variable `REQUEST_METHOD` is set; see
    the documentation on `urllib.request.getproxies`.

---
Source: Python documentation, https://docs.python.org/3/howto/urllib2.html. Licence: PSF License 2, examples 0BSD.
