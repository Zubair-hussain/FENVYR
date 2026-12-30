# socket --- Low-level networking interface: Module contents

The module `socket` exports the following elements.

### Exceptions

**`error`**

   A deprecated alias of `OSError`.

   Changed in version 3.3
      Following `3151`, this class was made an alias of `OSError`.

**`herror`**

   A subclass of `OSError`, this exception is raised for
   address-related errors, i.e. for functions that use *h_errno* in the POSIX
   C API, including `gethostbyname_ex` and `gethostbyaddr`.
   The accompanying value is a pair `(h_errno, string)` representing an
   error returned by a library call.  *h_errno* is a numeric value, while
   *string* represents the description of *h_errno*, as returned by the
   `hstrerror` C function.

   Changed in version 3.3
      This class was made a subclass of `OSError`.

**`gaierror`**

   A subclass of `OSError`, this exception is raised for
   address-related errors by `getaddrinfo` and `getnameinfo`.
   The accompanying value is a pair `(error, string)` representing an error
   returned by a library call.  *string* represents the description of
   *error*, as returned by the `gai_strerror` C function.  The
   numeric *error* value will match one of the `EAI_\*` constants
   defined in this module.

   Changed in version 3.3
      This class was made a subclass of `OSError`.

**`timeout`**

   A deprecated alias of `TimeoutError`.

   A subclass of `OSError`, this exception is raised when a timeout
   occurs on a socket which has had timeouts enabled via a prior call to
   `socket.settimeout` (or implicitly through
   `socket.setdefaulttimeout`).  The accompanying value is a string
   whose value is currently always "timed out".

   Changed in version 3.3
      This class was made a subclass of `OSError`.

   Changed in version 3.10
      This class was made an alias of `TimeoutError`.

### Constants

The AF_* and SOCK_* constants are now `AddressFamily` and
`SocketKind` `.IntEnum` collections.

New in version 3.4

**`AF_UNIX`**

          AF_INET
          AF_INET6

   These constants represent the address (and protocol) families, used for the
   first argument to `socket.socket`.  If the `AF_UNIX` constant is not
   defined then this protocol is unsupported.  More constants may be available
   depending on the system.

**`AF_UNSPEC`**

   `AF_UNSPEC` means that
   `getaddrinfo` should return socket addresses for any
   address family (either IPv4, IPv6, or any other) that can be used.

**`SOCK_STREAM`**

          SOCK_DGRAM
          SOCK_RAW
          SOCK_RDM
          SOCK_SEQPACKET

   These constants represent the socket types, used for the second argument to
   `socket.socket`.  More constants may be available depending on the system.
   (Only `SOCK_STREAM` and `SOCK_DGRAM` appear to be generally
   useful.)

**`SOCK_CLOEXEC`**

          SOCK_NONBLOCK

   These two constants, if defined, can be combined with the socket types and
   allow you to set some flags atomically (thus avoiding possible race
   conditions and the need for separate calls).

   **See also:**

      [Secure File Descriptor Handling](https://udrepper.livejournal.com/20407.html)
      for a more thorough explanation.

   New in version 3.2

**`SO_*`**

          SOMAXCONN
          MSG_*
          SOL_*
          SCM_*
          IPPROTO_*
          IPPORT_*
          INADDR_*
          IP_*
          IPV6_*
          EAI_*
          AI_*
          NI_*
          TCP_*

   Many constants of these forms, documented in the Unix documentation on sockets
   and/or the IP protocol, are also defined in the socket module. They are
   generally used in arguments to the `socket.setsockopt` and `socket.getsockopt`
   methods of socket objects.  In most cases, only those symbols that are defined
   in the Unix header files are defined; for a few symbols, default values are
   provided.

   Changed in version 3.6
      `SO_DOMAIN`, `SO_PROTOCOL`, `SO_PEERSEC`, `SO_PASSSEC`,
      `TCP_USER_TIMEOUT`, `TCP_CONGESTION` were added.

   Changed in version 3.6.5
      Added support for `TCP_FASTOPEN`, `TCP_KEEPCNT` on Windows platforms
      when available.

   Changed in version 3.7
      `TCP_NOTSENT_LOWAT` was added.

      Added support for `TCP_KEEPIDLE`, `TCP_KEEPINTVL` on Windows platforms
      when available.

   Changed in version 3.10
      `IP_RECVTOS` was added.
       Added `TCP_KEEPALIVE`. On MacOS this constant can be used in the same
       way that `TCP_KEEPIDLE` is used on Linux.

   Changed in version 3.11
      Added `TCP_CONNECTION_INFO`. On MacOS this constant can be used in the
      same way that `TCP_INFO` is used on Linux and BSD.

   Changed in version 3.12
      Added `SO_RTABLE` and `SO_USER_COOKIE`. On OpenBSD
      and FreeBSD respectively those constants can be used in the same way that
      `SO_MARK` is used on Linux. Also added missing TCP socket options from
      Linux: `TCP_MD5SIG`, `TCP_THIN_LINEAR_TIMEOUTS`, `TCP_THIN_DUPACK`,
      `TCP_REPAIR`, `TCP_REPAIR_QUEUE`, `TCP_QUEUE_SEQ`,
      `TCP_REPAIR_OPTIONS`, `TCP_TIMESTAMP`, `TCP_CC_INFO`,
      `TCP_SAVE_SYN`, `TCP_SAVED_SYN`, `TCP_REPAIR_WINDOW`,
      `TCP_FASTOPEN_CONNECT`, `TCP_ULP`, `TCP_MD5SIG_EXT`,
      `TCP_FASTOPEN_KEY`, `TCP_FASTOPEN_NO_COOKIE`,
      `TCP_ZEROCOPY_RECEIVE`, `TCP_INQ`, `TCP_TX_DELAY`.
      Added `IP_PKTINFO`, `IP_UNBLOCK_SOURCE`, `IP_BLOCK_SOURCE`,
      `IP_ADD_SOURCE_MEMBERSHIP`, `IP_DROP_SOURCE_MEMBERSHIP`.

   Changed in version 3.13
      Added `SO_BINDTOIFINDEX`. On Linux this constant can be used in the
      same way that `SO_BINDTODEVICE` is used, but with the index of a
      network interface instead of its name.

   Changed in version 3.14
      Added missing `IP_FREEBIND`, `IP_RECVERR`, `IPV6_RECVERR`,
      `IP_RECVTTL`, and `IP_RECVORIGDSTADDR` on Linux.

   Changed in version 3.14
      Added support for `TCP_QUICKACK` on Windows platforms when available.

   Changed in version 3.15
      `IPV6_HDRINCL` was added.
      Added support for `SO_PASSRIGHTS` on Linux platforms when available.

**`AF_CAN`**

          PF_CAN
          SOL_CAN_*
          CAN_*

   Many constants of these forms, documented in the Linux documentation
   (see the [SocketCAN documentation](https://docs.kernel.org/networking/can.html)), are also defined in the
   `socket` module.

   New in version 3.3

   Changed in version 3.11
      NetBSD support was added.

   Changed in version 3.14
      Restored missing `CAN_RAW_ERR_FILTER` on Linux.

**`CAN_BCM`**

          CAN_BCM_*

   CAN_BCM, in the CAN protocol family, is the broadcast manager (BCM) protocol.
   Broadcast manager constants, documented in the Linux documentation, are also
   defined in the socket module.

   **Note:**
      The `CAN_BCM_CAN_FD_FRAME` flag is only available on Linux >= 4.8.

   New in version 3.4

**`CAN_RAW_FD_FRAMES`**

   Enables CAN FD support in a CAN_RAW socket. This is disabled by default.
   This allows your application to send both CAN and CAN FD frames; however,
   you must accept both CAN and CAN FD frames when reading from the socket.

   This constant is documented in the Linux documentation.

   New in version 3.5

**`CAN_RAW_JOIN_FILTERS`**

   Joins the applied CAN filters such that only CAN frames that match all
   given CAN filters are passed to user space.

   This constant is documented in the Linux documentation.

   New in version 3.9

**`CAN_ISOTP`**

   CAN_ISOTP, in the CAN protocol family, is the ISO-TP (ISO 15765-2) protocol.
   ISO-TP constants, documented in the Linux documentation.

   New in version 3.7

**`CAN_J1939`**

   CAN_J1939, in the CAN protocol family, is the SAE J1939 protocol.
   J1939 constants, documented in the Linux documentation.

   New in version 3.9

**`AF_DIVERT`**

          PF_DIVERT

   These two constants, documented in the FreeBSD divert(4) manual page, are
   also defined in the socket module.

   New in version 3.12

**`AF_PACKET`**

          PF_PACKET
          PACKET_*

   Many constants of these forms, documented in the Linux documentation
   (see `packet(7)`), are also defined in the `socket` module.

**`ETH_P_ALL`**

   `ETH_P_ALL` can be used in the `socket.socket`
   constructor as *proto* for the `AF_PACKET` family in order to
   capture every packet, regardless of protocol.

   For more information, see the `packet(7)` manpage.

   New in version 3.12

**`AF_RDS`**

          PF_RDS
          SOL_RDS
          RDS_*

   Many constants of these forms, documented in the Linux documentation
   (see the [RDS documentation](https://docs.kernel.org/networking/rds.html)),
   are also defined in the `socket` module.

   New in version 3.3

**`SIO_RCVALL`**

          SIO_KEEPALIVE_VALS
          SIO_LOOPBACK_FAST_PATH
          RCVALL_*

   Constants for Windows' WSAIoctl(). The constants are used as arguments to the
   `socket.socket.ioctl` method of socket objects.

   Changed in version 3.6
      `SIO_LOOPBACK_FAST_PATH` was added.

**`TIPC_*`**

   TIPC related constants, matching the ones exported by the C socket API. See
   the TIPC documentation for more information.

**`AF_ALG`**

          SOL_ALG
          ALG_*

   Constants for Linux Kernel cryptography.

   New in version 3.6

**`AF_VSOCK`**

          IOCTL_VM_SOCKETS_GET_LOCAL_CID
          VMADDR*
          SO_VM*

   Constants for Linux host/guest communication.

   New in version 3.7

**`AF_LINK`**

  New in version 3.4

**`has_ipv6`**

   This constant contains a boolean value which indicates if IPv6 is supported on
   this platform.

**`AF_BLUETOOTH`**

          BTPROTO_L2CAP
          BTPROTO_RFCOMM
          BTPROTO_HCI
          BTPROTO_SCO

   Integer constants for use with Bluetooth addresses.

**`BDADDR_ANY`**

          BDADDR_LOCAL

   These are string constants containing Bluetooth addresses with special
   meanings. For example, `BDADDR_ANY` can be used to indicate
   any address when specifying the binding socket with
   `BTPROTO_RFCOMM`.

**`BDADDR_BREDR`**

          BDADDR_LE_PUBLIC
          BDADDR_LE_RANDOM

   These constants describe the Bluetooth address type when binding or
   connecting a `BTPROTO_L2CAP` socket.

   New in version 3.14

**`SOL_RFCOMM`**

          SOL_L2CAP
          SOL_HCI
          SOL_SCO
          SOL_BLUETOOTH

   Used in the level argument to the `socket.setsockopt` and
   `socket.getsockopt` methods of Bluetooth socket objects.

   `SOL_BLUETOOTH` is only available on Linux. Other constants
   are available if the corresponding protocol is supported.

**`SO_L2CAP_*`**

          L2CAP_LM
          L2CAP_LM_*
          SO_RFCOMM_*
          RFCOMM_LM_*
          SO_SCO_*
          SO_BTH_*
          BT_*

   Used in the option name and value argument to the `socket.setsockopt`
   and `socket.getsockopt` methods of Bluetooth socket objects.

   `BT_*` and `L2CAP_LM` are only available on Linux.
   `SO_BTH_*` are only available on Windows.
   Other constants may be available on Linux and various BSD platforms.

   New in version 3.14

**`HCI_FILTER`**

          HCI_TIME_STAMP
          HCI_DATA_DIR
          SO_HCI_EVT_FILTER
          SO_HCI_PKT_FILTER

   Option names for use with `BTPROTO_HCI`.
   Availability and format of the option values depend on platform.

   Changed in version 3.14
      Added `SO_HCI_EVT_FILTER` and `SO_HCI_PKT_FILTER`
      on NetBSD and DragonFly BSD.
      Added `HCI_DATA_DIR` on FreeBSD, NetBSD and DragonFly BSD.

**`HCI_DEV_NONE`**

   The `device_id` value used to create an HCI socket that isn't specific
   to a single Bluetooth adapter.

   New in version 3.14

**`HCI_CHANNEL_RAW`**

          HCI_CHANNEL_USER
          HCI_CHANNEL_MONITOR
          HCI_CHANNEL_CONTROL
          HCI_CHANNEL_LOGGING

   Possible values for `channel` field in the `BTPROTO_HCI` address.

   New in version 3.14

**`AF_QIPCRTR`**

   Constant for Qualcomm's IPC router protocol, used to communicate with
   service providing remote processors.

**`SCM_CREDS2`**

          LOCAL_CREDS
          LOCAL_CREDS_PERSISTENT

   LOCAL_CREDS and LOCAL_CREDS_PERSISTENT can be used
   with SOCK_DGRAM, SOCK_STREAM sockets, equivalent to
   Linux/DragonFlyBSD SO_PASSCRED, while LOCAL_CREDS
   sends the credentials at first read, LOCAL_CREDS_PERSISTENT
   sends for each read, SCM_CREDS2 must be then used for
   the latter for the message type.

   New in version 3.11

**`SO_INCOMING_CPU`**

   Constant to optimize CPU locality, to be used in conjunction with
   `SO_REUSEPORT`.

   New in version 3.11

**`SO_REUSEPORT_LB`**

   Constant to enable duplicate address and port bindings with load balancing.

  New in version 3.14

**`AF_HYPERV`**

          HV_PROTOCOL_RAW
          HVSOCKET_CONNECT_TIMEOUT
          HVSOCKET_CONNECT_TIMEOUT_MAX
          HVSOCKET_CONNECTED_SUSPEND
          HVSOCKET_ADDRESS_FLAG_PASSTHRU
          HV_GUID_ZERO
          HV_GUID_WILDCARD
          HV_GUID_BROADCAST
          HV_GUID_CHILDREN
          HV_GUID_LOOPBACK
          HV_GUID_PARENT

   Constants for Windows Hyper-V sockets for host/guest communications.

   New in version 3.12

**`ETHERTYPE_ARP`**

          ETHERTYPE_IP
          ETHERTYPE_IPV6
          ETHERTYPE_VLAN

   [IEEE 802.3 protocol number](https://www.iana.org/assignments/ieee-802-numbers/ieee-802-numbers.txt).
   constants.

   New in version 3.12

**`SHUT_RD`**

          SHUT_WR
          SHUT_RDWR

   These constants are used by the `socket.socket.shutdown` method of socket objects.

### Functions

#### Creating sockets

The following functions all create `socket objects`.

The `socket` class constructor creates a new socket
directly; see `socket-objects` for its parameters and full description.

**`socketpair([family[, type[, proto]]])`**

   Build a pair of connected socket objects using the given address family, socket
   type, and protocol number.  Address family, socket type, and protocol number are
   as for the `socket.socket` function. The default family is `AF_UNIX`
   if defined on the platform; otherwise, the default is `AF_INET`.

   The newly created sockets are `non-inheritable`.

   Changed in version 3.2
      The returned socket objects now support the whole socket API, rather
      than a subset.

   Changed in version 3.4
      The returned sockets are now non-inheritable.

   Changed in version 3.5
      Windows support added.

**`create_connection(address, timeout=GLOBAL_DEFAULT, source_address=None, *, all_errors=False)`**

   Connect to a TCP service listening on the internet *address* (a 2-tuple
   `(host, port)`), and return the socket object.  This is a higher-level
   function than `socket.connect`: if *host* is a non-numeric hostname,
   it will try to resolve it for both `AF_INET` and `AF_INET6`,
   and then try to connect to all possible addresses in turn until a
   connection succeeds.  This makes it easy to write clients that are
   compatible to both IPv4 and IPv6.

   Passing the optional *timeout* parameter will set the timeout on the
   socket instance before attempting to connect.  If no *timeout* is
   supplied, the global default timeout setting returned by
   `getdefaulttimeout` is used.

   If supplied, *source_address* must be a 2-tuple `(host, port)` for the
   socket to bind to as its source address before connecting.  If host or port
   are '' or 0 respectively the OS default behavior will be used.

   When a connection cannot be created, an exception is raised. By default,
   it is the exception from the last address in the list. If *all_errors*
   is `True`, it is an `ExceptionGroup` containing the errors of all
   attempts.

   Changed in version 3.2
      *source_address* was added.

   Changed in version 3.11
      *all_errors* was added.

**`create_server(address, *, family=AF_INET, backlog=None, reuse_port=False, dualstack_ipv6=False)`**

   Convenience function which creates a TCP socket bound to *address* (a 2-tuple
   `(host, port)`) and returns the socket object.

   *family* should be either `AF_INET` or `AF_INET6`.
   *backlog* is the queue size passed to `socket.listen`; if not specified
   , a default reasonable value is chosen.
   *reuse_port* dictates whether to set the `SO_REUSEPORT` socket option.

   If *dualstack_ipv6* is true, *family* is `AF_INET6` and the platform
   supports it the socket will be able to accept both IPv4 and IPv6 connections,
   else it will raise `ValueError`. Most POSIX platforms and Windows are
   supposed to support this functionality.
   When this functionality is enabled the address returned by
   `socket.getpeername` when an IPv4 connection occurs will be an IPv6
   address represented as an IPv4-mapped IPv6 address.
   If *dualstack_ipv6* is false it will explicitly disable this functionality
   on platforms that enable it by default (e.g. Linux).
   This parameter can be used in conjunction with `has_dualstack_ipv6`:

```python
import socket

addr = ("", 8080)  # all interfaces, port 8080
if socket.has_dualstack_ipv6():
    s = socket.create_server(addr, family=socket.AF_INET6, dualstack_ipv6=True)
else:
    s = socket.create_server(addr)
```

   **Note:**
    On POSIX platforms the `SO_REUSEADDR` socket option is set in order to
    immediately reuse previous sockets which were bound on the same *address*
    and remained in TIME_WAIT state.

   New in version 3.8

**`has_dualstack_ipv6()`**

   Return `True` if the platform supports creating a TCP socket which can
   handle both IPv4 and IPv6 connections.

   New in version 3.8

**`fromfd(fd, family, type, proto=0)`**

   Duplicate the file descriptor *fd* (an integer as returned by a file object's
   `io.IOBase.fileno` method) and build a socket object from the result.  Address
   family, socket type and protocol number are as for the `socket.socket` function.
   The file descriptor should refer to a socket, but this is not checked ---
   subsequent operations on the object may fail if the file descriptor is invalid.
   This function is rarely needed, but can be used to get or set socket options on
   a socket passed to a program as standard input or output (such as a server
   started by the Unix inet daemon).  The socket is assumed to be in blocking mode.

   The newly created socket is `non-inheritable`.

   Changed in version 3.4
      The returned socket is now non-inheritable.

**`fromshare(data)`**

   Instantiate a socket from data obtained from the `socket.share`
   method.  The socket is assumed to be in blocking mode.

   New in version 3.3

#### Other functions

The `socket` module also offers various network-related services:

**`close(fd)`**

   Close a socket file descriptor. This is like `os.close`, but for
   sockets. On some platforms (most notably Windows) `os.close`
   does not work for socket file descriptors.

   New in version 3.7

**`getaddrinfo(host, port, family=AF_UNSPEC, type=0, proto=0, flags=0)`**

   This function wraps the C function `getaddrinfo` of the underlying system.

   Translate the *host*/*port* argument into a sequence of 5-tuples that contain
   all the necessary arguments for creating a socket connected to that service.
   *host* is a domain name, a string representation of an IPv4/v6 address
   or `None`. *port* is a string service name such as `'http'`, a numeric
   port number or `None`.  By passing `None` as the value of *host*
   and *port*, you can pass `NULL` to the underlying C API.

   The *family*, *type* and *proto* arguments can be optionally specified
   in order to provide options and limit the list of addresses returned.
   Pass their default values (`AF_UNSPEC`, 0, and 0, respectively)
   to not limit the results. See the note below for details.

   The *flags* argument can be one or several of the `AI_*` constants,
   and will influence how results are computed and returned.
   For example, `AI_NUMERICHOST` will disable domain name resolution
   and will raise an error if *host* is a domain name.

   The function returns a list of 5-tuples with the following structure:

   `(family, type, proto, canonname, sockaddr)`

   In these tuples, *family*, *type*, *proto* are all integers and are
   meant to be passed to the `socket.socket` function.  *canonname* will be
   a string representing the canonical name of the *host* if
   `AI_CANONNAME` is part of the *flags* argument; else *canonname*
   will be empty.  *sockaddr* is a tuple describing a socket address, whose
   format depends on the returned *family* and flags Python was compiled with,
   and is meant to be passed to the `socket.connect` method.

   *sockaddr* can be one of the following:

   * a `(address, port)` 2-tuple for `AF_INET`
   * a `(address, port, flowinfo, scope_id)` 4-tuple for `AF_INET6` if
     Python was compiled with `--enable-ipv6` (the default)
   * a 2-tuple containing raw data for `AF_INET6` if Python was
     compiled with `--disable-ipv6`

   **Note:**

      If you intend to use results from `getaddrinfo` to create a socket
      (rather than, for example, retrieve *canonname*),
      consider limiting the results by *type* (e.g. `SOCK_STREAM` or
      `SOCK_DGRAM`) and/or *proto* (e.g. `IPPROTO_TCP` or
      `IPPROTO_UDP`) that your application can handle.

      The behavior with default values of *family*, *type*, *proto*
      and *flags* is system-specific.

      Many systems (for example, most Linux configurations) will return a sorted
      list of all matching addresses.
      These addresses should generally be tried in order until a connection succeeds
      (possibly tried in parallel, for example, using a Happy Eyeballs algorithm).
      In these cases, limiting the *type* and/or *proto* can help eliminate
      unsuccessful or unusable connection attempts.

      Some systems will, however, only return a single address.
      (For example, this was reported on Solaris and AIX configurations.)
      On these systems, limiting the *type* and/or *proto* helps ensure that
      this address is usable.

   The following example fetches address information for a hypothetical TCP
   connection to `example.org` on port 80 (results may differ on your
   system if IPv6 isn't enabled):

```python
>>> socket.getaddrinfo("example.org", 80, proto=socket.IPPROTO_TCP)
[(socket.AF_INET6, socket.SOCK_STREAM,
 6, '', ('2606:2800:220:1:248:1893:25c8:1946', 80, 0, 0)),
 (socket.AF_INET, socket.SOCK_STREAM,
 6, '', ('93.184.216.34', 80))]
```

   Changed in version 3.2
      parameters can now be passed using keyword arguments.

   Changed in version 3.7
      for IPv6 multicast addresses, string representing an address will not
      contain `%scope_id` part.

   Changed in version 3.16
      Null characters are now rejected in the *host* and *port* parameters.

**`getfqdn([name])`**

   Return a fully qualified domain name for *name*. If *name* is omitted or empty,
   it is interpreted as the local host.  To find the fully qualified name, the
   hostname returned by `gethostbyaddr` is checked, followed by aliases for the
   host, if available.  The first name which includes a period is selected.  In
   case no fully qualified domain name is available and *name* was provided,
   it is returned unchanged.  If *name* was empty or equal to `'0.0.0.0'`,
   the hostname from `gethostname` is returned.

**`gethostbyname(hostname)`**

   Translate a host name to IPv4 address format.  The IPv4 address is returned as a
   string, such as  `'100.50.200.5'`.  If the host name is an IPv4 address itself
   it is returned unchanged.  See `gethostbyname_ex` for a more complete
   interface. `gethostbyname` does not support IPv6 name resolution, and
   `getaddrinfo` should be used instead for IPv4/v6 dual stack support.

**`gethostbyname_ex(hostname)`**

   Translate a host name to IPv4 address format, extended interface. Return a
   3-tuple `(hostname, aliaslist, ipaddrlist)` where *hostname* is the host's
   primary host name, *aliaslist* is a (possibly
   empty) list of alternative host names for the same address, and *ipaddrlist* is
   a list of IPv4 addresses for the same interface on the same host (often but not
   always a single address). `gethostbyname_ex` does not support IPv6 name
   resolution, and `getaddrinfo` should be used instead for IPv4/v6 dual
   stack support.

**`gethostname()`**

   Return a string containing the hostname of the machine where  the Python
   interpreter is currently executing.

   Note: `gethostname` doesn't always return the fully qualified domain
   name; use `getfqdn` for that.

**`gethostbyaddr(ip_address)`**

   Return a 3-tuple `(hostname, aliaslist, ipaddrlist)` where *hostname* is the
   primary host name responding to the given *ip_address*, *aliaslist* is a
   (possibly empty) list of alternative host names for the same address, and
   *ipaddrlist* is a list of IPv4/v6 addresses for the same interface on the same
   host (most likely containing only a single address). To find the fully qualified
   domain name, use the function `getfqdn`. `gethostbyaddr` supports
   both IPv4 and IPv6.

**`getnameinfo(sockaddr, flags)`**

   Translate a socket address *sockaddr* into a 2-tuple `(host, port)`. Depending
   on the settings of *flags*, the result can contain a fully qualified domain name
   or numeric address representation in *host*.  Similarly, *port* can contain a
   string port name or a numeric port number.

   For IPv6 addresses, `%scope_id` is appended to the host part if *sockaddr*
   contains meaningful *scope_id*. Usually this happens for multicast addresses.

   For more information about *flags* you can consult `getnameinfo(3)`.

**`getprotobyname(protocolname)`**

   Translate an internet protocol name (for example, `'icmp'`) to a constant
   suitable for passing as the (optional) third argument to the `socket.socket`
   function.  This is usually only needed for sockets opened in "raw" mode
   (`SOCK_RAW`); for the normal socket modes, the correct protocol is chosen
   automatically if the protocol is omitted or zero.

**`getservbyname(servicename[, protocolname])`**

   Translate an internet service name and protocol name to a port number for that
   service.  The optional protocol name, if given, should be `'tcp'` or
   `'udp'`, otherwise any protocol will match.

**`getservbyport(port[, protocolname])`**

   Translate an internet port number and protocol name to a service name for that
   service.  The optional protocol name, if given, should be `'tcp'` or
   `'udp'`, otherwise any protocol will match.

**`ntohl(x)`**

   Convert 32-bit positive integers from network to host byte order.  On machines
   where the host byte order is the same as network byte order, this is a no-op;
   otherwise, it performs a 4-byte swap operation.

**`ntohs(x)`**

   Convert 16-bit positive integers from network to host byte order.  On machines
   where the host byte order is the same as network byte order, this is a no-op;
   otherwise, it performs a 2-byte swap operation.

   Changed in version 3.10
      Raises `OverflowError` if *x* does not fit in a 16-bit unsigned
      integer.

**`htonl(x)`**

   Convert 32-bit positive integers from host to network byte order.  On machines
   where the host byte order is the same as network byte order, this is a no-op;
   otherwise, it performs a 4-byte swap operation.

**`htons(x)`**

   Convert 16-bit positive integers from host to network byte order.  On machines
   where the host byte order is the same as network byte order, this is a no-op;
   otherwise, it performs a 2-byte swap operation.

   Changed in version 3.10
      Raises `OverflowError` if *x* does not fit in a 16-bit unsigned
      integer.

**`inet_aton(ip_string)`**

   Convert an IPv4 address from dotted-quad string format (for example,
   '123.45.67.89') to 32-bit packed binary format, as a bytes object four characters in
   length.  This is useful when conversing with a program that uses the standard C
   library and needs objects of type `in_addr`, which is the C type
   for the 32-bit packed binary this function returns.

   `inet_aton` also accepts strings with less than three dots; see the
   Unix manual page `inet(3)` for details.

   If the IPv4 address string passed to this function is invalid,
   `OSError` will be raised. Note that exactly what is valid depends on
   the underlying C implementation of `inet_aton`.

   `inet_aton` does not support IPv6, and `inet_pton` should be used
   instead for IPv4/v6 dual stack support.

**`inet_ntoa(packed_ip)`**

   Convert a 32-bit packed IPv4 address (a `bytes-like object` four
   bytes in length) to its standard dotted-quad string representation (for example,
   '123.45.67.89').  This is useful when conversing with a program that uses the
   standard C library and needs objects of type `in_addr`, which
   is the C type for the 32-bit packed binary data this function takes as an
   argument.

   If the byte sequence passed to this function is not exactly 4 bytes in
   length, `OSError` will be raised. `inet_ntoa` does not
   support IPv6, and `inet_ntop` should be used instead for IPv4/v6 dual
   stack support.

   Changed in version 3.5
      Writable `bytes-like object` is now accepted.

**`inet_pton(address_family, ip_string)`**

   Convert an IP address from its family-specific string format to a packed,
   binary format. `inet_pton` is useful when a library or network protocol
   calls for an object of type `in_addr` (similar to
   `inet_aton`) or `in6_addr`.

   Supported values for *address_family* are currently `AF_INET` and
   `AF_INET6`. If the IP address string *ip_string* is invalid,
   `OSError` will be raised. Note that exactly what is valid depends on
   both the value of *address_family* and the underlying implementation of
   `inet_pton`.

   Changed in version 3.4
      Windows support added

**`inet_ntop(address_family, packed_ip)`**

   Convert a packed IP address (a `bytes-like object` of some number of
   bytes) to its standard, family-specific string representation (for
   example, `'7.10.0.5'` or `'5aef:2b::8'`).
   `inet_ntop` is useful when a library or network protocol returns an
   object of type `in_addr` (similar to `inet_ntoa`) or
   `in6_addr`.

   Supported values for *address_family* are currently `AF_INET` and
   `AF_INET6`. If the bytes object *packed_ip* is not the correct
   length for the specified address family, `ValueError` will be raised.
   `OSError` is raised for errors from the call to `inet_ntop`.

   Changed in version 3.4
      Windows support added

   Changed in version 3.5
      Writable `bytes-like object` is now accepted.

**`CMSG_LEN(length)`**

   Return the total length, without trailing padding, of an ancillary
   data item with associated data of the given *length*.  This value
   can often be used as the buffer size for `socket.recvmsg` to
   receive a single item of ancillary data, but `3542` requires
   portable applications to use `CMSG_SPACE` and thus include
   space for padding, even when the item will be the last in the
   buffer.  Raises `OverflowError` if *length* is outside the
   permissible range of values.

   New in version 3.3

**`CMSG_SPACE(length)`**

   Return the buffer size needed for `socket.recvmsg` to
   receive an ancillary data item with associated data of the given
   *length*, along with any trailing padding.  The buffer space needed
   to receive multiple items is the sum of the `CMSG_SPACE`
   values for their associated data lengths.  Raises
   `OverflowError` if *length* is outside the permissible range
   of values.

   Note that some systems might support ancillary data without
   providing this function.  Also note that setting the buffer size
   using the results of this function may not precisely limit the
   amount of ancillary data that can be received, since additional
   data may be able to fit into the padding area.

   New in version 3.3

**`getdefaulttimeout()`**

   Return the default timeout in seconds (float) for new socket objects. A value
   of `None` indicates that new socket objects have no timeout. When the socket
   module is first imported, the default is `None`.

**`setdefaulttimeout(timeout)`**

   Set the default timeout in seconds (real number) for new socket objects.  When
   the socket module is first imported, the default is `None`.  See
   `socket.settimeout` for possible values and their respective
   meanings.

   Changed in version 3.15
      Accepts any real number, not only integer or float.

**`sethostname(name)`**

   Set the machine's hostname to *name*.  This will raise an
   `OSError` if you don't have enough rights.

   New in version 3.3

   Changed in version 3.16
      Support for Android now exists.

**`if_nameindex()`**

   Return a list of network interface information
   (index int, name string) tuples.
   `OSError` if the system call fails.

   New in version 3.3

   Changed in version 3.8
      Windows support was added.

   **Note:**

      On Windows network interfaces have different names in different contexts
      (all names are examples):

      * UUID: `{FB605B73-AAC2-49A6-9A2F-25416AEA0573}`
      * name: `ethernet_32770`
      * friendly name: `vEthernet (nat)`
      * description: `Hyper-V Virtual Ethernet Adapter`

      This function returns names of the second form from the list, `ethernet_32770`
      in this example case.

**`if_nametoindex(if_name)`**

   Return a network interface index number corresponding to an
   interface name.
   `OSError` if no interface with the given name exists.

   New in version 3.3

   Changed in version 3.8
      Windows support was added.

   **See also:**
      "Interface name" is a name as documented in `if_nameindex`.

**`if_indextoname(if_index)`**

   Return a network interface name corresponding to an
   interface index number.
   `OSError` if no interface with the given index exists.

   New in version 3.3

   Changed in version 3.8
      Windows support was added.

   **See also:**
      "Interface name" is a name as documented in `if_nameindex`.

**`send_fds(sock, buffers, fds[, flags[, address]])`**

   Send the list of file descriptors *fds* over an `AF_UNIX` socket *sock*.
   The *fds* parameter is a sequence of file descriptors.
   Consult `socket.sendmsg` for the documentation of these parameters.

   New in version 3.9

**`recv_fds(sock, bufsize, maxfds[, flags])`**

   Receive up to *maxfds* file descriptors from an `AF_UNIX` socket *sock*.
   Return `(msg, list(fds), flags, addr)`.
   Consult `socket.recvmsg` for the documentation of these parameters.

   New in version 3.9

   **Note:**

      Any truncated integers at the end of the list of file descriptors.

---
Source: Python documentation, https://docs.python.org/3/library/socket.html. Licence: PSF License 2, examples 0BSD.
