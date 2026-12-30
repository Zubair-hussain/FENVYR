# os --- Miscellaneous operating system interfaces: File Descriptor Operations

These functions operate on I/O streams referenced using file descriptors.

File descriptors are small integers corresponding to a file that has been opened
by the current process.  For example, standard input is usually file descriptor
0, standard output is 1, and standard error is 2.  Further files opened by a
process will then be assigned 3, 4, 5, and so forth.  The name "file descriptor"
is slightly deceptive; on Unix platforms, sockets and pipes are also referenced
by file descriptors.

The `io.IOBase.fileno` method can be used to obtain the file descriptor
associated with a `file object` when required.  Note that using the file
descriptor directly will bypass the file object methods, ignoring aspects such
as internal buffering of data.

**`close(fd)`**

   Close file descriptor *fd*.

   **Note:**

      This function is intended for low-level I/O and must be applied to a file
      descriptor as returned by `os.open` or `pipe`.  To close a "file
      object" returned by the built-in function `open` or by `popen` or
      `fdopen`, use its `io.IOBase.close` method.

**`closerange(fd_low, fd_high, /)`**

   Close all file descriptors from *fd_low* (inclusive) to *fd_high* (exclusive),
   ignoring errors. Equivalent to (but much faster than):

```python
for fd in range(fd_low, fd_high):
    try:
        os.close(fd)
    except OSError:
        pass
```

**`copy_file_range(src, dst, count, offset_src=None, offset_dst=None)`**

   Copy *count* bytes from file descriptor *src*, starting from offset
   *offset_src*, to file descriptor *dst*, starting from offset *offset_dst*.
   If *offset_src* is `None`, then *src* is read from the current position;
   respectively for *offset_dst*.

   In Linux kernel older than 5.3, the files pointed to by *src* and *dst*
   must reside in the same filesystem, otherwise an `OSError` is
   raised with `OSError.errno` set to `errno.EXDEV`.

   This copy is done without the additional cost of transferring data
   from the kernel to user space and then back into the kernel. Additionally,
   some filesystems could implement extra optimizations, such as the use of
   reflinks (i.e., two or more inodes that share pointers to the same
   copy-on-write disk blocks; supported file systems include btrfs and XFS)
   and server-side copy (in the case of NFS).

   The function copies bytes between two file descriptors. Text options, like
   the encoding and the line ending, are ignored.

   The return value is the amount of bytes copied. This could be less than the
   amount requested.

   **Note:**

      On Linux, `os.copy_file_range` should not be used for copying a
      range of a pseudo file from a special filesystem like procfs and sysfs.
      It will always copy no bytes and return 0 as if the file was empty
      because of a known Linux kernel issue.

   New in version 3.8

   Changed in version 3.16
      The function is now also available when Python is built against a libc
      that lacks `copy_file_range()`, such as glibc older than 2.27.

**`device_encoding(fd)`**

   Return a string describing the encoding of the device associated with *fd*
   if it is connected to a terminal; else return `None`.

   On Unix, if the `Python UTF-8 Mode` is enabled, return
   `'UTF-8'` rather than the device encoding.

   Changed in version 3.10
      On Unix, the function now implements the Python UTF-8 Mode.

**`dup(fd, /)`**

   Return a duplicate of file descriptor *fd*. The new file descriptor is
   `non-inheritable`.

   On Windows, when duplicating a standard stream (0: stdin, 1: stdout,
   2: stderr), the new file descriptor is `inheritable`.

   Changed in version 3.4
      The new file descriptor is now non-inheritable.

**`dup2(fd, fd2, inheritable=True)`**

   Duplicate file descriptor *fd* to *fd2*, closing the latter first if
   necessary. Return *fd2*. The new file descriptor is `inheritable` by default or non-inheritable if *inheritable*
   is `False`.

   Changed in version 3.4
      Add the optional *inheritable* parameter.

   Changed in version 3.7
      Return *fd2* on success. Previously, `None` was always returned.

**`fchmod(fd, mode)`**

   Change the mode of the file given by *fd* to the numeric *mode*.  See the
   docs for `chmod` for possible values of *mode*.  As of Python 3.3, this
   is equivalent to `os.chmod(fd, mode)`.

   Changed in version 3.13
      Added support on Windows.

**`fchown(fd, uid, gid)`**

   Change the owner and group id of the file given by *fd* to the numeric *uid*
   and *gid*.  To leave one of the ids unchanged, set it to -1.  See
   `chown`.  As of Python 3.3, this is equivalent to ``os.chown(fd, uid,
   gid)``.

**`fdatasync(fd)`**

   Force write of file with filedescriptor *fd* to disk. Does not force update of
   metadata.

**`fpathconf(fd, name, /)`**

   Return system configuration information relevant to an open file. *name*
   specifies the configuration value to retrieve; it may be a string which is the
   name of a defined system value; these names are specified in a number of
   standards (POSIX.1, Unix 95, Unix 98, and others).  Some platforms define
   additional names as well.  The names known to the host operating system are
   given in the `pathconf_names` dictionary.  For configuration variables not
   included in that mapping, passing an integer for *name* is also accepted.

   If *name* is a string and is not known, `ValueError` is raised.  If a
   specific value for *name* is not supported by the host system, even if it is
   included in `pathconf_names`, an `OSError` is raised with
   `errno.EINVAL` for the error number.

   As of Python 3.3, this is equivalent to `os.pathconf(fd, name)`.

**`fstat(fd)`**

   Get the status of the file descriptor *fd*. Return a `stat_result`
   object.

   As of Python 3.3, this is equivalent to `os.stat(fd)`.

   **See also:**

      The `.stat` function.

**`fstatvfs(fd, /)`**

   Return information about the filesystem containing the file associated with
   file descriptor *fd* in a `statvfs_result`, like `statvfs`.
   As of Python 3.3, this is equivalent to `os.statvfs(fd)`.

**`fsync(fd)`**

   Force write of file with filedescriptor *fd* to disk.  On Unix, this calls the
   native `fsync` function; on Windows, the MS `_commit` function.

   If you're starting with a buffered Python `file object` *f*, first do
   `f.flush()`, and then do `os.fsync(f.fileno())`, to ensure that all internal
   buffers associated with *f* are written to disk.

**`ftruncate(fd, length, /)`**

   Truncate the file corresponding to file descriptor *fd*, so that it is at
   most *length* bytes in size.  As of Python 3.3, this is equivalent to
   `os.truncate(fd, length)`.

   Changed in version 3.5
      Added support for Windows

**`get_blocking(fd, /)`**

   Get the blocking mode of the file descriptor: `False` if the
   `O_NONBLOCK` flag is set, `True` if the flag is cleared.

   See also `set_blocking` and `socket.socket.setblocking`.

   New in version 3.5

   Changed in version 3.12
      Added support for pipes on Windows.

**`grantpt(fd, /)`**

   Grant access to the slave pseudo-terminal device associated with the
   master pseudo-terminal device to which the file descriptor *fd* refers.
   The file descriptor *fd* is not closed upon failure.

   Calls the C standard library function `grantpt`.

   New in version 3.13

**`isatty(fd, /)`**

   Return `True` if the file descriptor *fd* is open and connected to a
   tty(-like) device, else `False`.

**`lockf(fd, cmd, len, /)`**

   Apply, test or remove a POSIX lock on an open file descriptor.
   *fd* is an open file descriptor.
   *cmd* specifies the command to use - one of `F_LOCK`, `F_TLOCK`,
   `F_ULOCK` or `F_TEST`.
   *len* specifies the section of the file to lock.

   New in version 3.3

**`F_LOCK`**

          F_TLOCK
          F_ULOCK
          F_TEST

   Flags that specify what action `lockf` will take.

   New in version 3.3

**`login_tty(fd, /)`**

   Prepare the tty of which fd is a file descriptor for a new login session.
   Make the calling process a session leader; make the tty the controlling tty,
   the stdin, the stdout, and the stderr of the calling process; close fd.

   New in version 3.11

**`lseek(fd, pos, whence, /)`**

   Set the current position of file descriptor *fd* to position *pos*, modified
   by *whence*, and return the new position in bytes relative to
   the start of the file.
   Valid values for *whence* are:

   * `SEEK_SET` or `0` -- set *pos* relative to the beginning of the file
   * `SEEK_CUR` or `1` -- set *pos* relative to the current file position
   * `SEEK_END` or `2` -- set *pos* relative to the end of the file
   * `SEEK_DATA` -- set *pos* to the next data location, relative to *pos*
   * `SEEK_HOLE` -- set *pos* to the next data hole, relative to *pos*

   Changed in version 3.3

      Add support for `SEEK_HOLE` and `SEEK_DATA`.

**`SEEK_SET`**

          SEEK_CUR
          SEEK_END

   Parameters to the `lseek` function and the `io.IOBase.seek`
   method on `file-like objects`,
   for whence to adjust the file position indicator.

   `SEEK_SET`
      Adjust the file position relative to the beginning of the file.
   `SEEK_CUR`
      Adjust the file position relative to the current file position.
   `SEEK_END`
      Adjust the file position relative to the end of the file.

   Their values are 0, 1, and 2, respectively.

**`SEEK_HOLE`**

          SEEK_DATA

   Parameters to the `lseek` function and the `io.IOBase.seek`
   method on `file-like objects`,
   for seeking file data and holes on sparsely allocated files.

   `SEEK_DATA`
      Adjust the file offset to the next location containing data,
      relative to the seek position.

   `SEEK_HOLE`
      Adjust the file offset to the next location containing a hole,
      relative to the seek position.
      A hole is defined as a sequence of zeros.

   **Note:**

      These operations only make sense for filesystems that support them.

   New in version 3.3

**`open(path, flags, mode=0o777, *, dir_fd=None)`**

   Open the file *path* and set various flags according to *flags* and possibly
   its mode according to *mode*.  When computing *mode*, the current umask value
   is first masked out.  Return the file descriptor for the newly opened file.
   The new file descriptor is `non-inheritable`.

   For a description of the flag and mode values, see the C run-time documentation;
   flag constants (like `O_RDONLY` and `O_WRONLY`) are defined in
   the `os` module.  In particular, on Windows adding
   `O_BINARY` is needed to open files in binary mode.

   This function can support `paths relative to directory descriptors` with the *dir_fd* parameter.

   Changed in version 3.4
      The new file descriptor is now non-inheritable.

   **Note:**

      This function is intended for low-level I/O.  For normal usage, use the
      built-in function `open`, which returns a `file object` with
      `io.BufferedIOBase.read` and `io.BufferedIOBase.write` methods.
      To wrap a file descriptor in a file object, use `fdopen`.

   Changed in version 3.3
      Added the *dir_fd* parameter.

   Changed in version 3.5
      If the system call is interrupted and the signal handler does not raise an
      exception, the function now retries the system call instead of raising an
      `InterruptedError` exception (see `475` for the rationale).

   Changed in version 3.6
      Accepts a `path-like object`.

The following constants are options for the *flags* parameter to the
`os.open` function.  They can be combined using the bitwise OR operator
`|`.  Some of them are not available on all platforms.  For descriptions of
their availability and use, consult the `open(2)` manual page on Unix
or [the MSDN](https://msdn.microsoft.com/en-us/library/z0kc8e3z.aspx) on Windows.

**`O_RDONLY`**

          O_WRONLY
          O_RDWR
          O_APPEND
          O_CREAT
          O_EXCL
          O_TRUNC

   The above constants are available on Unix and Windows.

**`O_DSYNC`**

          O_RSYNC
          O_SYNC
          O_NDELAY
          O_NONBLOCK
          O_NOCTTY
          O_CLOEXEC

   The above constants are only available on Unix.

   Changed in version 3.3
      Add `O_CLOEXEC` constant.

**`O_BINARY`**

          O_NOINHERIT
          O_SHORT_LIVED
          O_TEMPORARY
          O_RANDOM
          O_SEQUENTIAL
          O_TEXT

   The above constants are only available on Windows.

**`O_EVTONLY`**

          O_FSYNC
          O_SYMLINK
          O_NOFOLLOW_ANY

   The above constants are only available on macOS.

   Changed in version 3.10
      Add `O_EVTONLY`, `O_FSYNC`, `O_SYMLINK`
      and `O_NOFOLLOW_ANY` constants.

**`O_ASYNC`**

          O_DIRECT
          O_DIRECTORY
          O_NOFOLLOW
          O_NOATIME
          O_PATH
          O_TMPFILE
          O_SHLOCK
          O_EXLOCK

   The above constants are extensions and not present if they are not defined by
   the C library.

   Changed in version 3.4
      Add `O_PATH` on systems that support it.
      Add `O_TMPFILE`, only available on Linux Kernel 3.11
        or newer.

**`openpty()`**

   Open a new pseudo-terminal pair. Return a pair of file descriptors
   `(master, slave)` for the pty and the tty, respectively. The new file
   descriptors are `non-inheritable`. For a (slightly) more
   portable approach, use the `pty` module.

   Changed in version 3.4
      The new file descriptors are now non-inheritable.

**`pipe()`**

   Create a pipe.  Return a pair of file descriptors `(r, w)` usable for
   reading and writing, respectively. The new file descriptor is
   `non-inheritable`.

   Changed in version 3.4
      The new file descriptors are now non-inheritable.

**`pipe2(flags, /)`**

   Create a pipe with *flags* set atomically.
   *flags* can be constructed by ORing together one or more of these values:
   `O_NONBLOCK`, `O_CLOEXEC`.
   Return a pair of file descriptors `(r, w)` usable for reading and writing,
   respectively.

   New in version 3.3

**`posix_fallocate(fd, offset, len, /)`**

   Ensures that enough disk space is allocated for the file specified by *fd*
   starting from *offset* and continuing for *len* bytes.

   New in version 3.3

**`posix_fadvise(fd, offset, len, advice, /)`**

   Announces an intention to access data in a specific pattern thus allowing
   the kernel to make optimizations.
   The advice applies to the region of the file specified by *fd* starting at
   *offset* and continuing for *len* bytes.
   *advice* is one of `POSIX_FADV_NORMAL`, `POSIX_FADV_SEQUENTIAL`,
   `POSIX_FADV_RANDOM`, `POSIX_FADV_NOREUSE`,
   `POSIX_FADV_WILLNEED` or `POSIX_FADV_DONTNEED`.

   New in version 3.3

**`POSIX_FADV_NORMAL`**

          POSIX_FADV_SEQUENTIAL
          POSIX_FADV_RANDOM
          POSIX_FADV_NOREUSE
          POSIX_FADV_WILLNEED
          POSIX_FADV_DONTNEED

   Flags that can be used in *advice* in `posix_fadvise` that specify
   the access pattern that is likely to be used.

   New in version 3.3

**`pread(fd, n, offset, /)`**

   Read at most *n* bytes from file descriptor *fd* at a position of *offset*,
   leaving the file offset unchanged.

   Return a bytestring containing the bytes read. If the end of the file
   referred to by *fd* has been reached, an empty bytes object is returned.

   New in version 3.3

**`posix_openpt(oflag, /)`**

   Open and return a file descriptor for a master pseudo-terminal device.

   Calls the C standard library function `posix_openpt`. The *oflag*
   argument is used to set file status flags and file access modes as
   specified in the manual page of `posix_openpt` of your system.

   The returned file descriptor is `non-inheritable`.
   If the value `O_CLOEXEC` is available on the system, it is added to
   *oflag*.

   New in version 3.13

**`preadv(fd, buffers, offset, flags=0, /)`**

   Read from a file descriptor *fd* at a position of *offset* into mutable
   `bytes-like objects` *buffers*, leaving the file
   offset unchanged.  Transfer data into each buffer until it is full and then
   move on to the next buffer in the sequence to hold the rest of the data.

   The flags argument contains a bitwise OR of zero or more of the following
   flags:

   - `RWF_HIPRI`
   - `RWF_NOWAIT`
   - `RWF_DONTCACHE`

   Return the total number of bytes actually read which can be less than the
   total capacity of all the objects.

   The operating system may set a limit (`sysconf` value
   `'SC_IOV_MAX'`) on the number of buffers that can be used.

   Combine the functionality of `os.readv` and `os.pread`.

   New in version 3.7

**`RWF_NOWAIT`**

   Do not wait for data which is not immediately available. If this flag is
   specified, the system call will return instantly if it would have to read
   data from the backing storage or wait for a lock.

   If some data was successfully read, it will return the number of bytes read.
   If no bytes were read, it will return `-1` and set errno to
   `errno.EAGAIN`.

   New in version 3.7

**`RWF_HIPRI`**

   High priority read/write. Allows block-based filesystems to use polling
   of the device, which provides lower latency, but may use additional
   resources.

   Currently, on Linux, this feature is usable only on a file descriptor opened
   using the `O_DIRECT` flag.

   New in version 3.7

**`RWF_DONTCACHE`**

   Use uncached buffered IO.

   New in version 3.15

**`RWF_ATOMIC`**

   Write data atomically. Requires alignment to the device's atomic write unit.

   New in version 3.15

**`ptsname(fd, /)`**

   Return the name of the slave pseudo-terminal device associated with the
   master pseudo-terminal device to which the file descriptor *fd* refers.
   The file descriptor *fd* is not closed upon failure.

   Calls the reentrant C standard library function `ptsname_r` if
   it is available; otherwise, the C standard library function
   `ptsname`, which is not guaranteed to be thread-safe, is called.

   New in version 3.13

**`pwrite(fd, str, offset, /)`**

   Write the bytestring in *str* to file descriptor *fd* at position of
   *offset*, leaving the file offset unchanged.

   Return the number of bytes actually written.

   New in version 3.3

**`pwritev(fd, buffers, offset, flags=0, /)`**

   Write the *buffers* contents to file descriptor *fd* at an offset *offset*,
   leaving the file offset unchanged.  *buffers* must be a sequence of
   `bytes-like objects`. Buffers are processed in
   array order. Entire contents of the first buffer is written before
   proceeding to the second, and so on.

   The flags argument contains a bitwise OR of zero or more of the following
   flags:

   - `RWF_DSYNC`
   - `RWF_SYNC`
   - `RWF_APPEND`
   - `RWF_DONTCACHE`
   - `RWF_ATOMIC`
   - `RWF_NOSIGNAL`

   Return the total number of bytes actually written.

   The operating system may set a limit (`sysconf` value
   `'SC_IOV_MAX'`) on the number of buffers that can be used.

   Combine the functionality of `os.writev` and `os.pwrite`.

   New in version 3.7

**`RWF_DSYNC`**

   Provide a per-write equivalent of the `O_DSYNC` `os.open` flag.
   This flag effect applies only to the data range written by the system call.

   New in version 3.7

**`RWF_SYNC`**

   Provide a per-write equivalent of the `O_SYNC` `os.open` flag.
   This flag effect applies only to the data range written by the system call.

   New in version 3.7

**`RWF_APPEND`**

   Provide a per-write equivalent of the `O_APPEND` `os.open`
   flag. This flag is meaningful only for `os.pwritev`, and its
   effect applies only to the data range written by the system call. The
   *offset* argument does not affect the write operation; the data is always
   appended to the end of the file. However, if the *offset* argument is
   `-1`, the current file *offset* is updated.

   New in version 3.10

**`RWF_NOSIGNAL`**

   Prevent pipe and socket writes from raising `signal.SIGPIPE`.
   This flag is meaningful only for `os.pwritev`.

   New in version 3.16

**`read(fd, n, /)`**

   Read at most *n* bytes from file descriptor *fd*.

   Return a bytestring containing the bytes read. If the end of the file
   referred to by *fd* has been reached, an empty bytes object is returned.

   **Note:**

      This function is intended for low-level I/O and must be applied to a file
      descriptor as returned by `os.open` or `pipe`.  To read a
      "file object" returned by the built-in function `open` or by
      `popen` or `fdopen`, or `sys.stdin`, use its
      `io.TextIOBase.read` or `io.IOBase.readline` methods.

   Changed in version 3.5
      If the system call is interrupted and the signal handler does not raise an
      exception, the function now retries the system call instead of raising an
      `InterruptedError` exception (see `475` for the rationale).

**`readinto(fd, buffer, /)`**

   Read from a file descriptor *fd* into a mutable
   `buffer object` *buffer*.

   The *buffer* should be mutable and `bytes-like`. On
   success, returns the number of bytes read. Less bytes may be read than the
   size of the buffer. The underlying system call will be retried when
   interrupted by a signal, unless the signal handler raises an exception.
   Other errors will not be retried and an error will be raised.

   Returns 0 if *fd* is at end of file or if the provided *buffer* has
   length 0 (which can be used to check for errors without reading data).
   Never returns negative.

   **Note:**

      This function is intended for low-level I/O and must be applied to a file
      descriptor as returned by `os.open` or `os.pipe`.  To read a
      "file object" returned by the built-in function `open`, or
      `sys.stdin`, use its member functions, for example
      `io.BufferedIOBase.readinto`, `io.BufferedIOBase.read`, or
      `io.TextIOBase.read`

   New in version 3.14

**`sendfile(out_fd, in_fd, offset, count)`**

              sendfile(out_fd, in_fd, offset, count, headers=(), trailers=(), flags=0)

   Copy *count* bytes from file descriptor *in_fd* to file descriptor *out_fd*
   starting at *offset*.
   Return the number of bytes sent. When EOF is reached return `0`.

   The first function notation is supported by all platforms that define
   `sendfile`.

   On Linux, if *offset* is given as `None`, the bytes are read from the
   current position of *in_fd* and the position of *in_fd* is updated.

   The second case may be used on macOS and FreeBSD where *headers* and
   *trailers* are arbitrary sequences of buffers that are written before and
   after the data from *in_fd* is written. It returns the same as the first case.

   On macOS and FreeBSD, a value of `0` for *count* specifies to send until
   the end of *in_fd* is reached.

   All platforms support sockets as *out_fd* file descriptor, and some platforms
   allow other types (e.g. regular file, pipe) as well.

   Cross-platform applications should not use *headers*, *trailers* and *flags*
   arguments.

   **Note:**

      For a higher-level wrapper of `sendfile`, see
      `socket.socket.sendfile`.

   New in version 3.3

   Changed in version 3.9
      Parameters *out* and *in* was renamed to *out_fd* and *in_fd*.

**`SF_NODISKIO`**

          SF_MNOWAIT
          SF_SYNC

   Parameters to the `sendfile` function, if the implementation supports
   them.

   New in version 3.3

**`SF_NOCACHE`**

   Parameter to the `sendfile` function, if the implementation supports
   it. The data won't be cached in the virtual memory and will be freed afterwards.

   New in version 3.11

**`set_blocking(fd, blocking, /)`**

   Set the blocking mode of the specified file descriptor. Set the
   `O_NONBLOCK` flag if blocking is `False`, clear the flag otherwise.

   See also `get_blocking` and `socket.socket.setblocking`.

   New in version 3.5

   Changed in version 3.12
      Added support for pipes on Windows.

**`splice(src, dst, count, offset_src=None, offset_dst=None, flags=0)`**

   Transfer *count* bytes from file descriptor *src*, starting from offset
   *offset_src*, to file descriptor *dst*, starting from offset *offset_dst*.

   The splicing behaviour can be modified by specifying a *flags* value.
   Any of the following variables may used, combined using bitwise OR
   (the `|` operator):

   * If `SPLICE_F_MOVE` is specified,
     the kernel is asked to move pages instead of copying,
     but pages may still be copied if the kernel cannot move the pages from the pipe.

   * If `SPLICE_F_NONBLOCK` is specified,
     the kernel is asked to not block on I/O.
     This makes the splice pipe operations nonblocking,
     but splice may nevertheless block because the spliced file descriptors may block.

   * If `SPLICE_F_MORE` is specified,
     it hints to the kernel that more data will be coming in a subsequent splice.

   At least one of the file descriptors must refer to a pipe. If *offset_src*
   is `None`, then *src* is read from the current position; respectively for
   *offset_dst*. The offset associated to the file descriptor that refers to a
   pipe must be `None`. The files pointed to by *src* and *dst* must reside in
   the same filesystem, otherwise an `OSError` is raised with
   `OSError.errno` set to `errno.EXDEV`.

   This copy is done without the additional cost of transferring data
   from the kernel to user space and then back into the kernel. Additionally,
   some filesystems could implement extra optimizations. The copy is done as if
   both files are opened as binary.

   Upon successful completion, returns the number of bytes spliced to or from
   the pipe. A return value of 0 means end of input. If *src* refers to a
   pipe, then this means that there was no data to transfer, and it would not
   make sense to block because there are no writers connected to the write end
   of the pipe.

   **See also:** The `splice(2)` man page.

   New in version 3.10

**`SPLICE_F_MOVE`**

          SPLICE_F_NONBLOCK
          SPLICE_F_MORE

   New in version 3.10

**`readv(fd, buffers, /)`**

   Read from a file descriptor *fd* into a number of mutable `bytes-like
   objects` *buffers*. Transfer data into each buffer until
   it is full and then move on to the next buffer in the sequence to hold the
   rest of the data.

   Return the total number of bytes actually read which can be less than the
   total capacity of all the objects.

   The operating system may set a limit (`sysconf` value
   `'SC_IOV_MAX'`) on the number of buffers that can be used.

   New in version 3.3

**`tcgetpgrp(fd, /)`**

   Return the process group associated with the terminal given by *fd* (an open
   file descriptor as returned by `os.open`).

**`tcsetpgrp(fd, pg, /)`**

   Set the process group associated with the terminal given by *fd* (an open file
   descriptor as returned by `os.open`) to *pg*.

**`ttyname(fd, /)`**

   Return a string which specifies the terminal device associated with
   file descriptor *fd*.  If *fd* is not associated with a terminal device, an
   exception is raised.

**`unlockpt(fd, /)`**

   Unlock the slave pseudo-terminal device associated with the master
   pseudo-terminal device to which the file descriptor *fd* refers.
   The file descriptor *fd* is not closed upon failure.

   Calls the C standard library function `unlockpt`.

   New in version 3.13

**`write(fd, str, /)`**

   Write the bytestring in *str* to file descriptor *fd*.

   Return the number of bytes actually written.

   **Note:**

      This function is intended for low-level I/O and must be applied to a file
      descriptor as returned by `os.open` or `pipe`.  To write a "file
      object" returned by the built-in function `open` or by `popen` or
      `fdopen`, or `sys.stdout` or `sys.stderr`, use its
      `io.TextIOBase.write` method.

   Changed in version 3.5
      If the system call is interrupted and the signal handler does not raise an
      exception, the function now retries the system call instead of raising an
      `InterruptedError` exception (see `475` for the rationale).

**`writev(fd, buffers, /)`**

   Write the contents of *buffers* to file descriptor *fd*. *buffers* must be
   a sequence of `bytes-like objects`. Buffers are
   processed in array order. Entire contents of the first buffer is written
   before proceeding to the second, and so on.

   Returns the total number of bytes actually written.

   The operating system may set a limit (`sysconf` value
   `'SC_IOV_MAX'`) on the number of buffers that can be used.

   New in version 3.3

### Querying the size of a terminal

New in version 3.3

**`get_terminal_size(fd=STDOUT_FILENO, /)`**

   Return the size of the terminal window as `(columns, lines)`,
   tuple of type `terminal_size`.

   The optional argument `fd` (default `STDOUT_FILENO`, or standard
   output) specifies which file descriptor should be queried.

   If the file descriptor is not connected to a terminal, an `OSError`
   is raised.

   `shutil.get_terminal_size` is the high-level function which
   should normally be used, `os.get_terminal_size` is the low-level
   implementation.

**`terminal_size`**

   A subclass of tuple, holding `(columns, lines)` of the terminal window size.

   **`columns`**

      Width of the terminal window in characters.

   **`lines`**

      Height of the terminal window in characters.

### Inheritance of File Descriptors

New in version 3.4

A file descriptor has an "inheritable" flag which indicates if the file descriptor
can be inherited by child processes.  Since Python 3.4, file descriptors
created by Python are non-inheritable by default.

On UNIX, non-inheritable file descriptors are closed in child processes at the
execution of a new program, other file descriptors are inherited. Note that
non-inheritable file descriptors are still *inherited* by child processes on `os.fork`.

On Windows, non-inheritable handles and file descriptors are closed in child
processes, except for standard streams (file descriptors 0, 1 and 2: stdin, stdout
and stderr), which are always inherited.  Using `spawn\*` functions,
all inheritable handles and all inheritable file descriptors are inherited.
Using the `subprocess` module, all file descriptors except standard
streams are closed, and inheritable handles are only inherited if the
*close_fds* parameter is `False`.

On WebAssembly platforms, the file descriptor cannot be modified.

**`get_inheritable(fd, /)`**

   Get the "inheritable" flag of the specified file descriptor (a boolean).

**`set_inheritable(fd, inheritable, /)`**

   Set the "inheritable" flag of the specified file descriptor.

**`get_handle_inheritable(handle, /)`**

   Get the "inheritable" flag of the specified handle (a boolean).

**`set_handle_inheritable(handle, inheritable, /)`**

   Set the "inheritable" flag of the specified handle.

---
Source: Python documentation, https://docs.python.org/3/library/os.html. Licence: PSF License 2, examples 0BSD.
