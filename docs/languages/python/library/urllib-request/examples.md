# urllib.request --- Extensible library for opening URLs: Examples

In addition to the examples below, more examples are given in
`urllib-howto`.

This example gets the python.org main page and displays the first 300 bytes of
it:

```python
>>> import urllib.request
>>> with urllib.request.urlopen('https://www.python.org/') as f:
...     # The response may be compressed (for example, 'gzip').
...     print(f.headers.get('Content-Encoding'))
...     data = f.read()
...     if f.headers.get('Content-Encoding') == 'gzip':
...         import gzip
...         data = gzip.decompress(data)
...     print(data[:300].decode('utf-8', errors='replace'))
```

Note that calling `read()` on the response returned by `urlopen` returns
a `bytes` object.  This is because there is no way for `urlopen` to
automatically determine the encoding of the byte stream it receives from the
HTTP server. In general, a program will decode the returned bytes object to a
string once it determines or guesses the appropriate encoding.

The following HTML spec document, https://html.spec.whatwg.org/#charset, lists
the various ways in which an HTML or an XML document could have specified its
encoding information.

For additional information, see the W3C document: https://www.w3.org/International/questions/qa-html-encoding-declarations.

As the python.org website uses *utf-8* encoding as specified in its meta tag, we
will use the same for decoding the bytes object:

```python
>>> with urllib.request.urlopen('https://www.python.org/') as f:
...     # Check for compression and decode appropriately.
...     enc = f.headers.get('Content-Encoding')
...     data = f.read()
...     if enc == 'gzip':
...         import gzip
...         data = gzip.decompress(data)
...     print(data[:100].decode('utf-8', errors='replace'))
...
```

It is also possible to achieve the same result without using the
`context manager` approach:

```python
>>> import urllib.request
>>> f = urllib.request.urlopen('https://www.python.org/')
>>> try:
...     enc = f.headers.get('Content-Encoding')
...     data = f.read()
...     if enc == 'gzip':
...         import gzip
...         data = gzip.decompress(data)
...     print(data[:100].decode('utf-8', errors='replace'))
... finally:
...     f.close()
```

In the following example, we are sending a data-stream to the stdin of a CGI
and reading the data it returns to us. Note that this example will only work
when the Python installation supports SSL.

```python
>>> import urllib.request
>>> req = urllib.request.Request(url='https://localhost/cgi-bin/test.cgi',
...                       data=b'This data is passed to stdin of the CGI')
>>> with urllib.request.urlopen(req) as f:
...     print(f.read().decode('utf-8'))
...
Got Data: "This data is passed to stdin of the CGI"
```

The code for the sample CGI used in the above example is:

```python
#!/usr/bin/env python
import sys
data = sys.stdin.read()
print('Content-type: text/plain\n\nGot Data: "%s"' % data)
```

Here is an example of doing a `PUT` request using `Request`:

```python
import urllib.request
DATA = b'some data'
req = urllib.request.Request(url='http://localhost:8080', data=DATA, method='PUT')
with urllib.request.urlopen(req) as f:
    pass
print(f.status)
print(f.reason)
```

Use of Basic HTTP Authentication:

```python
import urllib.request
# Create an OpenerDirector with support for Basic HTTP Authentication...
auth_handler = urllib.request.HTTPBasicAuthHandler()
auth_handler.add_password(realm='PDQ Application',
                          uri='https://mahler:8092/site-updates.py',
                          user='klem',
                          passwd='kadidd!ehopper')
opener = urllib.request.build_opener(auth_handler)
# ...and install it globally so it can be used with urlopen.
urllib.request.install_opener(opener)
with urllib.request.urlopen('http://www.example.com/login.html') as f:
    print(f.read().decode('utf-8'))
```

`build_opener` provides many handlers by default, including a
`ProxyHandler`.  By default, `ProxyHandler` uses the environment
variables named `<scheme>_proxy`, where `<scheme>` is the URL scheme
involved.  For example, the `http_proxy` environment variable is read to
obtain the HTTP proxy's URL.

This example replaces the default `ProxyHandler` with one that uses
programmatically supplied proxy URLs, and adds proxy authorization support with
`ProxyBasicAuthHandler`.

```python
proxy_handler = urllib.request.ProxyHandler({'http': 'http://www.example.com:3128/'})
proxy_auth_handler = urllib.request.ProxyBasicAuthHandler()
proxy_auth_handler.add_password('realm', 'host', 'username', 'password')

opener = urllib.request.build_opener(proxy_handler, proxy_auth_handler)
# This time, rather than install the OpenerDirector, we use it directly:
with opener.open('http://www.example.com/login.html') as f:
   print(f.read().decode('utf-8'))
```

Proxy auto-config (PAC) files select a proxy for each URL, so they cannot be
described by the *proxies* mapping that `ProxyHandler` expects.  The
`pypac` package finds and evaluates PAC files; its `ProxyResolver`
can be used to write a handler that consults the PAC file once per request:

```python
import urllib.error
import urllib.request
from pypac import get_pac
from pypac.resolver import ProxyResolver

class PACProxyHandler(urllib.request.ProxyHandler):

    def __init__(self, resolver):
        self.resolver = resolver
        # An empty mapping suppresses the <protocol>_open methods that
        # ProxyHandler would make from a static proxies mapping.
        super().__init__({})

    def _pac_open(self, req, protocol):
        proxy = self.resolver.get_proxy(req.full_url)
        if proxy is None:
            raise urllib.error.URLError('no proxy available')
        if proxy == 'DIRECT':
            return None  # continue with the remaining handlers
        if proxy.startswith('socks'):
            raise urllib.error.URLError('SOCKS proxies are not supported')
        return self.proxy_open(req, proxy, protocol)

    def http_open(self, req):
        return self._pac_open(req, 'http')

    def https_open(self, req):
        return self._pac_open(req, 'https')

opener = urllib.request.build_opener(PACProxyHandler(ProxyResolver(get_pac())))
with opener.open('http://www.example.com/') as f:
    print(f.read().decode('utf-8'))
```

Note that a PAC file may also select a SOCKS proxy, which `urllib.request`
cannot use, and that the `no_proxy` environment variable and the
operating system's proxy bypass list still apply to requests the PAC file
assigned to a proxy.

Adding HTTP headers:

Use the *headers* argument to the `Request` constructor, or:

```python
import urllib.request
req = urllib.request.Request('http://www.example.com/')
req.add_header('Referer', 'https://www.python.org/')
# Customize the default User-Agent header value:
req.add_header('User-Agent', 'urllib-example/0.1 (Contact: . . .)')
with urllib.request.urlopen(req) as f:
    print(f.read().decode('utf-8'))
```

`OpenerDirector` automatically adds a `User-Agent` header to
every `Request`.  To change this:

```python
import urllib.request
opener = urllib.request.build_opener()
opener.addheaders = [('User-agent', 'Mozilla/5.0')]
with opener.open('http://www.example.com/') as f:
   print(f.read().decode('utf-8'))
```

Also, remember that a few standard headers (`Content-Length`,
`Content-Type` and `Host`)
are added when the `Request` is passed to `urlopen` (or
`OpenerDirector.open`).

Here is an example session that uses the `GET` method to retrieve a URL
containing parameters:

```python
>>> import urllib.request
>>> import urllib.parse
>>> params = urllib.parse.urlencode({'spam': 1, 'eggs': 2, 'bacon': 0})
>>> url = "https://www.python.org/?%s" % params
>>> with urllib.request.urlopen(url) as f:
...     print(f.read().decode('utf-8'))
...
```

The following example uses the `POST` method instead. Note that params output
from urlencode is encoded to bytes before it is sent to urlopen as data:

```python
>>> import urllib.request
>>> import urllib.parse
>>> data = urllib.parse.urlencode({'spam': 1, 'eggs': 2, 'bacon': 0})
>>> data = data.encode('ascii')
>>> with urllib.request.urlopen("https://httpbin.org/post", data) as f:
...     print(f.read().decode('utf-8'))
...
```

The following example uses an explicitly specified HTTP proxy, overriding
environment settings:

```python
>>> import urllib.request
>>> proxies = {'https': 'http://proxy.example.com:8080/'}
>>> opener = urllib.request.build_opener(urllib.request.ProxyHandler(proxies))
>>> with opener.open("https://www.python.org") as f:
...     f.read().decode('utf-8')
...
```

The following example uses no proxies at all, overriding environment settings:

```python
>>> import urllib.request
>>> opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
>>> with opener.open("https://www.python.org/") as f:
...     f.read().decode('utf-8')
...
```

---
Source: Python documentation, https://docs.python.org/3/library/urllib.request.html. Licence: PSF License 2, examples 0BSD.
