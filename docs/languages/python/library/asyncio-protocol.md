# Transports and Protocols

Transports and Protocols are used by the **low-level** event loop
APIs such as `loop.create_connection`.  They use
callback-based programming style and enable high-performance
implementations of network or IPC protocols (e.g. HTTP).

Essentially, transports and protocols should only be used in
libraries and frameworks and never in high-level asyncio
applications.

This documentation page covers both Transports and Protocols.

At the highest level, the transport is concerned with *how* bytes
are transmitted, while the protocol determines *which* bytes to
transmit (and to some extent when).

A different way of saying the same thing: a transport is an
abstraction for a socket (or similar I/O endpoint) while a protocol
is an abstraction for an application, from the transport's point
of view.

Yet another view is the transport and protocol interfaces
together define an abstract interface for using network I/O and
interprocess I/O.

There is always a 1:1 relationship between transport and protocol
objects: the protocol calls transport methods to send data,
while the transport calls protocol methods to pass it data that
has been received.

Most of connection oriented event loop methods
(such as `loop.create_connection`) usually accept a
*protocol_factory* argument used to create a *Protocol* object
for an accepted connection, represented by a *Transport* object.
Such methods usually return a tuple of `(transport, protocol)`.

This documentation page contains the following sections:

* The Transports section documents asyncio `BaseTransport`,
  `ReadTransport`, `WriteTransport`, `Transport`,
  `DatagramTransport`, and `SubprocessTransport`
  classes.

* The Protocols section documents asyncio `BaseProtocol`,
  `Protocol`, `BufferedProtocol`,
  `DatagramProtocol`, and `SubprocessProtocol` classes.

* The Examples section showcases how to work with transports,
  protocols, and low-level event loop APIs.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-protocol.html. Licence: PSF License 2, examples 0BSD.
