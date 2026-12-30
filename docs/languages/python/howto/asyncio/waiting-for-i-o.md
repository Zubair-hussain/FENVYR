# How asyncio works: Waiting for I/O

Waiting for I/O works in the same way, except that the result of the
future is set when a socket becomes ready. `loop.add_reader`
registers a callback which the event loop calls when the socket has data
available for reading:

```python
import asyncio
import socket

async def recv(sock, nbytes):
    loop = asyncio.get_running_loop()
    future = loop.create_future()
    loop.add_reader(sock, future.set_result, None)
    try:
        await future
    finally:
        loop.remove_reader(sock)
    return sock.recv(nbytes)

async def main():
    loop = asyncio.get_running_loop()
    left, right = socket.socketpair()
    left.setblocking(False)
    right.setblocking(False)
    with left, right:
        loop.call_later(1, left.send, b"ping")
        print("waiting for data...")
        print(await recv(right, 100))

asyncio.run(main())
```

```none
waiting for data...
b'ping'
```

The socket is non-blocking and `sock.recv` is called only after the
operating system has reported that data is available, so the thread is
never blocked on the socket.

On Windows, `loop.add_reader` only supports sockets, and the default
event loop has only supported it since Python 3.16. Applications should use
`loop.sock_recv` or the higher-level `streams` instead, which work on all platforms and are
implemented along the same lines.

---
Source: Python documentation, https://docs.python.org/3/howto/asyncio.html. Licence: PSF License 2, examples 0BSD.
