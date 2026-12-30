# Fetching internet resources with urllib: Openers and Handlers

When you fetch a URL you use an opener (an instance of the perhaps
confusingly named `urllib.request.OpenerDirector`). Normally we have been using
the default opener - via `urlopen` - but you can create custom
openers. Openers use handlers. All the "heavy lifting" is done by the
handlers. Each handler knows how to open URLs for a particular URL scheme (http,
ftp, etc.), or how to handle an aspect of URL opening, for example HTTP
redirections or HTTP cookies.

You will want to create openers if you want to fetch URLs with specific handlers
installed, for example to get an opener that handles cookies, or to get an
opener that does not handle redirections.

To create an opener, instantiate an `OpenerDirector`, and then call
`.add_handler(some_handler_instance)` repeatedly.

Alternatively, you can use `build_opener`, which is a convenience function for
creating opener objects with a single function call.  `build_opener` adds
several handlers by default, but provides a quick way to add more and/or
override the default handlers.

Other sorts of handlers you might want to can handle proxies, authentication,
and other common but slightly specialised situations.

`install_opener` can be used to make an `opener` object the (global) default
opener. This means that calls to `urlopen` will use the opener you have
installed.

Opener objects have an `open` method, which can be called directly to fetch
urls in the same way as the `urlopen` function: there's no need to call
`install_opener`, except as a convenience.

---
Source: Python documentation, https://docs.python.org/3/howto/urllib2.html. Licence: PSF License 2, examples 0BSD.
