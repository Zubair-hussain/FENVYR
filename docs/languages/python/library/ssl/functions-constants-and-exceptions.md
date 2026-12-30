# ssl --- TLS/SSL wrapper for socket objects: Functions, constants, and exceptions

### Socket creation

Instances of `SSLSocket` must be created using the
`SSLContext.wrap_socket` method. The helper function
`create_default_context` returns a new context with secure default
settings.

Client socket example with default context and IPv4/IPv6 dual stack:

```python
import socket
import ssl

hostname = 'www.python.org'
context = ssl.create_default_context()

with socket.create_connection((hostname, 443)) as sock:
    with context.wrap_socket(sock, server_hostname=hostname) as ssock:
        print(ssock.version())
```

Client socket example with custom context and IPv4:

```python
hostname = 'www.python.org'
# PROTOCOL_TLS_CLIENT requires valid cert chain and hostname
context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
context.load_verify_locations('path/to/cabundle.pem')

with socket.socket(socket.AF_INET, socket.SOCK_STREAM, 0) as sock:
    with context.wrap_socket(sock, server_hostname=hostname) as ssock:
        ssock.connect((hostname, 443))
        print(ssock.version())
```

Server socket example listening on localhost IPv4:

```python
context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
context.load_cert_chain('/path/to/certchain.pem', '/path/to/private.key')

with socket.socket(socket.AF_INET, socket.SOCK_STREAM, 0) as sock:
    sock.bind(('127.0.0.1', 8443))
    sock.listen(5)
    with context.wrap_socket(sock, server_side=True) as ssock:
        conn, addr = ssock.accept()
        ...
```

### Context creation

A convenience function helps create `SSLContext` objects for common
purposes.

**`create_default_context(purpose=Purpose.SERVER_AUTH, *,\`**

                                     cafile=None, capath=None, cadata=None)

   Return a new `SSLContext` object with default settings for
   the given *purpose*.  The settings are chosen by the `ssl` module,
   and usually represent a higher security level than when calling the
   `SSLContext` constructor directly.

   *cafile*, *capath*, *cadata* represent optional CA certificates to
   trust for certificate verification, as in
   `SSLContext.load_verify_locations`.  If all three are
   `None`, this function can choose to trust the system's default
   CA certificates instead.

   The settings are: `PROTOCOL_TLS_CLIENT` or
   `PROTOCOL_TLS_SERVER`, `OP_NO_SSLv2`, and `OP_NO_SSLv3`
   with high encryption cipher suites without RC4 and
   without unauthenticated cipher suites. Passing `Purpose.SERVER_AUTH`
   as *purpose* sets `SSLContext.verify_mode` to `CERT_REQUIRED`
   and either loads CA certificates (when at least one of *cafile*, *capath* or
   *cadata* is given) or uses `SSLContext.load_default_certs` to load
   default CA certificates.

   When the environment variable `SSLKEYLOGFILE` is set,
   `create_default_context` enables key logging by setting
   `SSLContext.keylog_filename` to the variable's value.

   The default settings for this context include
   `VERIFY_X509_PARTIAL_CHAIN` and `VERIFY_X509_STRICT`.
   These make the underlying OpenSSL implementation behave more like
   a conforming implementation of `5280`, in exchange for a small
   amount of incompatibility with older X.509 certificates.

   **Note:**
      The protocol, options, cipher and other settings may change to more
      restrictive values anytime without prior deprecation.  The values
      represent a fair balance between compatibility and security.

      If your application needs specific settings, you should create a
      `SSLContext` and apply the settings yourself.

   **Note:**
      If you find that when certain older clients or servers attempt to connect
      with a `SSLContext` created by this function that they get an error
      stating "Protocol or cipher suite mismatch", it may be that they only
      support SSL3.0 which this function excludes using the
      `OP_NO_SSLv3`. SSL3.0 is widely considered to be [completely broken](https://en.wikipedia.org/wiki/POODLE). If you still wish to continue to
      use this function but still allow SSL 3.0 connections you can re-enable
      them using:

```python
ctx = ssl.create_default_context(Purpose.CLIENT_AUTH)
ctx.options &= ~ssl.OP_NO_SSLv3
```

   **Note:**
      This context enables `VERIFY_X509_STRICT` by default, which
      may reject pre-`5280` or malformed certificates that the
      underlying OpenSSL implementation otherwise would accept. While disabling
      this is not recommended, you can do so using:

```python
ctx = ssl.create_default_context()
ctx.verify_flags &= ~ssl.VERIFY_X509_STRICT
```

   New in version 3.4

   Changed in version 3.4.4

     RC4 was dropped from the default cipher string.

   Changed in version 3.6

     ChaCha20/Poly1305 was added to the default cipher string.

     3DES was dropped from the default cipher string.

   Changed in version 3.8

      Support for key logging to `SSLKEYLOGFILE` was added.

   Changed in version 3.10

      The context now uses `PROTOCOL_TLS_CLIENT` or
      `PROTOCOL_TLS_SERVER` protocol instead of generic
      `PROTOCOL_TLS`.

   Changed in version 3.13

      The context now uses `VERIFY_X509_PARTIAL_CHAIN` and
      `VERIFY_X509_STRICT` in its default verify flags.

### Signature algorithms

**`get_sigalgs()`**

   Return a list of available TLS signature algorithm names used
   by servers to complete the TLS handshake or clients requesting
   certificate-based authentication. For example:

```python
>>> ssl.get_sigalgs()  # doctest: +SKIP
['ecdsa_secp256r1_sha256', 'ecdsa_secp384r1_sha384', ...]
```

   These names can be used when building string values to pass to the
   `SSLContext.set_client_sigalgs` and
   `SSLContext.set_server_sigalgs` methods.

   New in version 3.15

### Exceptions

**`SSLError`**

   Raised to signal an error from the underlying SSL implementation
   (currently provided by the OpenSSL library).  This signifies some
   problem in the higher-level encryption and authentication layer that's
   superimposed on the underlying network connection.  This error
   is a subtype of `OSError`.  The error code and message of
   `SSLError` instances are provided by the OpenSSL library.

   Changed in version 3.3
      `SSLError` used to be a subtype of `socket.error`.

   **`library`**

      A string mnemonic designating the OpenSSL submodule in which the error
      occurred, such as `SSL`, `PEM` or `X509`.  The range of possible
      values depends on the OpenSSL version.

      New in version 3.3

   **`reason`**

      A string mnemonic designating the reason this error occurred, for
      example `CERTIFICATE_VERIFY_FAILED`.  The range of possible
      values depends on the OpenSSL version.

      New in version 3.3

**`SSLZeroReturnError`**

   A subclass of `SSLError` raised when trying to read or write and
   the SSL connection has been closed cleanly.  Note that this doesn't
   mean that the underlying transport (read TCP) has been closed.

   New in version 3.3

**`SSLWantReadError`**

   A subclass of `SSLError` raised by a `non-blocking SSL socket` when trying to read or write data, but more data needs
   to be received on the underlying TCP transport before the request can be
   fulfilled.

   New in version 3.3

**`SSLWantWriteError`**

   A subclass of `SSLError` raised by a `non-blocking SSL socket` when trying to read or write data, but more data needs
   to be sent on the underlying TCP transport before the request can be
   fulfilled.

   New in version 3.3

**`SSLSyscallError`**

   A subclass of `SSLError` raised when a system error was encountered
   while trying to fulfill an operation on a SSL socket.  Unfortunately,
   there is no easy way to inspect the original errno number.

   New in version 3.3

**`SSLEOFError`**

   A subclass of `SSLError` raised when the SSL connection has been
   terminated abruptly.  Generally, you shouldn't try to reuse the underlying
   transport when this error is encountered.

   New in version 3.3

**`SSLCertVerificationError`**

   A subclass of `SSLError` raised when certificate validation has
   failed.

   New in version 3.7

   **`verify_code`**

      A numeric error number that denotes the verification error.

   **`verify_message`**

      A human readable string of the verification error.

**`SSLECHRejectedError`**

   A subclass of `SSLError` raised when the handshake fails because the
   server rejected `Encrypted Client Hello`.
   The connection cannot be used. If `retry_config` is not empty, the
   client should retry once with a new connection using that configuration.
   If it is empty, the authenticated server has securely disabled ECH, and the
   client should retry with a new connection without ECH (see `9849`,
   section 6.1.6).

   If certificate verification for the outer server name fails, the handshake
   raises `SSLCertVerificationError` instead.

   This exception is only raised when `HAS_ECH` is `True`.

   **`retry_config`**

      The server's ECH retry configuration as an ECHConfigList,
      or `b""` if the server did not provide one.

   New in version 3.16

**`CertificateError`**

   An alias for `SSLCertVerificationError`.

   Changed in version 3.7
      The exception is now an alias for `SSLCertVerificationError`.

### Random generation

**`RAND_bytes(num, /)`**

   Return *num* cryptographically strong pseudo-random bytes. Raises an
   `SSLError` if the PRNG has not been seeded with enough data or if the
   operation is not supported by the current RAND method. `RAND_status`
   can be used to check the status of the PRNG and `RAND_add` can be used
   to seed the PRNG.

   For almost all applications `os.urandom` is preferable.

   Read the Wikipedia article, [Cryptographically secure pseudorandom number
   generator (CSPRNG)](https://en.wikipedia.org/wiki/Cryptographically_secure_pseudorandom_number_generator),
   to get the requirements of a cryptographically strong generator.

   New in version 3.3

**`RAND_status()`**

   Return `True` if the SSL pseudo-random number generator has been seeded
   with 'enough' randomness, and `False` otherwise.  Use `ssl.RAND_add`
   to increase the randomness of the pseudo-random number generator.

**`RAND_add(bytes, entropy, /)`**

   Mix the given *bytes* into the SSL pseudo-random number generator.  The
   parameter *entropy* (a float) is a lower bound on the entropy contained in
   string (so you can always use `0.0`).  See `1750` for more
   information on sources of entropy.

   Changed in version 3.5
      Writable `bytes-like object` is now accepted.

### Certificate handling

   import ssl

**`cert_time_to_seconds(cert_time)`**

   Return the time in seconds since the epoch, given the `cert_time`
   string representing the "notBefore" or "notAfter" date from a
   certificate in `"%b %d %H:%M:%S %Y %Z"` strptime format (C
   locale).

   Here's an example:

```newcontext
>>> import ssl
>>> import datetime as dt
>>> timestamp = ssl.cert_time_to_seconds("Jan  5 09:34:43 2018 GMT")
>>> timestamp  # doctest: +SKIP
1515144883
>>> print(dt.datetime.fromtimestamp(timestamp, dt.UTC))  # doctest: +SKIP
2018-01-05 09:34:43+00:00
```

   "notBefore" or "notAfter" dates must use GMT (`5280`).

   Changed in version 3.5
      Interpret the input time as a time in UTC as specified by 'GMT'
      timezone in the input string. Local timezone was used
      previously. Return an integer (no fractions of a second in the
      input format)

**`get_server_certificate(addr, ssl_version=PROTOCOL_TLS_CLIENT, \`**

                                     ca_certs=None[, timeout])

   Given the address `addr` of an SSL-protected server, as a (*hostname*,
   *port-number*) pair, fetches the server's certificate, and returns it as a
   PEM-encoded string.  If `ssl_version` is specified, uses that version of
   the SSL protocol to attempt to connect to the server.  If *ca_certs* is
   specified, it should be a file containing a list of root certificates, the
   same format as used for the *cafile* parameter in
   `SSLContext.load_verify_locations`.  The call will attempt to validate the
   server certificate against that set of root certificates, and will fail
   if the validation attempt fails or the certificate hostname does not match
   the server hostname.  A timeout can be specified with the
   `timeout` parameter.

   Changed in version 3.3
      This function is now IPv6-compatible.

   Changed in version 3.5
      The default *ssl_version* is changed from `PROTOCOL_SSLv3` to
      `PROTOCOL_TLS` for maximum compatibility with modern servers.

   Changed in version 3.10
      The *timeout* parameter was added.

   Changed in version 3.16
      The function now raises `SSLCertVerificationError` if *ca_certs* is
      specified but the certificate hostname does not match the server
      hostname.

**`DER_cert_to_PEM_cert(der_cert_bytes)`**

   Given a certificate as a DER-encoded blob of bytes, returns a PEM-encoded
   string version of the same certificate.

**`PEM_cert_to_DER_cert(pem_cert_string)`**

   Given a certificate as an ASCII PEM string, returns a DER-encoded sequence of
   bytes for that same certificate.

**`get_default_verify_paths()`**

   Returns a named tuple with paths to OpenSSL's default cafile and capath.
   The paths are the same as used by
   `SSLContext.set_default_verify_paths`. The return value is a
   `named tuple` `DefaultVerifyPaths`:

   * `cafile` - resolved path to cafile or `None` if the file doesn't exist,
   * `capath` - resolved path to capath or `None` if the directory doesn't exist,
   * `openssl_cafile_env` - OpenSSL's environment key that points to a cafile,
   * `openssl_cafile` - hard coded path to a cafile,
   * `openssl_capath_env` - OpenSSL's environment key that points to a capath,
   * `openssl_capath` - hard coded path to a capath directory

   New in version 3.4

**`enum_certificates(store_name)`**

   Retrieve certificates from Windows' system cert store. *store_name* may be
   one of `CA`, `ROOT` or `MY`. Windows may provide additional cert
   stores, too.

   The function returns a list of (cert_bytes, encoding_type, trust) tuples.
   The encoding_type specifies the encoding of cert_bytes. It is either
   `'x509_asn'` for X.509 ASN.1 data or `'pkcs_7_asn'` for
   PKCS#7 ASN.1 data. Trust specifies the purpose of the certificate as a set
   of OIDS or exactly `True` if the certificate is trustworthy for all
   purposes.

   Example:

```python
>>> ssl.enum_certificates("CA")
[(b'data...', 'x509_asn', {'1.3.6.1.5.5.7.3.1', '1.3.6.1.5.5.7.3.2'}),
 (b'data...', 'x509_asn', True)]
```

   New in version 3.4

**`enum_crls(store_name)`**

   Retrieve CRLs from Windows' system cert store. *store_name* may be
   one of `CA`, `ROOT` or `MY`. Windows may provide additional cert
   stores, too.

   The function returns a list of (cert_bytes, encoding_type) tuples.
   The encoding_type specifies the encoding of cert_bytes. It is either
   `'x509_asn'` for X.509 ASN.1 data or `'pkcs_7_asn'` for
   PKCS#7 ASN.1 data.

   New in version 3.4

### Constants

   All constants are now `enum.IntEnum` or `enum.IntFlag` collections.

   New in version 3.6

**`CERT_NONE`**

   Possible value for `SSLContext.verify_mode`.
   Except for `PROTOCOL_TLS_CLIENT`,
   it is the default mode.  With client-side sockets, just about any
   cert is accepted.  Validation errors, such as untrusted or expired cert,
   are ignored and do not abort the TLS/SSL handshake.

   In server mode, no certificate is requested from the client, so the client
   does not send any for client cert authentication.

   See the discussion of `ssl-security` below.

**`CERT_OPTIONAL`**

   Possible value for `SSLContext.verify_mode`.
   In client mode, `CERT_OPTIONAL`
   has the same meaning as `CERT_REQUIRED`. It is recommended to
   use `CERT_REQUIRED` for client-side sockets instead.

   In server mode, a client certificate request is sent to the client.  The
   client may either ignore the request or send a certificate in order
   perform TLS client cert authentication.  If the client chooses to send
   a certificate, it is verified.  Any verification error immediately aborts
   the TLS handshake.

   Use of this setting requires a valid set of CA certificates to
   be passed to `SSLContext.load_verify_locations`.

**`CERT_REQUIRED`**

   Possible value for `SSLContext.verify_mode`.
   In this mode, certificates are
   required from the other side of the socket connection; an `SSLError`
   will be raised if no certificate is provided, or if its validation fails.
   This mode is **not** sufficient to verify a certificate in client mode as
   it does not match hostnames.  `SSLContext.check_hostname` must be
   enabled as well to verify the authenticity of a cert.
   `PROTOCOL_TLS_CLIENT` uses `CERT_REQUIRED` and
   enables `SSLContext.check_hostname` by default.

   With server socket, this mode provides mandatory TLS client cert
   authentication.  A client certificate request is sent to the client and
   the client must provide a valid and trusted certificate.

   Use of this setting requires a valid set of CA certificates to
   be passed to `SSLContext.load_verify_locations`.

**`VerifyMode`**

   `enum.IntEnum` collection of CERT_* constants.

   New in version 3.6

**`VERIFY_DEFAULT`**

   Possible value for `SSLContext.verify_flags`. In this mode, certificate
   revocation lists (CRLs) are not checked. By default OpenSSL does neither
   require nor verify CRLs.

   New in version 3.4

**`VERIFY_CRL_CHECK_LEAF`**

   Possible value for `SSLContext.verify_flags`. In this mode, only the
   peer cert is checked but none of the intermediate CA certificates. The mode
   requires a valid CRL that is signed by the peer cert's issuer (its direct
   ancestor CA). If no proper CRL has been loaded with
   `SSLContext.load_verify_locations`, validation will fail.

   New in version 3.4

**`VERIFY_CRL_CHECK_CHAIN`**

   Possible value for `SSLContext.verify_flags`. In this mode, CRLs of
   all certificates in the peer cert chain are checked.

   New in version 3.4

**`VERIFY_X509_STRICT`**

   Possible value for `SSLContext.verify_flags` to disable workarounds
   for broken X.509 certificates.

   New in version 3.4

**`VERIFY_ALLOW_PROXY_CERTS`**

   Possible value for `SSLContext.verify_flags` to enables proxy
   certificate verification.

   New in version 3.10

**`VERIFY_X509_TRUSTED_FIRST`**

   Possible value for `SSLContext.verify_flags`. It instructs OpenSSL to
   prefer trusted certificates when building the trust chain to validate a
   certificate. This flag is enabled by default.

   New in version 3.4.4

**`VERIFY_X509_PARTIAL_CHAIN`**

   Possible value for `SSLContext.verify_flags`. It instructs OpenSSL to
   accept intermediate CAs in the trust store to be treated as trust-anchors,
   in the same way as the self-signed root CA certificates. This makes it
   possible to trust certificates issued by an intermediate CA without having
   to trust its ancestor root CA.

   New in version 3.10

**`VerifyFlags`**

   `enum.IntFlag` collection of VERIFY_* constants.

   New in version 3.6

**`PROTOCOL_TLS`**

   Selects the highest protocol version that both the client and server support.
   Despite the name, this option can select both "SSL" and "TLS" protocols.

   New in version 3.6

   Deprecated since version 3.10

      TLS clients and servers require different default settings for secure
      communication. The generic TLS protocol constant is deprecated in
      favor of `PROTOCOL_TLS_CLIENT` and `PROTOCOL_TLS_SERVER`.

**`PROTOCOL_TLS_CLIENT`**

   Auto-negotiate the highest protocol version that both the client and
   server support, and configure the context client-side connections. The
   protocol enables `CERT_REQUIRED` and
   `SSLContext.check_hostname` by default.

   New in version 3.6

**`PROTOCOL_TLS_SERVER`**

   Auto-negotiate the highest protocol version that both the client and
   server support, and configure the context server-side connections.

   New in version 3.6

**`PROTOCOL_SSLv23`**

   Alias for `PROTOCOL_TLS`.

   Deprecated since version 3.6

      Use `PROTOCOL_TLS` instead.

**`PROTOCOL_SSLv3`**

   Selects SSL version 3 as the channel encryption protocol.

   This protocol is not available if OpenSSL is compiled with the
   `no-ssl3` option.

   **Warning:**

      SSL version 3 is insecure.  Its use is highly discouraged.

   Deprecated since version 3.6

      OpenSSL has deprecated all version specific protocols. Use the default
      protocol `PROTOCOL_TLS_SERVER` or `PROTOCOL_TLS_CLIENT`
      with `SSLContext.minimum_version` and
      `SSLContext.maximum_version` instead.

**`PROTOCOL_TLSv1`**

   Selects TLS version 1.0 as the channel encryption protocol.

   Deprecated since version 3.6

      OpenSSL has deprecated all version specific protocols.

**`PROTOCOL_TLSv1_1`**

   Selects TLS version 1.1 as the channel encryption protocol.
   Available only with openssl version 1.0.1+.

   New in version 3.4

   Deprecated since version 3.6

      OpenSSL has deprecated all version specific protocols.

**`PROTOCOL_TLSv1_2`**

   Selects TLS version 1.2 as the channel encryption protocol.
   Available only with openssl version 1.0.1+.

   New in version 3.4

   Deprecated since version 3.6

      OpenSSL has deprecated all version specific protocols.

**`OP_ALL`**

   Enables workarounds for various bugs present in other SSL implementations.
   This option is set by default.  It does not necessarily set the same
   flags as OpenSSL's `SSL_OP_ALL` constant.

   New in version 3.2

**`OP_NO_SSLv2`**

   Prevents an SSLv2 connection.  This option is only applicable in
   conjunction with `PROTOCOL_TLS`.  It prevents the peers from
   choosing SSLv2 as the protocol version.

   New in version 3.2

   Deprecated since version 3.6

      SSLv2 is deprecated

**`OP_NO_SSLv3`**

   Prevents an SSLv3 connection.  This option is only applicable in
   conjunction with `PROTOCOL_TLS`.  It prevents the peers from
   choosing SSLv3 as the protocol version.

   New in version 3.2

   Deprecated since version 3.6

      SSLv3 is deprecated

**`OP_NO_TLSv1`**

   Prevents a TLSv1 connection.  This option is only applicable in
   conjunction with `PROTOCOL_TLS`.  It prevents the peers from
   choosing TLSv1 as the protocol version.

   New in version 3.2

   Deprecated since version 3.7
      The option is deprecated since OpenSSL 1.1.0, use the new
      `SSLContext.minimum_version` and
      `SSLContext.maximum_version` instead.

**`OP_NO_TLSv1_1`**

   Prevents a TLSv1.1 connection. This option is only applicable in conjunction
   with `PROTOCOL_TLS`. It prevents the peers from choosing TLSv1.1 as
   the protocol version. Available only with openssl version 1.0.1+.

   New in version 3.4

   Deprecated since version 3.7
      The option is deprecated since OpenSSL 1.1.0.

**`OP_NO_TLSv1_2`**

   Prevents a TLSv1.2 connection. This option is only applicable in conjunction
   with `PROTOCOL_TLS`. It prevents the peers from choosing TLSv1.2 as
   the protocol version. Available only with openssl version 1.0.1+.

   New in version 3.4

   Deprecated since version 3.7
      The option is deprecated since OpenSSL 1.1.0.

**`OP_NO_TLSv1_3`**

   Prevents a TLSv1.3 connection. This option is only applicable in conjunction
   with `PROTOCOL_TLS`. It prevents the peers from choosing TLSv1.3 as
   the protocol version. TLS 1.3 is available with OpenSSL 1.1.1 or later.
   When Python has been compiled against an older version of OpenSSL, the
   flag defaults to *0*.

   New in version 3.6.3

   Deprecated since version 3.7
      The option is deprecated since OpenSSL 1.1.0. It was added to 2.7.15 and
      3.6.3 for backwards compatibility with OpenSSL 1.0.2.

**`OP_NO_RENEGOTIATION`**

   Disable all renegotiation in TLSv1.2 and earlier. Do not send
   HelloRequest messages, and ignore renegotiation requests via ClientHello.

   This option is only available with OpenSSL 1.1.0h and later.

   New in version 3.7

**`OP_CIPHER_SERVER_PREFERENCE`**

   Use the server's cipher ordering preference, rather than the client's.
   This option has no effect on client sockets and SSLv2 server sockets.

   New in version 3.3

**`OP_SINGLE_DH_USE`**

   Prevents reuse of the same DH key for distinct SSL sessions.  This
   improves forward secrecy but requires more computational resources.
   This option only applies to server sockets.

   New in version 3.3

**`OP_SINGLE_ECDH_USE`**

   Prevents reuse of the same ECDH key for distinct SSL sessions.  This
   improves forward secrecy but requires more computational resources.
   This option only applies to server sockets.

   New in version 3.3

**`OP_ENABLE_MIDDLEBOX_COMPAT`**

   Send dummy Change Cipher Spec (CCS) messages in TLS 1.3 handshake to make
   a TLS 1.3 connection look more like a TLS 1.2 connection.

   This option is only available with OpenSSL 1.1.1 and later.

   New in version 3.8

**`OP_NO_COMPRESSION`**

   Disable compression on the SSL channel.  This is useful if the application
   protocol supports its own compression scheme.

   New in version 3.3

**`Options`**

   `enum.IntFlag` collection of OP_* constants.

**`OP_NO_TICKET`**

   Prevent client side from requesting a session ticket.

   New in version 3.6

**`OP_IGNORE_UNEXPECTED_EOF`**

   Ignore unexpected shutdown of TLS connections.

   This option is only available with OpenSSL 3.0.0 and later.

   New in version 3.10

**`OP_ENABLE_KTLS`**

   Enable the use of the kernel TLS. To benefit from the feature, OpenSSL must
   have been compiled with support for it, and the negotiated cipher suites and
   extensions must be supported by it (a list of supported ones may vary by
   platform and kernel version).

   Note that with enabled kernel TLS some cryptographic operations are
   performed by the kernel directly and not via any available OpenSSL
   Providers. This might be undesirable if, for example, the application
   requires all cryptographic operations to be performed by the FIPS provider.

   This option is only available with OpenSSL 3.0.0 and later.

   New in version 3.12

**`OP_LEGACY_SERVER_CONNECT`**

   Allow legacy insecure renegotiation between OpenSSL and unpatched servers
   only.

   New in version 3.12

**`OP_ECH_GREASE`**

   Include a GREASE ECH extension in ClientHello messages when ECH is not
   being attempted, so these connections resemble connections that use ECH.
   Clients must ignore any ECH retry configurations received in response to
   GREASE (see `9849`, section 6.2.1).

   Only available when `HAS_ECH` is `True`.

   New in version 3.16

**`OP_ECH_TRIALDECRYPT`**

   Attempt server-side ECH decryption with all available ECH keys, rather
   than only those with a matching configuration identifier.

   Only available when `HAS_ECH` is `True`.

   New in version 3.16

**`OP_ECH_IGNORE_CID`**

   Use a random ECH configuration identifier in client connections.

   Only available when `HAS_ECH` is `True`.

   New in version 3.16

**`OP_ECH_GREASE_RETRY_CONFIG`**

   Include GREASE entries in the ECH retry configurations sent by a server.

   Only available when `HAS_ECH` is `True`.

   New in version 3.16

**`HAS_ALPN`**

   Whether the OpenSSL library has built-in support for the *Application-Layer
   Protocol Negotiation* TLS extension as described in `7301`.

   New in version 3.5

**`HAS_NEVER_CHECK_COMMON_NAME`**

   Whether the OpenSSL library has built-in support not checking subject
   common name and `SSLContext.hostname_checks_common_name` is
   writeable.

   New in version 3.7

**`HAS_ECDH`**

   Whether the OpenSSL library has built-in support for the Elliptic Curve-based
   Diffie-Hellman key exchange.  This should be true unless the feature was
   explicitly disabled by the distributor.

   New in version 3.3

**`HAS_SNI`**

   Whether the OpenSSL library has built-in support for the *Server Name
   Indication* extension (as defined in `6066`).

   New in version 3.2

**`HAS_NPN`**

   Whether the OpenSSL library has built-in support for the *Next Protocol
   Negotiation* as described in the [Application Layer Protocol
   Negotiation](https://en.wikipedia.org/wiki/Application-Layer_Protocol_Negotiation).
   When true, you can use the `SSLContext.set_npn_protocols` method to advertise
   which protocols you want to support.

   New in version 3.3

**`HAS_SSLv2`**

   Whether the OpenSSL library has built-in support for the SSL 2.0 protocol.

   New in version 3.7

**`HAS_SSLv3`**

   Whether the OpenSSL library has built-in support for the SSL 3.0 protocol.

   New in version 3.7

**`HAS_TLSv1`**

   Whether the OpenSSL library has built-in support for the TLS 1.0 protocol.

   New in version 3.7

**`HAS_TLSv1_1`**

   Whether the OpenSSL library has built-in support for the TLS 1.1 protocol.

   New in version 3.7

**`HAS_TLSv1_2`**

   Whether the OpenSSL library has built-in support for the TLS 1.2 protocol.

   New in version 3.7

**`HAS_TLSv1_3`**

   Whether the OpenSSL library has built-in support for the TLS 1.3 protocol.

   New in version 3.7

**`HAS_PSK`**

   Whether the OpenSSL library has built-in support for TLS-PSK.

   New in version 3.13

**`HAS_PSK_TLS13`**

   Whether the OpenSSL library has built-in support for External PSKs in TLS
   1.3 as described in `9258`.

   New in version 3.15

**`HAS_PHA`**

   Whether the OpenSSL library has built-in support for TLS-PHA.

   New in version 3.14

**`HAS_ECH`**

   Whether the OpenSSL library has built-in support for Encrypted Client
   Hello (ECH). This requires OpenSSL 4.0 or later with ECH enabled.

   New in version 3.16

**`CHANNEL_BINDING_TYPES`**

   List of supported TLS channel binding types.  Strings in this list
   can be used as arguments to `SSLSocket.get_channel_binding`.

   New in version 3.3

**`OPENSSL_VERSION`**

   The version string of the OpenSSL library loaded by the interpreter:

```python
>>> ssl.OPENSSL_VERSION
'OpenSSL 1.0.2k  26 Jan 2017'
```

   New in version 3.2

**`OPENSSL_VERSION_INFO`**

   A named tuple of five integers representing version information about the
   OpenSSL library loaded by the interpreter:
   *major*, *minor*, *fix*, *patch* and *status*:

```python
>>> ssl.OPENSSL_VERSION_INFO
ssl.OPENSSL_VERSION_INFO(major=3, minor=0, fix=0, patch=13, status=0)
```

   New in version 3.2

   Changed in version 3.16
      It is now a named tuple.

**`OPENSSL_API_VERSION_INFO`**

   A named tuple containing the version of the OpenSSL library that was used
   for building the module, with the same fields as `OPENSSL_VERSION_INFO`.
   This may be different from the OpenSSL library actually used at runtime.

   New in version 3.16

**`OPENSSL_VERSION_NUMBER`**

   The raw version number of the OpenSSL library, as a single integer:

```python
>>> ssl.OPENSSL_VERSION_NUMBER
268443839
>>> hex(ssl.OPENSSL_VERSION_NUMBER)
'0x100020bf'
```

   New in version 3.2

**`ALERT_DESCRIPTION_HANDSHAKE_FAILURE`**

          ALERT_DESCRIPTION_INTERNAL_ERROR
          ALERT_DESCRIPTION_*

   Alert Descriptions from `5246` and others. The [IANA TLS Alert Registry](https://www.iana.org/assignments/tls-parameters/tls-parameters.xml#tls-parameters-6)
   contains this list and references to the RFCs where their meaning is defined.

   Used as the return value of the callback function in
   `SSLContext.set_servername_callback`.

   New in version 3.4

**`AlertDescription`**

   `enum.IntEnum` collection of ALERT_DESCRIPTION_* constants.

   New in version 3.6

**`ECHStatus`**

   `enum.IntEnum` collection of Encrypted Client Hello (ECH) statuses
   returned by `SSLSocket.get_ech_status`.

   Only available when `HAS_ECH` is `True`.

   New in version 3.16

**`ECHStatus.ECH_STATUS_SUCCESS`**

   ECH was accepted without a certificate verification error.

   New in version 3.16

**`ECHStatus.ECH_STATUS_FAILED`**

   An internal or protocol error occurred, or ECH was rejected without a retry
   configuration.

   New in version 3.16

**`ECHStatus.ECH_STATUS_FAILED_ECH`**

   ECH was rejected and the server supplied an authenticated retry
   configuration.

   New in version 3.16

**`ECHStatus.ECH_STATUS_BAD_NAME`**

   ECH was accepted, but verification of the peer's certificate failed.

   New in version 3.16

**`ECHStatus.ECH_STATUS_FAILED_ECH_BAD_NAME`**

   ECH was rejected and a retry configuration was received, but certificate
   verification for the outer server name failed. The retry configuration
   must not be used.

   New in version 3.16

**`ECHStatus.ECH_STATUS_NOT_TRIED`**

   ECH is configured but has not been attempted (such as before the
   handshake starts).

   New in version 3.16

**`ECHStatus.ECH_STATUS_NOT_CONFIGURED`**

   No ECH configuration is set for this connection.

   New in version 3.16

**`ECHStatus.ECH_STATUS_GREASE`**

   ECH GREASE is enabled or was used, but no retry configuration was received.

   New in version 3.16

**`ECHStatus.ECH_STATUS_GREASE_ECH`**

   The client sent a GREASE ECH extension and received a retry configuration.

   New in version 3.16

**`ECHStatus.ECH_STATUS_BACKEND`**

   The server received a ClientHello marked as an inner ClientHello, as used
   by a backend server in an ECH split deployment.

   New in version 3.16

**`ECHStatus.ECH_STATUS_BAD_CALL`**

   Invalid arguments were supplied to OpenSSL's ECH status API.

   New in version 3.16

**`Purpose.SERVER_AUTH`**

   Option for `create_default_context` and
   `SSLContext.load_default_certs`.  This value indicates that the
   context may be used to authenticate web servers (therefore, it will
   be used to create client-side sockets).

   New in version 3.4

**`Purpose.CLIENT_AUTH`**

   Option for `create_default_context` and
   `SSLContext.load_default_certs`.  This value indicates that the
   context may be used to authenticate web clients (therefore, it will
   be used to create server-side sockets).

   New in version 3.4

**`SSLErrorNumber`**

   `enum.IntEnum` collection of SSL_ERROR_* constants.

   New in version 3.6

**`TLSVersion`**

   `enum.IntEnum` collection of SSL and TLS versions for
   `SSLContext.maximum_version` and `SSLContext.minimum_version`.

   New in version 3.7

**`TLSVersion.MINIMUM_SUPPORTED`**

**`TLSVersion.MAXIMUM_SUPPORTED`**

   The minimum or maximum supported SSL or TLS version. These are magic
   constants. Their values don't reflect the lowest and highest available
   TLS/SSL versions.

**`TLSVersion.SSLv3`**

**`TLSVersion.TLSv1`**

**`TLSVersion.TLSv1_1`**

**`TLSVersion.TLSv1_2`**

**`TLSVersion.TLSv1_3`**

   SSL 3.0 to TLS 1.3.

   Deprecated since version 3.10

      All `TLSVersion` members except `TLSVersion.TLSv1_2` and
      `TLSVersion.TLSv1_3` are deprecated.

---
Source: Python documentation, https://docs.python.org/3/library/ssl.html. Licence: PSF License 2, examples 0BSD.
