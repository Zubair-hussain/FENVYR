# ssl --- TLS/SSL wrapper for socket objects: SSL contexts

New in version 3.2

An SSL context holds various data longer-lived than single SSL connections,
such as SSL configuration options, certificate(s) and private key(s).
It also manages a cache of SSL sessions for server-side sockets, in order
to speed up repeated connections from the same clients.

**`SSLContext(protocol=None)`**

   Create a new SSL context.  You may pass *protocol* which must be one
   of the `PROTOCOL_*` constants defined in this module.  The parameter
   specifies which version of the SSL protocol to use.  Typically, the
   server chooses a particular protocol version, and the client must adapt
   to the server's choice.  Most of the versions are not interoperable
   with the other versions.  If not specified, the default is
   `PROTOCOL_TLS`; it provides the most compatibility with other
   versions.

   Here's a table showing which versions in a client (down the side) can connect
   to which versions in a server (along the top):

      ========================  ============  ============  =============  =========  ===========  ===========
       *client* / **server**    **SSLv2**     **SSLv3**     **TLS** [3]_   **TLSv1**  **TLSv1.1**  **TLSv1.2**
      ------------------------  ------------  ------------  -------------  ---------  -----------  -----------
       *SSLv2*                    yes           no            no [1]_        no         no         no
       *SSLv3*                    no            yes           no [2]_        no         no         no
       *TLS* (*SSLv23*) [3]_      no [1]_       no [2]_       yes            yes        yes        yes
       *TLSv1*                    no            no            yes            yes        no         no
       *TLSv1.1*                  no            no            yes            no         yes        no
       *TLSv1.2*                  no            no            yes            no         no         yes
      ========================  ============  ============  =============  =========  ===========  ===========

   **See also:**
      `create_default_context` lets the `ssl` module choose
      security settings for a given purpose.

   Changed in version 3.6

      The context is created with secure default values. The options
      `OP_NO_COMPRESSION`, `OP_CIPHER_SERVER_PREFERENCE`,
      `OP_SINGLE_DH_USE`, `OP_SINGLE_ECDH_USE`,
      `OP_NO_SSLv2`,
      and `OP_NO_SSLv3` (except for `PROTOCOL_SSLv3`) are
      set by default. The initial cipher suite list contains only `HIGH`
      ciphers, no `NULL` ciphers and no `MD5` ciphers.

   Deprecated since version 3.10

      `SSLContext` without protocol argument is deprecated. The
      context class will either require `PROTOCOL_TLS_CLIENT` or
      `PROTOCOL_TLS_SERVER` protocol in the future.

   Changed in version 3.10

      The default cipher suites now include only secure AES and ChaCha20
      ciphers with forward secrecy and security level 2. RSA and DH keys with
      less than 2048 bits and ECC keys with less than 224 bits are prohibited.
      `PROTOCOL_TLS`, `PROTOCOL_TLS_CLIENT`, and
      `PROTOCOL_TLS_SERVER` use TLS 1.2 as minimum TLS version.

   **Note:**

      `SSLContext` only supports limited mutation once it has been used
      by a connection. Adding new certificates to the internal trust store is
      allowed, but changing ciphers, verification settings, or mTLS
      certificates may result in surprising behavior.

   **Note:**

      `SSLContext` is designed to be shared and used by multiple
      connections.
      Thus, it is thread-safe as long as it is not reconfigured after being
      used by a connection.

`SSLContext` objects have the following methods and attributes:

**`SSLContext.cert_store_stats()`**

   Get statistics about quantities of loaded X.509 certificates, count of
   X.509 certificates flagged as CA certificates and certificate revocation
   lists as dictionary.

   Example for a context with one CA cert and one other cert:

```python
>>> context.cert_store_stats()
{'crl': 0, 'x509_ca': 1, 'x509': 2}
```

   New in version 3.4

**`SSLContext.load_cert_chain(certfile, keyfile=None, password=None)`**

   Load a private key and the corresponding certificate.  The *certfile*
   string must be the path to a single file in PEM format containing the
   certificate as well as any number of CA certificates needed to establish
   the certificate's authenticity.  The *keyfile* string, if present, must
   point to a file containing the private key.  Otherwise the private
   key will be taken from *certfile* as well.  See the discussion of
   `ssl-certificates` for more information on how the certificate
   is stored in the *certfile*.

   The *password* argument may be a function to call to get the password for
   decrypting the private key.  It will only be called if the private key is
   encrypted and a password is necessary.  It will be called with no arguments,
   and it should return a string, bytes, or bytearray.  If the return value is
   a string it will be encoded as UTF-8 before using it to decrypt the key.
   Alternatively a string, bytes, or bytearray value may be supplied directly
   as the *password* argument.  It will be ignored if the private key is not
   encrypted and no password is needed.

   If the *password* argument is not specified and a password is required,
   OpenSSL's built-in password prompting mechanism will be used to
   interactively prompt the user for a password.

   An `SSLError` is raised if the private key doesn't
   match with the certificate.

   Changed in version 3.3
      New optional argument *password*.

**`SSLContext.load_default_certs(purpose=Purpose.SERVER_AUTH)`**

   Load a set of default "certification authority" (CA) certificates from
   default locations. On Windows it loads CA certs from the `CA` and
   `ROOT` system stores. On all systems it calls
   `SSLContext.set_default_verify_paths`. In the future the method may
   load CA certificates from other locations, too.

   The *purpose* flag specifies what kind of CA certificates are loaded. The
   default settings `Purpose.SERVER_AUTH` loads certificates, that are
   flagged and trusted for TLS web server authentication (client side
   sockets). `Purpose.CLIENT_AUTH` loads CA certificates for client
   certificate verification on the server side.

   New in version 3.4

**`SSLContext.load_ech_keys(keyfile, password=None, *, for_retry=True)`**

   Load a server's Encrypted Client Hello (ECH) private key and configuration.
   The *keyfile* must be the path to a PEM file containing a private key
   followed by its matching ECHConfigList.

   The *password* argument is used to decrypt encrypted private keys. It accepts
   a string, bytes, bytearray, or a callable returning one of those types, as in
   `load_cert_chain`.

   Each call adds keys and configurations to those already loaded into the
   context. If *for_retry* is true, the new configurations are included in
   ECH retry configurations sent to clients.

   Raises `SSLError` if the context uses `PROTOCOL_TLS_CLIENT`.

   Only available when `HAS_ECH` is `True`.

   New in version 3.16

**`SSLContext.load_verify_locations(cafile=None, capath=None, cadata=None)`**

   Load a set of "certification authority" (CA) certificates used to validate
   other peers' certificates when `verify_mode` is other than
   `CERT_NONE`.  At least one of *cafile* or *capath* must be specified.

   This method can also load certification revocation lists (CRLs) in PEM or
   DER format. In order to make use of CRLs, `SSLContext.verify_flags`
   must be configured properly.

   The *cafile* string, if present, is the path to a file of concatenated
   CA certificates in PEM format. See the discussion of
   `ssl-certificates` for more information about how to arrange the
   certificates in this file.

   The *capath* string, if present, is
   the path to a directory containing several CA certificates in PEM format,
   following an [OpenSSL specific layout](https://docs.openssl.org/master/man3/SSL_CTX_load_verify_locations/).

   The *cadata* object, if present, is either an ASCII string of one or more
   PEM-encoded certificates or a `bytes-like object` of DER-encoded
   certificates. Like with *capath* extra lines around PEM-encoded
   certificates are ignored but at least one certificate must be present.

   Changed in version 3.4
      New optional argument *cadata*

**`SSLContext.get_ca_certs(binary_form=False)`**

   Get a list of loaded "certification authority" (CA) certificates. If the
   `binary_form` parameter is `False` each list
   entry is a dict like the output of `SSLSocket.getpeercert`. Otherwise
   the method returns a list of DER-encoded certificates. The returned list
   does not contain certificates from *capath* unless a certificate was
   requested and loaded by a SSL connection.

   **Note:**
      Certificates in a capath directory aren't loaded unless they have
      been used at least once.

   New in version 3.4

**`SSLContext.get_ciphers()`**

   Get a list of enabled ciphers. The list is in order of cipher priority.
   See `SSLContext.set_ciphers`.

   Example:

```python
>>> ctx = ssl.SSLContext(ssl.PROTOCOL_SSLv23)
>>> ctx.set_ciphers('ECDHE+AESGCM:!ECDSA')
>>> ctx.get_ciphers()
[{'aead': True,
  'alg_bits': 256,
  'auth': 'auth-rsa',
  'description': 'ECDHE-RSA-AES256-GCM-SHA384 TLSv1.2 Kx=ECDH     Au=RSA  '
                 'Enc=AESGCM(256) Mac=AEAD',
  'digest': None,
  'id': 50380848,
  'kea': 'kx-ecdhe',
  'name': 'ECDHE-RSA-AES256-GCM-SHA384',
  'protocol': 'TLSv1.2',
  'strength_bits': 256,
  'symmetric': 'aes-256-gcm'},
 {'aead': True,
  'alg_bits': 128,
  'auth': 'auth-rsa',
  'description': 'ECDHE-RSA-AES128-GCM-SHA256 TLSv1.2 Kx=ECDH     Au=RSA  '
                 'Enc=AESGCM(128) Mac=AEAD',
  'digest': None,
  'id': 50380847,
  'kea': 'kx-ecdhe',
  'name': 'ECDHE-RSA-AES128-GCM-SHA256',
  'protocol': 'TLSv1.2',
  'strength_bits': 128,
  'symmetric': 'aes-128-gcm'}]
```

   New in version 3.6

**`SSLContext.get_groups(*, include_aliases=False)`**

   Get a list of groups implemented for key agreement, taking into
   account the current TLS `SSLContext.minimum_version` and
   `SSLContext.maximum_version` values.  For example:

```python
>>> ctx = ssl.create_default_context()
>>> ctx.minimum_version = ssl.TLSVersion.TLSv1_3
>>> ctx.maximum_version = ssl.TLSVersion.TLSv1_3
>>> ctx.get_groups()  # doctest: +SKIP
['secp256r1', 'secp384r1', 'secp521r1', 'x25519', 'x448', ...]
```

   By default, this method returns only the preferred IANA names for the
   available groups. However, if the `include_aliases` parameter is set to
   `True` this method will also return any associated aliases such as
   the ECDH curve names supported in older versions of OpenSSL.

   New in version 3.15

**`SSLContext.set_default_verify_paths()`**

   Load a set of default "certification authority" (CA) certificates from
   a filesystem path defined when building the OpenSSL library.  Unfortunately,
   there's no easy way to know whether this method succeeds: no error is
   returned if no certificates are to be found.  When the OpenSSL library is
   provided as part of the operating system, though, it is likely to be
   configured properly.

**`SSLContext.set_ciphers(ciphers, /)`**

   Set the allowed ciphers for sockets created with this context when
   connecting using TLS 1.2 and earlier.  The *ciphers* argument should
   be a string in the [OpenSSL cipher list format](https://docs.openssl.org/master/man1/openssl-ciphers/#cipher-list-format).
   To set allowed TLS 1.3 ciphers, use `SSLContext.set_ciphersuites`.

   If no cipher can be selected (because compile-time options or other
   configuration forbids use of all the specified ciphers), an
   `SSLError` will be raised.

   **Note:**
      When connected, the `SSLSocket.cipher` method of SSL sockets will
      return details about the negotiated cipher.

**`SSLContext.set_ciphersuites(ciphersuites, /)`**

   Set the allowed ciphers for sockets created with this context when
   connecting using TLS 1.3.  The *ciphersuites* argument should be a
   colon-separate string of TLS 1.3 cipher names.  If no cipher can be
   selected (because compile-time options or other configuration forbids
   use of all the specified ciphers), an `SSLError` will be raised.

   **Note:**
      When connected, the `SSLSocket.cipher` method of SSL sockets will
      return details about the negotiated cipher.

   New in version 3.15

**`SSLContext.set_groups(groups, /)`**

   Set the groups allowed for key agreement for sockets created with this
   context.  It should be a string in the [OpenSSL group list format](https://docs.openssl.org/master/man3/SSL_CTX_set1_groups_list/).

   **Note:**

      When connected, the `SSLSocket.group` method of SSL sockets will
      return the group used for key agreement on that connection.

   New in version 3.15

**`SSLContext.set_client_sigalgs(sigalgs, /)`**

   Set the signature algorithms allowed for certificate-based client
   authentication. It should be a string in the [OpenSSL client sigalgs
   list format](https://docs.openssl.org/master/man3/SSL_CTX_set1_client_sigalgs_list/).

   **Note:**

      When connected, the `SSLSocket.client_sigalg` method of SSL
      sockets will return the signature algorithm used for performing
      certificate-based client authentication on that connection.

   New in version 3.15

**`SSLContext.set_server_sigalgs(sigalgs, /)`**

   Set the signature algorithms allowed for the server to complete the TLS
   handshake. It should be a string in the [OpenSSL sigalgs list format](https://docs.openssl.org/master/man3/SSL_CTX_set1_sigalgs_list/).

   **Note:**

      When connected, the `SSLSocket.server_sigalg` method of SSL
      sockets will return the signature algorithm used by the server to
      complete the TLS handshake on that connection.

   New in version 3.15

**`SSLContext.set_alpn_protocols(alpn_protocols)`**

   Specify which protocols the socket should advertise during the SSL/TLS
   handshake. It should be a list of ASCII strings, like ``['http/1.1',
   'spdy/2']``, ordered by preference. The selection of a protocol will happen
   during the handshake, and will play out according to `7301`. After a
   successful handshake, the `SSLSocket.selected_alpn_protocol` method will
   return the agreed-upon protocol.

   This method will raise `NotImplementedError` if `HAS_ALPN` is
   `False`.

   New in version 3.5

**`SSLContext.set_ech_config(ech_config)`**

   Sets an Encrypted Client Hello (ECH) configuration, which may be discovered from
   an HTTPS resource record in DNS or from
   `SSLECHRejectedError.retry_config` after ECH rejection.

   The configuration applies to every connection made from the context, and a
   server that cannot decrypt it rejects the connection with
   `SSLECHRejectedError`. Because ECH configurations are published per
   host, a context with a configuration should only be used for connections to
   the hosts that publish it. To use a configuration for a single connection,
   pass it as the *ech_config* argument of `wrap_socket` or
   `wrap_bio` instead.

   Raises `SSLError` if the input is invalid or contains no usable
   configuration.

   The *ech_config* parameter should be a `bytes-like object` containing
   an ECHConfigList in binary or Base64 encoding.

   **Note:**

      OpenSSL 4.0 can reject the entire list with `SSLError` if one entry
      is unusable. It also rejects binary lists whose first entry
      uses an unsupported ECH version, although unknown versions after a
      supported entry are skipped.
      These limitations prevent falling back to usable configurations as
      described in `9849`.

   Raises `SSLError` if the context uses `PROTOCOL_TLS_SERVER`.

   Only available when `HAS_ECH` is `True`.

   New in version 3.16

**`SSLContext.set_npn_protocols(npn_protocols)`**

   Specify which protocols the socket should advertise during the SSL/TLS
   handshake. It should be a list of strings, like `['http/1.1', 'spdy/2']`,
   ordered by preference. The selection of a protocol will happen during the
   handshake, and will play out according to the [Application Layer Protocol Negotiation](https://en.wikipedia.org/wiki/Application-Layer_Protocol_Negotiation). After a
   successful handshake, the `SSLSocket.selected_npn_protocol` method will
   return the agreed-upon protocol.

   This method will raise `NotImplementedError` if `HAS_NPN` is
   `False`.

   New in version 3.3

   Deprecated since version 3.10

      NPN has been superseded by ALPN

**`SSLContext.set_outer_alpn_protocols(alpn_protocols)`**

   Specify which protocols the socket should advertise during the TLS
   handshake in the outer ClientHello when ECH is used. The *alpn_protocols*
   argument accepts the same values as for
   `SSLContext.set_alpn_protocols`.

   **Note:**

      OpenSSL 4.0 validates the server's ALPN selection against the inner
      protocol list even when ECH is rejected. If the server selects an outer
      protocol absent from the inner list, the handshake fails with a `SSLError`.
      To support ECH rejection and retry on affected versions, choose outer
      protocols that also appear in the inner list.

   Only available when `HAS_ECH` is `True`.

   New in version 3.16

**`SSLContext.sni_callback`**

   Register a callback function that will be called after the TLS Client Hello
   handshake message has been received by the SSL/TLS server when the TLS client
   specifies a server name indication. The server name indication mechanism
   is specified in `6066` section 3 - Server Name Indication.

   Only one callback can be set per `SSLContext`.  If *sni_callback*
   is set to `None` then the callback is disabled. Calling this function a
   subsequent time will disable the previously registered callback.

   The callback function will be called with three
   arguments; the first being the `ssl.SSLSocket`, the second is a string
   that represents the server name that the client is intending to communicate
   (or `None` if the TLS Client Hello does not contain a server name)
   and the third argument is the original `SSLContext`. The server name
   argument is text. For internationalized domain name, the server
   name is an IDN A-label (`"xn--pythn-mua.org"`).

   A typical use of this callback is to change the `ssl.SSLSocket`'s
   `SSLSocket.context` attribute to a new object of type
   `SSLContext` representing a certificate chain that matches the server
   name.

   If the callback assigns a new context to `SSLSocket.context`, any
   further ClientHello message on the same connection (for example after a
   TLS 1.3 HelloRetryRequest) is dispatched to the new context's
   *sni_callback*, if it has one; the original callback is not called again
   for that connection.

   Due to the early negotiation phase of the TLS connection, only limited
   methods and attributes are usable like
   `SSLSocket.selected_alpn_protocol` and `SSLSocket.context`.
   The `SSLSocket.getpeercert`, `SSLSocket.get_verified_chain`,
   `SSLSocket.get_unverified_chain` `SSLSocket.cipher`
   and `SSLSocket.compression` methods require that
   the TLS connection has progressed beyond the TLS Client Hello and therefore
   will not return meaningful values nor can they be called safely.

   The *sni_callback* function must return `None` to allow the
   TLS negotiation to continue.  If a TLS failure is required, a constant
   `ALERT_DESCRIPTION_*` can be
   returned.  Other return values will result in a TLS fatal error with
   `ALERT_DESCRIPTION_INTERNAL_ERROR`.

   If an exception is raised from the *sni_callback* function the TLS
   connection will terminate with a fatal TLS alert message
   `ALERT_DESCRIPTION_HANDSHAKE_FAILURE`.

   This method will raise `NotImplementedError` if the OpenSSL library
   had OPENSSL_NO_TLSEXT defined when it was built.

   New in version 3.7

   Changed in version 3.16
      After the callback assigns a new `SSLSocket.context`, later
      ClientHello messages on the connection are dispatched to the new
      context's *sni_callback*.

**`SSLContext.set_servername_callback(server_name_callback)`**

   This is a legacy API retained for backwards compatibility. When possible,
   you should use `sni_callback` instead. The given *server_name_callback*
   is similar to *sni_callback*, except that when the server hostname is an
   IDN-encoded internationalized domain name, the *server_name_callback*
   receives a decoded U-label (`"pythön.org"`).

   If there is a decoding error on the server name, the TLS connection will
   terminate with an `ALERT_DESCRIPTION_INTERNAL_ERROR` fatal TLS
   alert message to the client.

   New in version 3.4

**`SSLContext.load_dh_params(dhfile, /)`**

   Load the key generation parameters for Diffie-Hellman (DH) key exchange.
   Using DH key exchange improves forward secrecy at the expense of
   computational resources (both on the server and on the client).
   The *dhfile* parameter should be the path to a file containing DH
   parameters in PEM format.

   This setting doesn't apply to client sockets.  You can also use the
   `OP_SINGLE_DH_USE` option to further improve security.

   New in version 3.3

**`SSLContext.set_ecdh_curve(curve_name, /)`**

   Set the curve name for Elliptic Curve-based Diffie-Hellman (ECDH) key
   exchange.  ECDH is significantly faster than regular DH while arguably
   as secure.  The *curve_name* parameter should be a string describing
   a well-known elliptic curve, for example `prime256v1` for a widely
   supported curve.

   This setting doesn't apply to client sockets.  You can also use the
   `OP_SINGLE_ECDH_USE` option to further improve security.

   This method is not available if `HAS_ECDH` is `False`.

   New in version 3.3

   **See also:**
      [SSL/TLS & Perfect Forward Secrecy](https://vincent.bernat.ch/en/blog/2011-ssl-perfect-forward-secrecy)
         Vincent Bernat.

**`SSLContext.wrap_socket(sock, server_side=False, \`**

      do_handshake_on_connect=True, suppress_ragged_eofs=True, \
      server_hostname=None, session=None, ech_config=None)

   Wrap an existing Python socket *sock* and return an instance of
   `SSLContext.sslsocket_class` (default `SSLSocket`). The
   returned SSL socket is tied to the context, its settings and certificates.
   *sock* must be a `socket.SOCK_STREAM` socket; other
   socket types are unsupported.

   The parameter `server_side` is a boolean which identifies whether
   server-side or client-side behavior is desired from this socket.

   For client-side sockets, if *sock* is not yet connected, the underlying
   SSL object is created when `socket.socket.connect` is called.
   For server-side sockets, if the socket has no remote peer, it is assumed
   to be a listening socket, and the server-side SSL wrapping is
   automatically performed on client connections accepted via the
   `socket.socket.accept` method. The method may raise `SSLError`.

   On client connections, the optional parameter *server_hostname* specifies
   the hostname of the service which we are connecting to.  This allows a
   single server to host multiple SSL-based services with distinct certificates,
   quite similarly to HTTP virtual hosts. Specifying *server_hostname* will
   raise a `ValueError` if *server_side* is true.

   The parameter `do_handshake_on_connect` specifies whether to do the SSL
   handshake automatically after doing a `socket.connect`, or whether the
   application program will call it explicitly, by invoking the
   `SSLSocket.do_handshake` method.  Calling
   `SSLSocket.do_handshake` explicitly gives the program control over the
   blocking behavior of the socket I/O involved in the handshake.

   The parameter `suppress_ragged_eofs` specifies how the
   `SSLSocket.recv` method should signal unexpected EOF from the other end
   of the connection.  If specified as `True` (the default), it returns a
   normal EOF (an empty bytes object) in response to unexpected EOF errors
   raised from the underlying socket; if `False`, it will raise the
   exceptions back to the caller.

   *session*, see `SSLSocket.session`.

   *ech_config*, see `SSLSocket.set_ech_config`. Specifying
   *ech_config* will raise a `ValueError` if *server_side* is true, and
   a `NotImplementedError` if `HAS_ECH` is `False`.

   To wrap an `SSLSocket` in another `SSLSocket`, use
   `SSLContext.wrap_bio`.

   Changed in version 3.5
      Always allow a server_hostname to be passed, even if OpenSSL does not
      have SNI.

   Changed in version 3.6
      *session* argument was added.

   Changed in version 3.7
      The method returns an instance of `SSLContext.sslsocket_class`
      instead of hard-coded `SSLSocket`.

   Changed in version 3.16
      *ech_config* argument was added.

**`SSLContext.sslsocket_class`**

   The return type of `SSLContext.wrap_socket`, defaults to
   `SSLSocket`. The attribute can be assigned to on instances of
   `SSLContext` in order to return a custom subclass of
   `SSLSocket`.

   New in version 3.7

**`SSLContext.wrap_bio(incoming, outgoing, server_side=False, \`**

                                server_hostname=None, session=None, \
                                ech_config=None)

   Wrap the BIO objects *incoming* and *outgoing* and return an instance of
   `SSLContext.sslobject_class` (default `SSLObject`). The SSL
   routines will read input data from the incoming BIO and write data to the
   outgoing BIO.

   The *server_side*, *server_hostname*, *session* and *ech_config*
   parameters have the same meaning as in `SSLContext.wrap_socket`,
   and are validated in the same way: in particular a `ValueError` is raised when
   `SSLContext.check_hostname` is enabled but no *server_hostname* is
   given, since there would be no name to match the peer's certificate
   against.

   Changed in version 3.6
      *session* argument was added.

   Changed in version 3.7
      The method returns an instance of `SSLContext.sslobject_class`
      instead of hard-coded `SSLObject`.

   Changed in version 3.16
      The *server_side*, *server_hostname* and *session* parameters are now
      validated as `SSLContext.wrap_socket` validates them. Previously
      a context with `SSLContext.check_hostname` enabled and no
      *server_hostname* was accepted, and verified the certificate chain but
      never the peer's identity.

   Changed in version 3.16
      *ech_config* argument was added.

**`SSLContext.sslobject_class`**

   The return type of `SSLContext.wrap_bio`, defaults to
   `SSLObject`. The attribute can be overridden on instance of class
   in order to return a custom subclass of `SSLObject`.

   New in version 3.7

**`SSLContext.session_stats()`**

   Get statistics about the SSL sessions created or managed by this context.
   A dictionary is returned which maps the names of each [piece of information](https://docs.openssl.org/1.1.1/man3/SSL_CTX_sess_number/) to their
   numeric values.  For example, here is the total number of hits and misses
   in the session cache since the context was created:

```python
>>> stats = context.session_stats()
>>> stats['hits'], stats['misses']
(0, 0)
```

**`SSLContext.check_hostname`**

   Whether to match the peer cert's hostname in
   `SSLSocket.do_handshake`. The context's
   `SSLContext.verify_mode` must be set to `CERT_OPTIONAL` or
   `CERT_REQUIRED`, and you must pass *server_hostname* to
   `SSLContext.wrap_socket` in order to match the hostname.  Enabling
   hostname checking automatically sets `SSLContext.verify_mode` from
   `CERT_NONE` to `CERT_REQUIRED`.  It cannot be set back to
   `CERT_NONE` as long as hostname checking is enabled. The
   `PROTOCOL_TLS_CLIENT` protocol enables hostname checking by default.
   With other protocols, hostname checking must be enabled explicitly.

   Example:

```python
import socket, ssl

context = ssl.SSLContext(ssl.PROTOCOL_TLSv1_2)
context.verify_mode = ssl.CERT_REQUIRED
context.check_hostname = True
context.load_default_certs()

s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
ssl_sock = context.wrap_socket(s, server_hostname='www.verisign.com')
ssl_sock.connect(('www.verisign.com', 443))
```

   New in version 3.4

   Changed in version 3.7

      `SSLContext.verify_mode` is now automatically changed
      to `CERT_REQUIRED`  when hostname checking is enabled and
      `SSLContext.verify_mode` is `CERT_NONE`. Previously
      the same operation would have failed with a `ValueError`.

**`SSLContext.keylog_filename`**

   Write TLS keys to a keylog file, whenever key material is generated or
   received. The keylog file is designed for debugging purposes only. The
   file format is specified by NSS and used by many traffic analyzers such
   as Wireshark. The log file is opened in append-only mode. Writes are
   synchronized between threads, but not between processes.

   New in version 3.8

**`SSLContext.maximum_version`**

   A `TLSVersion` enum member representing the highest supported
   TLS version. The value defaults to `TLSVersion.MAXIMUM_SUPPORTED`.
   The attribute is read-only for protocols other than `PROTOCOL_TLS`,
   `PROTOCOL_TLS_CLIENT`, and `PROTOCOL_TLS_SERVER`.

   The attributes `SSLContext.maximum_version`,
   `SSLContext.minimum_version` and
   `SSLContext.options` all affect the supported SSL
   and TLS versions of the context. The implementation does not prevent
   invalid combinations. For example a context with
   `OP_NO_TLSv1_2` in `SSLContext.options` and
   `SSLContext.maximum_version` set to `TLSVersion.TLSv1_2`
   will not be able to establish a TLS 1.2 connection.

   New in version 3.7

**`SSLContext.minimum_version`**

   Like `SSLContext.maximum_version` except it is the lowest
   supported version or `TLSVersion.MINIMUM_SUPPORTED`.

   New in version 3.7

**`SSLContext.num_tickets`**

   Control the number of TLS 1.3 session tickets of a
   `PROTOCOL_TLS_SERVER` context. The setting has no impact on TLS
   1.0 to 1.2 connections.

   New in version 3.8

**`SSLContext.options`**

   An integer representing the set of SSL options enabled on this context.
   The default value is `OP_ALL`, but you can specify other options
   such as `OP_NO_SSLv2` by ORing them together.

   Changed in version 3.6
      `SSLContext.options` returns `Options` flags:

         >>> ssl.create_default_context().options  # doctest: +SKIP
         <Options.OP_ALLOP_NO_SSLv3OP_NO_SSLv2|OP_NO_COMPRESSION: 2197947391>

   Deprecated since version 3.7

      All `OP_NO_SSL*` and `OP_NO_TLS*` options have been deprecated since
      Python 3.7. Use `SSLContext.minimum_version` and
      `SSLContext.maximum_version` instead.

**`SSLContext.post_handshake_auth`**

   Enable TLS 1.3 post-handshake client authentication. Post-handshake auth
   is disabled by default and a server can only request a TLS client
   certificate during the initial handshake. When enabled, a server may
   request a TLS client certificate at any time after the handshake.

   When enabled on client-side sockets, the client signals the server that
   it supports post-handshake authentication.

   When enabled on server-side sockets, `SSLContext.verify_mode` must
   be set to `CERT_OPTIONAL` or `CERT_REQUIRED`, too. The
   actual client cert exchange is delayed until
   `SSLSocket.verify_client_post_handshake` is called and some I/O is
   performed.

   New in version 3.8

**`SSLContext.protocol`**

   The protocol version chosen when constructing the context.  This attribute
   is read-only.

**`SSLContext.hostname_checks_common_name`**

   Whether `SSLContext.check_hostname` falls back to verify the cert's
   subject common name in the absence of a subject alternative name
   extension (default: true).

   New in version 3.7

   Changed in version 3.10

      The flag had no effect with OpenSSL before version 1.1.1l. Python 3.8.9,
      3.9.3, and 3.10 include workarounds for previous versions.

**`SSLContext.security_level`**

   An integer representing the [security level](https://docs.openssl.org/master/man3/SSL_CTX_get_security_level/)
   for the context. This attribute is read-only.

   New in version 3.10

**`SSLContext.verify_flags`**

   The flags for certificate verification operations. You can set flags like
   `VERIFY_CRL_CHECK_LEAF` by ORing them together. By default OpenSSL
   does neither require nor verify certificate revocation lists (CRLs).

   New in version 3.4

   Changed in version 3.6
      `SSLContext.verify_flags` returns `VerifyFlags` flags:

         >>> ssl.create_default_context().verify_flags  # doctest: +SKIP
         <VerifyFlags.VERIFY_X509_TRUSTED_FIRST: 32768>

**`SSLContext.verify_mode`**

   Whether to try to verify other peers' certificates and how to behave
   if verification fails.  This attribute must be one of
   `CERT_NONE`, `CERT_OPTIONAL` or `CERT_REQUIRED`.

   Changed in version 3.6
      `SSLContext.verify_mode` returns `VerifyMode` enum:

         >>> ssl.create_default_context().verify_mode  # doctest: +SKIP
         <VerifyMode.CERT_REQUIRED: 2>

**`SSLContext.set_psk_client_callback(callback)`**

   Enables TLS-PSK (pre-shared key) authentication on a client-side connection.

   In general, certificate based authentication should be preferred over this method.

   The parameter `callback` is a callable object with the signature:
   `def callback(hint: str | None) -> tuple[str | None, bytes]`.
   The `hint` parameter is an optional identity hint sent by the server.
   The return value is a tuple in the form (client-identity, psk).
   Client-identity is an optional string which may be used by the server to
   select a corresponding PSK for the client. The string must be less than or
   equal to `256` octets when UTF-8 encoded. PSK is a
   `bytes-like object` representing the pre-shared key. With TLS 1.2
   and earlier, return a zero length PSK to reject the connection.

   Setting `callback` to `None` removes any existing callback.

   **Note:**
      When using TLS 1.3:

      - the `hint` parameter is always `None`.
      - client-identity must be a non-empty string.
      - the PSK is only offered to the server, which may decline it and
        authenticate with a certificate instead.  That certificate is checked
        according to `SSLContext.verify_mode`, so a client relying on
        the PSK to authenticate the server should not set it to
        `CERT_NONE`, or should check `SSLSocket.session_reused`,
        which is true if the PSK was used.  A PSK handshake does not need any
        CA certificates to be loaded when using `CERT_REQUIRED`.
      - a zero length PSK does not reject the connection, it only means that
        no PSK is offered.  An exception raised by the callback has the same
        effect.
      - the PSK is used with the SHA-256 handshake digest, so a server can
        only accept it with a cipher suite that uses SHA-256.

   Example usage:

```python
context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
context.check_hostname = False
context.maximum_version = ssl.TLSVersion.TLSv1_2
context.set_ciphers('PSK')

# A simple lambda:
psk = bytes.fromhex('c0ffee')
context.set_psk_client_callback(lambda hint: (None, psk))

# A table using the hint from the server:
psk_table = { 'ServerId_1': bytes.fromhex('c0ffee'),
              'ServerId_2': bytes.fromhex('facade')
}
def callback(hint):
    return 'ClientId_1', psk_table.get(hint, b'')
context.set_psk_client_callback(callback)
```

   This method will raise `NotImplementedError` if `HAS_PSK` is
   `False`.

   New in version 3.13

**`SSLContext.set_psk_server_callback(callback, identity_hint=None)`**

   Enables TLS-PSK (pre-shared key) authentication on a server-side connection.

   In general, certificate based authentication should be preferred over this method.

   The parameter `callback` is a callable object with the signature:
   `def callback(identity: str | None) -> bytes`.
   The `identity` parameter is an optional identity sent by the client which can
   be used to select a corresponding PSK.
   The return value is a `bytes-like object` representing the pre-shared key.
   With TLS 1.2 and earlier, return a zero length PSK to reject the connection.

   Setting `callback` to `None` removes any existing callback.

   The parameter `identity_hint` is an optional identity hint string sent to
   the client. The string must be less than or equal to `256` octets when
   UTF-8 encoded.

   **Note:**
      When using TLS 1.3:

      - the `identity_hint` parameter is not sent to the client.
      - a zero length PSK, or an exception raised by the callback, only
        declines the client's PSK.  If a certificate was loaded with
        `SSLContext.load_cert_chain`, the handshake continues with
        certificate authentication instead of failing, so a server relying on
        the PSK to authenticate clients should not load one, or should check
        `SSLSocket.session_reused`, which is true if the PSK was used.
      - the PSK can only be accepted with a cipher suite that uses SHA-256.
        When a certificate is loaded, OpenSSL's default TLS 1.3 cipher suite
        order selects a SHA-384 suite instead, so the PSK is declined even if
        it matches.

   Example usage:

```python
context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
context.maximum_version = ssl.TLSVersion.TLSv1_2
context.set_ciphers('PSK')

# A simple lambda:
psk = bytes.fromhex('c0ffee')
context.set_psk_server_callback(lambda identity: psk)

# A table using the identity of the client:
psk_table = { 'ClientId_1': bytes.fromhex('c0ffee'),
              'ClientId_2': bytes.fromhex('facade')
}
def callback(identity):
    return psk_table.get(identity, b'')
context.set_psk_server_callback(callback, 'ServerId_1')
```

   This method will raise `NotImplementedError` if `HAS_PSK` is
   `False`.

   New in version 3.13

---
Source: Python documentation, https://docs.python.org/3/library/ssl.html. Licence: PSF License 2, examples 0BSD.
