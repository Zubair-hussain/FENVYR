# Library and Extension FAQ: Network/Internet Programming

### What WWW tools are there for Python?

See the chapters titled `internet` and `netdata` in the Library
Reference Manual.  Python has many modules that will help you build server-side
and client-side web systems.

A summary of available frameworks is maintained by Paul Boddie at
https://wiki.python.org/moin/WebProgramming\ .

### What module should I use to help with generating HTML?

You can find a collection of useful links on the [Web Programming wiki page](https://wiki.python.org/moin/WebProgramming).

### How do I send mail from a Python script?

Use the standard library module `smtplib`.

Here's a very simple interactive mail sender that uses it.  This method will
work on any host that supports an SMTP listener.

```python
import sys, smtplib

fromaddr = input("From: ")
toaddrs  = input("To: ").split(',')
print("Enter message, end with ^D:")
msg = ''
while True:
    line = sys.stdin.readline()
    if not line:
        break
    msg += line

# The actual mail send
server = smtplib.SMTP('localhost')
server.sendmail(fromaddr, toaddrs, msg)
server.quit()
```

A Unix-only alternative uses sendmail.  The location of the sendmail program
varies between systems; sometimes it is `/usr/lib/sendmail`, sometimes
`/usr/sbin/sendmail`.  The sendmail manual page will help you out.  Here's
some sample code:

```python
import os

SENDMAIL = "/usr/sbin/sendmail"  # sendmail location
p = os.popen("%s -t -i" % SENDMAIL, "w")
p.write("To: receiver@example.com\n")
p.write("Subject: test\n")
p.write("\n")  # blank line separating headers from body
p.write("Some text\n")
p.write("some more text\n")
sts = p.close()
if sts != 0:
    print("Sendmail exit status", sts)
```

### How do I avoid blocking in the connect() method of a socket?

The `select` module is commonly used to help with asynchronous I/O on
sockets.

To prevent the TCP connect from blocking, you can set the socket to non-blocking
mode.  Then when you do the `socket.socket.connect`,
you will either connect immediately
(unlikely) or get an exception that contains the error number as `.errno`.
`errno.EINPROGRESS` indicates that the connection is in progress, but hasn't
finished yet.  Different OSes will return different values, so you're going to
have to check what's returned on your system.

You can use the `socket.socket.connect_ex` method
to avoid creating an exception.
It will just return the errno value.
To poll, you can call `socket.socket.connect_ex` again later
-- `0` or `errno.EISCONN` indicate that you're connected -- or you can pass this
socket to `select.select` to check if it's writable.

**Note:**
   The `asyncio` module provides a general purpose single-threaded and
   concurrent asynchronous library, which can be used for writing non-blocking
   network code.
   The third-party [Twisted](https://twisted.org/) library is
   a popular and feature-rich alternative.

---
Source: Python documentation, https://docs.python.org/3/faq/library.html. Licence: PSF License 2, examples 0BSD.
