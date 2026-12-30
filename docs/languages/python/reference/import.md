# The import system

Python code in one `module` gains access to the code in another module
by the process of `importing` it.  The `import` statement is
the most common way of invoking the import machinery, but it is not the only
way.  Functions such as `importlib.import_module` and built-in
`__import__` can also be used to invoke the import machinery.

An eager `import` statement performs two operations.
It searches for the named module, then binds the result to a name in the local
scope. The search operation of the `import` statement is defined as
a call to the `__import__` function, with the appropriate arguments.
The return value of `__import__` is used to perform the name
binding operation of the `import` statement.  See the
`import` statement for the exact details of that name binding
operation.

A direct call to `__import__` performs only the module search and, if
found, the module creation operation.  While certain side-effects may occur,
such as the importing of parent packages, and the updating of various caches
(including `sys.modules`), only the `import` statement performs
a name binding operation.

When an eager `import` statement executes, Python calls the standard
built-in `__import__` function. Other mechanisms for invoking the
import system (such as `importlib.import_module`) may choose to bypass
`__import__` and use their own solutions to implement import semantics.

When a module is first imported, Python searches for the module and if found,
it creates a module object [#fnmo]_, initializing it.  If the named module
cannot be found, a `ModuleNotFoundError` is raised.  Python implements various
strategies to search for the named module when the import machinery is
invoked.  These strategies can be modified and extended by using various hooks
described in the sections below.

Changed in version 3.3
   The import system has been updated to fully implement the second phase
   of `302`. There is no longer any implicit import machinery - the full
   import system is exposed through `sys.meta_path`. In addition,
   native namespace package support has been implemented (see `420`).

With `lazy imports`, an import statement can bind a proxy
before the module search and execution occur. The first use of the imported
name resolves the proxy through the import system.
The sections below describe the module search and execution at that point.
Direct calls to `__import__` and `importlib.import_module`
remain eager in both lazy import modes.

---
Source: Python documentation, https://docs.python.org/3/reference/import.html. Licence: PSF License 2, examples 0BSD.
