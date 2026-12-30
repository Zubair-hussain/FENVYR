# venv --- Creation of virtual environments: Creating virtual environments

`Virtual environments` are created by executing the `venv`
module:

```shell
python -m venv /path/to/new/virtual/environment
```

This creates the target directory (including parent directories as needed)
and places a `pyvenv.cfg` file in it with a `home` key
pointing to the Python installation from which the command was run.
It also creates a `bin` (or `Scripts` on Windows) subdirectory
containing a copy or symlink of the Python executable
(as appropriate for the platform or arguments used at environment creation time).
It also creates a `lib/pythonX.Y/site-packages` subdirectory
(on Windows, this is `Lib\\site-packages`).
If an existing directory is specified, it will be re-used.
Reusing an existing directory does not leave it unchanged: `venv` may create,
update, or replace files in the target directory. Use a dedicated directory for
the virtual environment, and avoid placing project files directly inside it.

Changed in version 3.5
   The use of `venv` is now recommended for creating virtual environments.

   `pyvenv` was the recommended tool for creating virtual environments
   for Python 3.3 and 3.4, and replaced in 3.5 by executing `venv` directly.

On Windows, invoke the `venv` command as follows:

```ps1con
PS> python -m venv C:\path\to\new\virtual\environment
```

The command, if run with `-h`, will show the available options:

```python
usage: venv [-h] [--system-site-packages] [--symlinks | --copies] [--clear]
            [--upgrade] [--without-pip] [--prompt PROMPT] [--upgrade-deps]
            [--without-scm-ignore-files]
            ENV_DIR [ENV_DIR ...]

Creates virtual Python environments in one or more target directories.

Once an environment has been created, you may wish to activate it, e.g. by
sourcing an activate script in its bin directory.
```

**`ENV_DIR`**

   A required argument specifying the directory to create the environment in.

**`--system-site-packages`**

   Give the virtual environment access to the system site-packages directory.

**`--symlinks`**

   Try to use symlinks rather than copies, when symlinks are not the default for the platform.

**`--copies`**

   Try to use copies rather than symlinks, even when symlinks are the default for the platform.

**`--clear`**

   Delete all contents of the environment directory if it already exists,
   including files that were not created by `venv`,
   before environment creation.

**`--upgrade`**

   Upgrade the environment directory to use this version of Python, assuming Python has been upgraded in-place.

**`--without-pip`**

   Skips installing or upgrading pip in the virtual environment (pip is bootstrapped by default).

**`--prompt <PROMPT>`**

   Provides an alternative prompt prefix for this environment.

**`--upgrade-deps`**

   Upgrade core dependencies (pip) to the latest version in PyPI.

**`--without-scm-ignore-files`**

   Skips adding SCM ignore files to the environment directory (Git is supported by default).

Changed in version 3.4
   Installs pip by default, added the `--without-pip`  and `--copies`
   options.

Changed in version 3.4
   In earlier versions, if the target directory already existed, an error was
   raised, unless the `--clear` or `--upgrade` option was provided.

Changed in version 3.9
   Add `--upgrade-deps` option to upgrade pip + setuptools to the latest on PyPI.

Changed in version 3.12

   `setuptools` is no longer a core venv dependency.

Changed in version 3.13

   Added the `--without-scm-ignore-files` option.
Changed in version 3.13
   `venv` now creates a `.gitignore` file for Git by default.

**Note:**
   While symlinks are supported on Windows, they are not recommended. Of
   particular note is that double-clicking `python.exe` in File Explorer
   will resolve the symlink eagerly and ignore the virtual environment.

**Note:**
   On Microsoft Windows, it may be required to enable the `Activate.ps1`
   script by setting the execution policy for the user. You can do this by
   issuing the following PowerShell command:

```powershell
PS C:\> Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
```

   See [About Execution Policies](https://go.microsoft.com/fwlink/?LinkID=135170)
   for more information.

The created `pyvenv.cfg` file also includes the
`include-system-site-packages` key, set to `true` if `venv` is
run with the `--system-site-packages` option, `false` otherwise.

Unless the `--without-pip` option is given, `ensurepip` will be
invoked to bootstrap `pip` into the virtual environment.

Multiple paths can be given to `venv`, in which case an identical virtual
environment will be created, according to the given options, at each provided
path.

---
Source: Python documentation, https://docs.python.org/3/library/venv.html. Licence: PSF License 2, examples 0BSD.
