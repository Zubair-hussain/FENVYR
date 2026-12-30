# zipapp --- Manage executable Python zip archives: Creating Standalone Applications with zipapp

Using the `zipapp` module, it is possible to create self-contained Python
programs, which can be distributed to end users who only need to have a
suitable version of Python installed on their system.  The key to doing this
is to bundle all of the application's dependencies into the archive, along
with the application code.

The steps to create a standalone archive are as follows:

1. Create your application in a directory as normal, so you have a `myapp`
   directory containing a `__main__.py` file, and any supporting application
   code.

2. Install all of your application's dependencies into the `myapp` directory,
   using pip:

```shell-session
$ python -m pip install -r requirements.txt --target myapp
```

   (this assumes you have your project requirements in a `requirements.txt`
   file - if not, you can just list the dependencies manually on the pip command
   line).

3. Package the application using:

```shell-session
$ python -m zipapp -p "interpreter" myapp
```

This will produce a standalone executable, which can be run on any machine with
the appropriate interpreter available. See `zipapp-specifying-the-interpreter`
for details. It can be shipped to users as a single file.

On Unix, the `myapp.pyz` file is executable as it stands.  You can rename the
file to remove the `.pyz` extension if you prefer a "plain" command name.  On
Windows, the `myapp.pyz[w]` file is executable by virtue of the fact that
the Python interpreter registers the `.pyz` and `.pyzw` file extensions
when installed.

### Caveats

If your application depends on a package that includes a C extension, that
package cannot be run from a zip file (this is an OS limitation, as executable
code must be present in the filesystem for the OS loader to load it). In this
case, you can exclude that dependency from the zipfile, and either require
your users to have it installed, or ship it alongside your zipfile and add code
to your `__main__.py` to include the directory containing the unzipped
module in `sys.path`. In this case, you will need to make sure to ship
appropriate binaries for your target architecture(s) (and potentially pick the
correct version to add to `sys.path` at runtime, based on the user's machine).

---
Source: Python documentation, https://docs.python.org/3/library/zipapp.html. Licence: PSF License 2, examples 0BSD.
