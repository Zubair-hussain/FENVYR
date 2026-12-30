# Interpreter initialization and finalization: Before Python initialization

In an application embedding Python, the `Py_Initialize` function must
be called before using any other Python/C API functions; with the exception of
a few functions.

The following functions can be safely called before Python is initialized:

* Functions that initialize the interpreter:

  * `Py_Initialize`
  * `Py_InitializeEx`
  * `Py_InitializeFromConfig`
  * `Py_BytesMain`
  * `Py_Main`
  * the runtime pre-initialization functions covered in `init-config`

* Configuration functions:

  * `PyImport_AppendInittab`
  * `PyImport_ExtendInittab`
  * `PyInitFrozenExtensions`
  * `PyMem_SetAllocator`
  * `PyMem_SetupDebugHooks`
  * `PyObject_SetArenaAllocator`
  * the configuration functions covered in `init-config`

* Informative functions:

  * `Py_IsInitialized`
  * `PyMem_GetAllocator`
  * `PyObject_GetArenaAllocator`
  * `Py_GetBuildInfo`
  * `Py_GetCompiler`
  * `Py_GetCopyright`
  * `Py_GetPlatform`
  * `Py_GetVersion`

* Utilities:

  * `Py_DecodeLocale`
  * the status reporting and utility functions covered in `init-config`

* Memory allocators:

  * `PyMem_RawMalloc`
  * `PyMem_RawRealloc`
  * `PyMem_RawCalloc`
  * `PyMem_RawFree`

* Synchronization:

  * `PyMutex_Lock`
  * `PyMutex_Unlock`

**Note:**

   Despite their apparent similarity to some of the functions listed above,
   the following functions **should not be called** before the interpreter has
   been initialized: `Py_EncodeLocale`, and `Py_RunMain`.

---
Source: Python documentation, https://docs.python.org/3/c-api/interp-lifecycle.html. Licence: PSF License 2, examples 0BSD.
