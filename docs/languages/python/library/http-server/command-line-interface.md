# http.server --- HTTP servers: Command-line interface

`http.server` can also be invoked directly using the `-m`
switch of the interpreter.  The following example illustrates how to serve
files relative to the current directory:

```bash
python -m http.server [OPTIONS] [port]
```

The following options are accepted:

**`port`**

   The server listens to port 8000 by default. The default can be overridden
   by passing the desired port number as an argument:

```bash
python -m http.server 9000
```

**`-b, --bind <address>`**

   Specifies a specific address to which it should bind. Both IPv4 and IPv6
   addresses are supported. By default, the server binds itself to all
   interfaces. For example, the following command causes the server to bind
   to localhost only:

```bash
python -m http.server --bind 127.0.0.1
```

   New in version 3.4

   Changed in version 3.8
      Support IPv6 in the `--bind` option.

**`-d, --directory <dir>`**

   Specifies a directory to which it should serve the files. By default,
   the server uses the current directory. For example, the following command
   uses a specific directory:

```bash
python -m http.server --directory /tmp/
```

   New in version 3.7

**`-p, --protocol <version>`**

   Specifies the HTTP version to which the server is conformant. By default,
   the server is conformant to HTTP/1.0. For example, the following command
   runs an HTTP/1.1 conformant server:

```bash
python -m http.server --protocol HTTP/1.1
```

   New in version 3.11

**`--content-type <content_type>`**

   Specifies the default Content-Type HTTP header used when the MIME type
   cannot be guessed from the URL's file extension. By default, the server
   uses `'application/octet-stream'`:

```bash
python -m http.server --content-type text/html
```

   New in version 3.15

**`--tls-cert`**

   Specifies a TLS certificate chain for HTTPS connections:

```bash
python -m http.server --tls-cert fullchain.pem
```

   New in version 3.14

**`--tls-key`**

   Specifies a private key file for HTTPS connections.

   This option requires `--tls-cert` to be specified.

   New in version 3.14

**`--tls-password-file`**

   Specifies the password file for password-protected private keys:

```bash
python -m http.server \
       --tls-cert cert.pem \
       --tls-key key.pem \
       --tls-password-file password.txt
```

   This option requires `--tls-cert` to be specified.

   New in version 3.14

**`-H, --header <header> <value>`**

   Specify an additional HTTP Response Header to send on successful HTTP 200
   responses. Can be used multiple times to send additional custom response
   headers. Headers that are sent automatically by the server (for instance
   Content-Type) will not be overwritten by the server.

   New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/library/http.server.html. Licence: PSF License 2, examples 0BSD.
