# Remote debugging attachment protocol: Locating the PyRuntime structure

CPython places the `PyRuntime` structure in a dedicated binary section to
help external tools find it at runtime. The name and format of this section
vary by platform. For example, `.PyRuntime` is used on ELF systems, and
`__DATA,__PyRuntime` is used on macOS. Tools can find the offset of this
structure by examining the binary on disk.

The `PyRuntime` structure contains CPython’s global interpreter state and
provides access to other internal data, including the list of interpreters,
thread states, and debugger support fields.

To work with a remote Python process, a debugger must first find the memory
address of the `PyRuntime` structure in the target process. This address
can’t be hardcoded or calculated from a symbol name, because it depends on
where the operating system loaded the binary.

The method for finding `PyRuntime` depends on the platform, but the steps are
the same in general:

1. Find the base address where the Python binary or shared library was loaded
   in the target process.
2. Use the on-disk binary to locate the offset of the `.PyRuntime` section.
3. Add the section offset to the base address to compute the address in memory.

The sections below explain how to do this on each supported platform and
include example code.

To find the `PyRuntime` structure on Linux:

1. Read the process’s memory map (for example, `/proc/<pid>/maps`) to find
   the address where the Python executable or `libpython` was loaded.
2. Parse the ELF section headers in the binary to get the offset of the
   `.PyRuntime` section.
3. Add that offset to the base address from step 1 to get the memory address of
   `PyRuntime`.

The following is an example implementation:

```python
def find_py_runtime_linux(pid: int) -> int:
    # Step 1: Try to find the Python executable in memory
    binary_path, base_address = find_mapped_binary(
        pid, name_contains="python"
    )

    # Step 2: Fallback to shared library if executable is not found
    if binary_path is None:
        binary_path, base_address = find_mapped_binary(
            pid, name_contains="libpython"
        )

    # Step 3: Parse ELF headers to get .PyRuntime section offset
    section_offset = parse_elf_section_offset(
        binary_path, ".PyRuntime"
    )

    # Step 4: Compute PyRuntime address in memory
    return base_address + section_offset
```

On Linux systems, there are two main approaches to read memory from another
process. The first is through the `/proc` filesystem, specifically by reading from
`/proc/[pid]/mem` which provides direct access to the process's memory. This
requires appropriate permissions - either being the same user as the target
process or having root access. The second approach is using the
`process_vm_readv()` system call which provides a more efficient way to copy
memory between processes. While ptrace's `PTRACE_PEEKTEXT` operation can also be
used to read memory, it is significantly slower as it only reads one word at a
time and requires multiple context switches between the tracer and tracee
processes.

For parsing ELF sections, the process involves reading and interpreting the ELF
file format structures from the binary file on disk. The ELF header contains a
pointer to the section header table. Each section header contains metadata about
a section including its name (stored in a separate string table), offset, and
size. To find a specific section like .PyRuntime, you need to walk through these
headers and match the section name. The section header then provides the offset
where that section exists in the file, which can be used to calculate its
runtime address when the binary is loaded into memory.

You can read more about the ELF file format in the [ELF specification](https://en.wikipedia.org/wiki/Executable_and_Linkable_Format).

To find the `PyRuntime` structure on macOS:

1. Call `task_for_pid()` to get the `mach_port_t` task port for the target
   process. This handle is needed to read memory using APIs like
   `mach_vm_read_overwrite` and `mach_vm_region`.
2. Scan the memory regions to find the one containing the Python executable or
   `libpython`.
3. Load the binary file from disk and parse the Mach-O headers to find the
   section named `PyRuntime` in the `__DATA` segment.  On macOS, symbol
   names are automatically prefixed with an underscore, so the `PyRuntime`
   symbol appears as `_PyRuntime` in the symbol table, but the section name
   is not affected.

The following is an example implementation:

```python
def find_py_runtime_macos(pid: int) -> int:
    # Step 1: Get access to the process's memory
    handle = get_memory_access_handle(pid)

    # Step 2: Try to find the Python executable in memory
    binary_path, base_address = find_mapped_binary(
        handle, name_contains="python"
    )

    # Step 3: Fallback to libpython if the executable is not found
    if binary_path is None:
        binary_path, base_address = find_mapped_binary(
            handle, name_contains="libpython"
        )

    # Step 4: Parse Mach-O headers to get __DATA,__PyRuntime section offset
    section_offset = parse_macho_section_offset(
        binary_path, "__DATA", "__PyRuntime"
    )

    # Step 5: Compute the PyRuntime address in memory
    return base_address + section_offset
```

On macOS, accessing another process's memory requires using Mach-O specific APIs
and file formats. The first step is obtaining a `task_port` handle via
`task_for_pid()`, which provides access to the target process's memory space.
This handle enables memory operations through APIs like
`mach_vm_read_overwrite()`.

The process memory can be examined using `mach_vm_region()` to scan through the
virtual memory space, while `proc_regionfilename()` helps identify which binary
files are loaded at each memory region. When the Python binary or library is
found, its Mach-O headers need to be parsed to locate the `PyRuntime` structure.

The Mach-O format organizes code and data into segments and sections. The
`PyRuntime` structure lives in a section named `__PyRuntime` within the
`__DATA` segment. The actual runtime address calculation involves finding the
`__TEXT` segment which serves as the binary's base address, then locating the
`__DATA` segment containing our target section. The final address is computed by
combining the base address with the appropriate section offsets from the Mach-O
headers.

Note that accessing another process's memory on macOS typically requires
elevated privileges - either root access or special security entitlements
granted to the debugging process.

To find the `PyRuntime` structure on Windows:

1. Use the ToolHelp API to enumerate all modules loaded in the target process.
   This is done using functions such as [CreateToolhelp32Snapshot](https://learn.microsoft.com/en-us/windows/win32/api/tlhelp32/nf-tlhelp32-createtoolhelp32snapshot),
   [Module32First](https://learn.microsoft.com/en-us/windows/win32/api/tlhelp32/nf-tlhelp32-module32first),
   and [Module32Next](https://learn.microsoft.com/en-us/windows/win32/api/tlhelp32/nf-tlhelp32-module32next).
2. Identify the module corresponding to `python.exe` or
   `python{XY}.dll`, where `X` and `Y` are the major and minor
   version numbers of the Python version, and record its base address.
3. Locate the `PyRuntim` section. Due to the PE format's 8-character limit
   on section names (defined as `IMAGE_SIZEOF_SHORT_NAME`), the original
   name `PyRuntime` is truncated. This section contains the `PyRuntime`
   structure.
4. Retrieve the section’s relative virtual address (RVA) and add it to the base
   address of the module.

The following is an example implementation:

```python
def find_py_runtime_windows(pid: int) -> int:
    # Step 1: Try to find the Python executable in memory
    binary_path, base_address = find_loaded_module(
        pid, name_contains="python"
    )

    # Step 2: Fallback to shared pythonXY.dll if the executable is not
    # found
    if binary_path is None:
        binary_path, base_address = find_loaded_module(
            pid, name_contains="python3"
        )

    # Step 3: Parse PE section headers to get the RVA of the PyRuntime
    # section. The section name appears as "PyRuntim" due to the
    # 8-character limit defined by the PE format (IMAGE_SIZEOF_SHORT_NAME).
    section_rva = parse_pe_section_offset(binary_path, "PyRuntim")

    # Step 4: Compute PyRuntime address in memory
    return base_address + section_rva
```

On Windows, accessing another process's memory requires using the Windows API
functions like `CreateToolhelp32Snapshot()` and `Module32First()/Module32Next()`
to enumerate loaded modules. The `OpenProcess()` function provides a handle to
access the target process's memory space, enabling memory operations through
`ReadProcessMemory()`.

The process memory can be examined by enumerating loaded modules to find the
Python binary or DLL. When found, its PE headers need to be parsed to locate the
`PyRuntime` structure.

The PE format organizes code and data into sections. The `PyRuntime` structure
lives in a section named "PyRuntim" (truncated from "PyRuntime" due to PE's
8-character name limit). The actual runtime address calculation involves finding
the module's base address from the module entry, then locating our target
section in the PE headers. The final address is computed by combining the base
address with the section's virtual address from the PE section headers.

Note that accessing another process's memory on Windows typically requires
appropriate privileges - either administrative access or the `SeDebugPrivilege`
privilege granted to the debugging process.

---
Source: Python documentation, https://docs.python.org/3/howto/remote_debugging.html. Licence: PSF License 2, examples 0BSD.
