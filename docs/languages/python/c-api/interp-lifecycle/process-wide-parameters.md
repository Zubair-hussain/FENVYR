# Interpreter initialization and finalization: Process-wide parameters

**`const char* Py_GetVersion()`**

   Return the version of this Python interpreter.  This is a string that looks
   something like

```python
"3.0a5+ (py3k:63103M, May 12 2008, 00:53:55) \n[GCC 4.2.3]"
```

   The first word (up to the first space character) is the current Python version;
   the first characters are the major and minor version separated by a
   period.  The returned string points into static storage; the caller should not
   modify its value.  The value is available to Python code as `sys.version`.

   See also the `Py_Version` constant.

**`const char* Py_GetPlatform()`**

   Return the platform identifier for the current platform.  On Unix, this is
   formed from the "official" name of the operating system, converted to lower
   case, followed by the major revision number; e.g., for Solaris 2.x, which is
   also known as SunOS 5.x, the value is `'sunos5'`.  On macOS, it is
   `'darwin'`.  On Windows, it is `'win32'`.  The returned string points
   into static storage; the caller should not modify its value.  The value is
   available to Python code as `sys.platform`.

**`const char* Py_GetCopyright()`**

   Return the official copyright string for the current Python version, for example

   `'Copyright 1991-1995 Stichting Mathematisch Centrum, Amsterdam'`

   The returned string points into static storage; the caller should not modify its
   value.  The value is available to Python code as `sys.copyright`.

**`const char* Py_GetCompiler()`**

   Return an indication of the compiler used to build the current Python version,
   in square brackets, for example:

```python
"[GCC 2.7.2.2]"
```

   The returned string points into static storage; the caller should not modify its
   value.  The value is available to Python code as part of the variable
   `sys.version`.

**`const char* Py_GetBuildInfo()`**

   Return information about the sequence number and build date and time of the
   current Python interpreter instance, for example

```python
"#67, Aug  1 1997, 22:34:28"
```

   The returned string points into static storage; the caller should not modify its
   value.  The value is available to Python code as part of the variable
   `sys.version`.

---
Source: Python documentation, https://docs.python.org/3/c-api/interp-lifecycle.html. Licence: PSF License 2, examples 0BSD.
