# ThreadSanitizer: Limitations

- ThreadSanitizer uses more real memory than a native run. At the default
  settings the memory overhead is 5x plus 1Mb per each thread. Settings with 3x
  (less accurate analysis) and 9x (more accurate analysis) overhead are also
  available.

- ThreadSanitizer maps (but does not reserve) a lot of virtual address space.
  This means that tools like `ulimit` may not work as usually expected.

- Libc/libstdc++ static linking is not supported.

- Non-position-independent executables are not supported. Therefore, the
  `fsanitize=thread` flag will cause Clang to act as though the `-fPIE`
  flag had been supplied if compiling without `-fPIC`, and as though the
  `-pie` flag had been supplied if linking an executable.

- ThreadSanitizer generally requires all code to be compiled with
  `-fsanitize=thread`. If some code (such as pre-compiled dynamic libraries)
  is not compiled with the flag, TSan may fail to detect races or may report
  false positives. Refer to the `ignore_interceptors_accesses` and
  `ignore_noninstrumented_modules` run-time options to work around issues
  arising from non-instrumented modules.

- On Linux, disabling ASLR may cause ThreadSanitizer to fail to allocate shadow
  memory, printing the error `FATAL: ThreadSanitizer can not mmap the shadow memory (something is mapped at ...)`.
  Note that GDB disables ASLR by default. To debug ThreadSanitizer binaries under
  GDB, configure it to preserve ASLR by running:

  ```console
  $ gdb -ex 'set disable-randomization off' --args ./a.out
  ```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ThreadSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
