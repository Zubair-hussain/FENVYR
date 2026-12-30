# OS: os.release()

* Returns: {string}

Returns the operating system as a string.

On POSIX systems, the operating system release is determined by calling
[`uname(3)`][]. On Windows, `GetVersionExW()` is used. See
<https://en.wikipedia.org/wiki/Uname#Examples> for more information.

---
Source: Node.js documentation, https://nodejs.org/api/os.html. Licence: MIT.
