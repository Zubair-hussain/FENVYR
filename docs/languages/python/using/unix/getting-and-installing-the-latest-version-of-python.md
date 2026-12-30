# Using Python on Unix platforms: Getting and installing the latest version of Python

### On Linux

Python comes preinstalled on most Linux distributions, and is available as a
package on all others.  However there are certain features you might want to use
that are not available on your distro's package.  You can compile the
latest version of Python from source.

In the event that the latest version of Python doesn't come preinstalled and isn't
in the repositories as well, you can make packages for your own distro.  Have a
look at the following links:

**See also:**

   https://www.debian.org/doc/manuals/maint-guide/first.en.html
      for Debian users
   https://en.opensuse.org/Portal:Packaging
      for OpenSuse users
   https://docs.fedoraproject.org/en-US/package-maintainers/Packaging_Tutorial_GNU_Hello/
      for Fedora users
   https://slackbook.org/html/package-management-making-packages.html
      for Slackware users

#### Installing IDLE

In some cases, IDLE might not be included in your Python installation.

* For Debian and Ubuntu users:

```python
sudo apt update
sudo apt install idle
```

* For Fedora, RHEL, and CentOS users:

```python
sudo dnf install python3-idle
```

* For SUSE and OpenSUSE users:

```python
sudo zypper install python3-idle
```

* For Alpine Linux users:

```python
sudo apk add python3-idle
```

### On FreeBSD and OpenBSD

* FreeBSD users, to add the package use:

```python
pkg install python3
```

* OpenBSD users, to add the package use:

```python
   pkg_add -r python

   pkg_add ftp://ftp.openbsd.org/pub/OpenBSD/4.2/packages/<insert your architecture here>/python-<version>.tgz

For example i386 users get the 2.5.1 version of Python using::

   pkg_add ftp://ftp.openbsd.org/pub/OpenBSD/4.2/packages/i386/python-2.5.1p2.tgz
```

---
Source: Python documentation, https://docs.python.org/3/using/unix.html. Licence: PSF License 2, examples 0BSD.
