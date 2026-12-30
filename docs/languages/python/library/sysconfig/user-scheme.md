# sysconfig --- Provide access to Python's configuration information: User scheme

This scheme is designed to be the most convenient solution for users that don't
have write permission to the global site-packages directory or don't want to
install into it.

Files will be installed into subdirectories of `site.USER_BASE` (written
as `{userbase}` hereafter).  This scheme installs pure Python modules and
extension modules in the same location (also known as `site.USER_SITE`).

### `posix_user`

============== ===========================================================
Path           Installation directory
============== ===========================================================
*stdlib*       `{userbase}/lib/python{X.Y}`
*platstdlib*   `{userbase}/lib/python{X.Y}`
*platlib*      `{userbase}/lib/python{X.Y}/site-packages`
*purelib*      `{userbase}/lib/python{X.Y}/site-packages`
*include*      `{userbase}/include/python{X.Y}`
*scripts*      `{userbase}/bin`
*data*         `{userbase}`
============== ===========================================================

### `nt_user`

============== ===========================================================
Path           Installation directory
============== ===========================================================
*stdlib*       `{userbase}\\Python{XY}`
*platstdlib*   `{userbase}\\Python{XY}`
*platlib*      `{userbase}\\Python{XY}\\site-packages`
*purelib*      `{userbase}\\Python{XY}\\site-packages`
*include*      `{userbase}\\Python{XY}\\Include`
*scripts*      `{userbase}\\Python{XY}\\Scripts`
*data*         `{userbase}`
============== ===========================================================

### `osx_framework_user`

============== ===========================================================
Path           Installation directory
============== ===========================================================
*stdlib*       `{userbase}/lib/python`
*platstdlib*   `{userbase}/lib/python`
*platlib*      `{userbase}/lib/python/site-packages`
*purelib*      `{userbase}/lib/python/site-packages`
*include*      `{userbase}/include/python{X.Y}`
*scripts*      `{userbase}/bin`
*data*         `{userbase}`
============== ===========================================================

---
Source: Python documentation, https://docs.python.org/3/library/sysconfig.html. Licence: PSF License 2, examples 0BSD.
