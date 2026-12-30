# ssl --- TLS/SSL wrapper for socket objects: TLS 1.3

New in version 3.7

The TLS 1.3 protocol behaves slightly differently than previous version
of TLS/SSL. Some new TLS 1.3 features are not yet available.

- TLS 1.3 uses a disjunct set of cipher suites.  All AES-GCM and ChaCha20
  cipher suites are enabled by default.  To restrict which TLS 1.3 ciphers
  are allowed, the `SSLContext.set_ciphersuites` method should be
  called instead of `SSLContext.set_ciphers`, which only affects
  ciphers in older TLS versions.  The `SSLContext.get_ciphers` method
  returns information about ciphers for both TLS 1.3 and earlier versions
  and the method `SSLSocket.cipher` returns information about the
  negotiated cipher for both TLS 1.3 and earlier versions once a connection
  is established.
- Session tickets are no longer sent as part of the initial handshake and
  are handled differently.  `SSLSocket.session` and `SSLSession`
  are not compatible with TLS 1.3.
- Client-side certificates are also no longer verified during the initial
  handshake.  A server can request a certificate at any time.  Clients
  process certificate requests while they send or receive application data
  from the server.
- TLS 1.3 features like early data, deferred TLS client cert request,
  and rekeying are not supported yet.

### Encrypted Client Hello

New in version 3.16

Encrypted Client Hello (ECH) encrypts values in the ClientHello record sent when
establishing a TLS connection. It requires an ECHConfigList containing algorithm
parameters, a public key, and a public name used in the unencrypted outer
ClientHello. ECH requires OpenSSL 4.0 or later with ECH enabled; check
`HAS_ECH` before using it.

Servers can load a PEM file containing their ECH private key and configuration
with `SSLContext.load_ech_keys`. Clients use the corresponding public
ECHConfigList, published in DNS for each host, as the *ech_config* argument of
`SSLContext.wrap_socket` or `SSLContext.wrap_bio`, or for every
connection from a context with `SSLContext.set_ech_config`.

A server that has rotated its ECH keys rejects the connection and provides a
retry configuration, which the handshake raises as
`SSLECHRejectedError`. The following example uses a binary-encoded
ECHConfigList discovered through DNS and retries once with the server's
`SSLECHRejectedError.retry_config` if it is not empty, or without ECH
if the authenticated server has securely disabled it.

The following example shows how to connect to a website with HTTP with an ECH
configuration:

```python
import http.client
import socket
import ssl

def connect_with_tls_ech(hostname, ech_config):
    context = ssl.create_default_context()
    context.set_ech_config(ech_config)
    sock = socket.create_connection((hostname, 443), timeout=10)
    family = sock.family
    address = sock.getpeername()
    for attempt in range(2):
        try:
            if attempt:
                sock = socket.socket(family, socket.SOCK_STREAM)
                sock.settimeout(10)
                sock.connect(address)
            return context.wrap_socket(sock, server_hostname=hostname)
        except ssl.SSLECHRejectedError as exc:
            sock.close()
            if attempt:
                raise
            if exc.retry_config:
                context.set_ech_config(exc.retry_config)
            else:
                context = ssl.create_default_context()
        except BaseException:
            sock.close()
            raise

hostname = "python.org"
ech_config = ...  # Replace with an ECHConfigList discovered through DNS.

with connect_with_tls_ech(hostname, ech_config) as ssock:
    print("ECH status:", ssock.get_ech_status().name)
    request = (
        "GET / HTTP/1.1\r\n"
        f"Host: {hostname}\r\n"
        "Connection: close\r\n\r\n"
    )
    ssock.sendall(request.encode("ascii"))
    with http.client.HTTPResponse(ssock) as response:
        response.begin()
        print(f"HTTP {response.status} {response.reason}")
        for name, value in response.getheaders():
            print(f"{name}: {value}")
        print()
        print(response.read().decode("utf-8", errors="replace"))
```

The following classes, methods, and attributes will be useful for using ECH:

 - `ECHStatus`
 - `SSLECHRejectedError`
 - `SSLContext.load_ech_keys`
 - `SSLContext.set_ech_config`
 - `SSLContext.set_outer_alpn_protocols`
 - `SSLSocket.set_ech_config`
 - `SSLSocket.get_ech_status`
 - `SSLSocket.get_ech_retry_config`

**See also:**

   Class `socket.socket`
       Documentation of underlying `socket` class

   [SSL/TLS Strong Encryption: An Introduction](https://httpd.apache.org/docs/trunk/en/ssl/ssl_intro.html)
       Intro from the Apache HTTP Server documentation

   `RFC 1422: Privacy Enhancement for Internet Electronic Mail: Part II: Certificate-Based Key Management`
       Steve Kent

   `RFC 4086: Randomness Requirements for Security`
       Donald E. Eastlake, Jeffrey I. Schiller, Steve Crocker

   `RFC 5280: Internet X.509 Public Key Infrastructure Certificate and Certificate Revocation List (CRL) Profile`
       David Cooper et al.

   `RFC 5246: The Transport Layer Security (TLS) Protocol Version 1.2`
       Tim Dierks and Eric Rescorla.

   `RFC 6066: Transport Layer Security (TLS) Extensions`
       Donald E. Eastlake

   [IANA TLS: Transport Layer Security (TLS) Parameters](https://www.iana.org/assignments/tls-parameters/tls-parameters.xml)
       IANA

   `RFC 7525: Recommendations for Secure Use of Transport Layer Security (TLS) and Datagram Transport Layer Security (DTLS)`
       IETF

   [Mozilla's Server Side TLS recommendations](https://wiki.mozilla.org/Security/Server_Side_TLS)
       Mozilla

---
Source: Python documentation, https://docs.python.org/3/library/ssl.html. Licence: PSF License 2, examples 0BSD.
