# DTLS: MTU considerations

Since libuv does not currently support path MTU discovery, the DTLS module
uses a conservative default MTU of 1200 bytes. This value works across
virtually all network paths but may be suboptimal for local networks.

This bounds the UDP payload, not the application payload: a record carries
somewhat less once its header and MAC are accounted for. It is fixed when the
endpoint is created and cannot be changed afterwards. It does not bound
[`session.send()`][], which is limited by the DTLS record size instead.

The MTU can be configured via the `mtu` option:

```mjs
// For a local network where you know the path MTU
const endpoint = listen(callback, {
  // ...
  mtu: 1400,
});
```

The minimum allowed MTU is 256 bytes. The maximum is 65535.

[Denial of service]: #denial-of-service
[Handshake timeout]: #handshake-timeout
[Known issues]: #known-issues
[PSK hash]: #psk-hash
[Permission Model]: permissions.md#permission-model
[Pre-shared keys]: #pre-shared-keys
[Protocol versions]: #protocol-versions
[RFC 5705]: https://www.rfc-editor.org/rfc/rfc5705
[RFC 6347]: https://www.rfc-editor.org/rfc/rfc6347
[RFC 7301]: https://www.rfc-editor.org/rfc/rfc7301
[RFC 8446]: https://www.rfc-editor.org/rfc/rfc8446
[RFC 8996]: https://www.rfc-editor.org/rfc/rfc8996
[RFC 9146]: https://www.rfc-editor.org/rfc/rfc9146
[RFC 9147]: https://www.rfc-editor.org/rfc/rfc9147
[Server Name Indication]: #server-name-indication
[Session failures]: #session-failures
[Session resumption]: #session-resumption
[`--unhandled-rejections`]: cli.md#--unhandled-rejectionsmode
[`DTLSEndpoint`]: #class-dtlsendpoint
[`DTLSSecureContext`]: #class-dtlssecurecontext
[`ERR_INVALID_ARG_VALUE`]: errors.md#err_invalid_arg_value
[`X509Certificate`]: crypto.md#class-x509certificate
[`dtls.connect()`]: #dtlsconnecthost-port-options
[`dtls.createSecureContext()`]: #dtlscreatesecurecontextoptions
[`dtls.listen()`]: #dtlslistencallback-options
[`endpoint.close()`]: #endpointclose
[`endpoint.closed`]: #endpointclosed
[`endpoint.destroy()`]: #endpointdestroyerror
[`endpoint.onerror`]: #endpointonerror
[`endpointStats.serverRefusedCount`]: #endpointstatsserverrefusedcount
[`endpointStats.serverRejectedCount`]: #endpointstatsserverrejectedcount
[`handshakeTimeout`]: #handshake-timeout
[`session.authorizationError`]: #sessionauthorizationerror
[`session.authorized`]: #sessionauthorized
[`session.close()`]: #sessionclose
[`session.closed`]: #sessionclosed
[`session.destroy()`]: #sessiondestroyerror
[`session.exportKeyingMaterial()`]: #sessionexportkeyingmateriallength-label-context
[`session.onerror`]: #sessiononerror
[`session.onsessionticket`]: #sessiononsessionticket
[`session.opened`]: #sessionopened
[`session.peerX509Certificate`]: #sessionpeerx509certificate
[`session.reused`]: #sessionreused
[`session.send()`]: #sessionsenddata
[`session.session`]: #sessionsession
[`tls.TLSSocket.getPeerCertificate()`]: tls.md#tlssocketgetpeercertificatedetailed
[`tls.TLSSocket.getPeerX509Certificate()`]: tls.md#tlssocketgetpeerx509certificate
[`tls.createSecureContext()`]: tls.md#tlscreatesecurecontextoptions
[`tls.createServer()`]: tls.md#tlscreateserveroptions-secureconnectionlistener

---
Source: Node.js documentation, https://nodejs.org/api/dtls.html. Licence: MIT.
