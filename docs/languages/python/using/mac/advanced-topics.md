# Using Python on macOS: Advanced topics

### Installing free-threaded binaries

New in version 3.13

Changed in version 3.15
   Free-threading support is now installed by default.

The `python.org` `Python for macOS`
installer package installs, by default, an additional build of
Python version that supports `free threading`
(running with the `global interpreter lock` disabled).
Check the release page on `python.org` for possible updated information.

The free-threaded mode is working and continues to be improved, but
there is some additional overhead in single-threaded workloads compared
to the regular build. Additionally, third-party packages, in particular ones
with an `extension module`, may not be ready for use in a
free-threaded build, and will re-enable the `GIL`.
As of Python 3.15, free-threading support is installed by default.
It is packaged as a separate install option, which can be deselected
by clicking the **Customize** button on the **Installation Type**
step of the installer as described above.

If the box next to the **Free-threaded Python** package name is checked
(as it is by default),
a separate `PythonT.framework` will also be installed
alongside the normal `Python.framework` in `/Library/Frameworks`.
This configuration allows a free-threaded Python version build to co-exist
on your system with a traditional (GIL only) Python version build with
minimal risk while installing or testing. This installation layout may
change in future releases.

Known cautions and limitations:

- The **UNIX command-line tools** package, which is selected by default,
  will install links in `/usr/local/bin` for python_x_dot_y_t_literal,
  the free-threaded interpreter, and python_x_dot_y_t_literal_config,
  a configuration utility which may be useful for package builders.
  Since `/usr/local/bin` is typically included in your shell `PATH`,
  in most cases no changes to your `PATH` environment variable should
  be needed to use python_x_dot_y_t_literal.

- For this release, the **Shell profile updater** package and the
  `Update Shell Profile.command` in applications_python_version_literal
  do not support the free-threaded package.

- The free-threaded build and the traditional build have separate search
  paths and separate `site-packages` directories so, by default,
  if you need a package available in both builds, it may need to be installed in both.
  The free-threaded package will install a separate instance of `pip` for use
  with python_x_dot_y_t_literal.

  - To install a package using `pip` without a `venv`:

       python\ version\ t -m pip install <package_name>

- When working with multiple Python environments, it is usually safest and easiest
  to `create and use virtual environments`.
  This can avoid possible command name conflicts and confusion about which Python is in use:

     python\ version\ t -m venv <venv_name>

  then `activate`.

- To run a free-threaded version of IDLE:

     python\ version\ t -m idlelib

- The interpreters in both builds respond to the same
  `PYTHON environment variables`
  which may have unexpected results, for example, if you have `PYTHONPATH`
  set in a shell profile. If necessary, there are
  `command line options` like `-E`
  to ignore these environment variables.

- The free-threaded build links to the third-party shared libraries,
  such as `OpenSSL` and `Tk`, installed in the traditional framework.
  This means that both builds also share one set of trust certificates
  as installed by the `Install Certificates.command` script,
  thus it only needs to be run once.

- If you cannot depend on the link in `/usr/local/bin` pointing to the
  `python.org` free-threaded python_x_dot_y_t_literal (for example, if you want
  to install your own version there or some other distribution does),
  you can explicitly set your shell `PATH` environment variable to
  include the `PythonT` framework `bin` directory:

     export PATH="/Library/Frameworks/PythonT.framework/Versions/\ version\ /bin":"$PATH"

  The traditional framework installation by default does something similar,
  except for `Python.framework`. Be aware that having both framework `bin`
  directories in `PATH` can lead to confusion if there are duplicate names
  like python_x_dot_y_literal in both; which one is actually used depends on the order
  they appear in `PATH`. The `which python3.x` or `which python3.xt`
  commands can show which path is being used. Using virtual environments
  can help avoid such ambiguities. Another option might be to create
  a shell `alias` to the desired interpreter, like:

     alias py\ version\ ="/Library/Frameworks/Python.framework/Versions/\ version\ /bin/python\ version\ "
     alias py\ version\ t="/Library/Frameworks/PythonT.framework/Versions/\ version\ /bin/python\ version\ t"

### Installing using the command line

If you want to use automation to install the `python.org` installer package
(rather than by using the familiar macOS `Installer` GUI app),
the macOS command line `installer` utility lets you select non-default
options, too. If you are not familiar with `installer`, it can be
somewhat cryptic (see `man installer` for more information).
As an example, the following shell snippet shows one way to do it,
using the x_dot_y_b2_literal release and deselecting the free-threaded
interpreter option:

    RELEASE="python-\ version\ .0b2-macos11.pkg"

    # download installer pkg
    curl -O \https://www.python.org/ftp/python/\ version\ .0/${RELEASE}

    # create installer choicechanges to customize the install:
    #    disable the PythonTFramework-\ version\  package
    #    while accepting the other defaults (install all other packages)
    cat > ./choicechanges.plist <<EOF
    <?xml version="1.0" encoding="UTF-8"?>
    <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "\http://www.apple.com/DTDs/PropertyList-1.0.dtd">
    <plist version="1.0">
    <array>
            <dict>
                    <key>attributeSetting</key>
                    <integer>0</integer>
                    <key>choiceAttribute</key>
                    <string>selected</string>
                    <key>choiceIdentifier</key>
                    <string>org.python.Python.PythonTFramework-\ version\ </string>
            </dict>
    </array>
    </plist>
    EOF

    sudo installer -pkg ./${RELEASE} -applyChoiceChangesXML ./choicechanges.plist -target /

After a default install, you can test that both builds are available with something like:

    $ # test that the free-threaded interpreter was installed if the Unix Command Tools package was enabled
    $ /usr/local/bin/python\ version\ t -VV
    Python \ version\ .0b2 free-threading build (v\ version\ .0b2:3a83b172af, Jun  5 2024, 12:57:31) [Clang 15.0.0 (clang-1500.3.9.4)]
    $ #    and the traditional interpreter
    $ /usr/local/bin/python\ version\  -VV
    Python \ version\ .0b2 (v\ version\ .0b2:3a83b172af, Jun  5 2024, 12:50:24) [Clang 15.0.0 (clang-1500.3.9.4)]
    $ # test that they are also available without the prefix if /usr/local/bin is on $PATH
    $ python\ version\ t -VV
    Python \ version\ .0b2 free-threading build (v\ version\ .0b2:3a83b172af, Jun  5 2024, 12:57:31) [Clang 15.0.0 (clang-1500.3.9.4)]
    $ python\ version\  -VV
    Python \ version\ .0b2 (v\ version\ .0b2:3a83b172af, Jun  5 2024, 12:50:24) [Clang 15.0.0 (clang-1500.3.9.4)]

**Note:**

   Current `python.org` installers only install to fixed locations like
   `/Library/Frameworks/`, `/Applications`, and `/usr/local/bin`.
   You cannot use the `installer` `-domain` option to install to
   other locations.

### Distributing Python applications

A range of tools exist for converting your Python code into a standalone
distributable application:

* `py2app`: Supports creating macOS `.app`
  bundles from a Python project.

* [Briefcase](https://briefcase.readthedocs.io): Part of the [BeeWare Project](https://beeware.org); a cross-platform packaging tool that supports
  creation of `.app` bundles on macOS, as well as managing signing and
  notarization.

* [PyInstaller](https://pyinstaller.org/): A cross-platform packaging tool that creates
  a single file or folder as a distributable artifact.

### App Store compliance

Apps submitted for distribution through the macOS App Store must pass Apple's
app review process. This process includes a set of automated validation rules
that inspect the submitted application bundle for problematic code.

The Python standard library contains some code that is known to violate these
automated rules. While these violations appear to be false positives, Apple's
review rules cannot be challenged. Therefore, it is necessary to modify the
Python standard library for an app to pass App Store review.

The Python source tree contains
`a patch file` that will remove
all code that is known to cause issues with the App Store review process. This
patch is applied automatically when CPython is configured with the

This patch is not normally required to use CPython on a Mac; nor is it required
if you are distributing an app *outside* the macOS App Store. It is *only*
required if you are using the macOS App Store as a distribution channel.

---
Source: Python documentation, https://docs.python.org/3/using/mac.html. Licence: PSF License 2, examples 0BSD.
