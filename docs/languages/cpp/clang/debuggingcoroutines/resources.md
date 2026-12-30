# Debugging C++ Coroutines: Resources

### LLDB Debugger Script

The following script provides the `coro bt` and `coro in-flight` commands
discussed above. It can be loaded into LLDB using `command script import
lldb_coro_debugging.py`. To load this by default, add this command to your
`~/.lldbinit` file.

Note that this script requires LLDB 21.0 or newer.

```python
# lldb_coro_debugging.py
import lldb
from lldb.plugins.parsed_cmd import ParsedCommand

def _get_first_var_path(v, paths):
    """
    Tries multiple variable paths via `GetValueForExpressionPath`
    and returns the first one that succeeds, or None if none succeed.
    """
    for path in paths:
        var = v.GetValueForExpressionPath(path)
        if var.error.Success():
            return var
    return None

def _print_async_bt(coro_hdl, result, *, curr_idx, start, limit, continuation_paths, prefix=""):
    """
    Prints a backtrace for an async coroutine stack starting from `coro_hdl`,
    using the given `continuation_paths` to get the next coroutine from the promise.
    """
    target = coro_hdl.GetTarget()
    while curr_idx < limit and coro_hdl is not None and coro_hdl.error.Success():
        # Print the stack frame, if in range
        if curr_idx >= start:
            # Figure out the function name
            destroy_func_var = coro_hdl.GetValueForExpressionPath(".destroy")
            destroy_addr = target.ResolveLoadAddress(destroy_func_var.GetValueAsAddress())
            func_name = destroy_addr.function.name
            # Figure out the line entry to show
            suspension_addr_var = coro_hdl.GetValueForExpressionPath(".promise._coro_suspension_point_addr")
            if suspension_addr_var.error.Success():
                line_entry = target.ResolveLoadAddress(suspension_addr_var.GetValueAsAddress()).line_entry
                print(f"{prefix} frame #{curr_idx}: {func_name} at {line_entry}", file=result)
            else:
                # We don't know the exact line, print the suspension point ID, so we at least show
                # the id of the current suspension point
                suspension_point_var = coro_hdl.GetValueForExpressionPath(".coro_frame.__coro_index")
                if suspension_point_var.error.Success():
                    suspension_point = suspension_point_var.GetValueAsUnsigned()
                else:
                    suspension_point = "unknown"
                line_entry = destroy_addr.line_entry
                print(f"{prefix} frame #{curr_idx}: {func_name} at {line_entry}, suspension point {suspension_point}", file=result)
        # Move to the next stack frame
        curr_idx += 1
        promise_var = coro_hdl.GetChildMemberWithName("promise")
        coro_hdl = _get_first_var_path(promise_var, continuation_paths)
    return curr_idx

def _print_combined_bt(frame, result, *, unfiltered, curr_idx, start, limit, continuation_paths):
    """
    Prints a backtrace starting from `frame`, interleaving async coroutine frames
    with regular frames.
    """
    while curr_idx < limit and frame.IsValid():
        if curr_idx >= start and (unfiltered or not frame.IsHidden()):
            print(f"frame #{curr_idx}: {frame.name} at {frame.line_entry}", file=result)
        curr_idx += 1
        coro_var = _get_first_var_path(frame.GetValueForVariablePath("__promise"), continuation_paths)
        if coro_var:
            curr_idx = _print_async_bt(coro_var, result,
                curr_idx=curr_idx, start=start, limit=limit,
                continuation_paths=continuation_paths, prefix="[async]")
        frame = frame.parent

class CoroBacktraceCommand(ParsedCommand):
    def get_short_help(self):
        return "Create a backtrace for C++-20 coroutines"

    def get_flags(self):
        return lldb.eCommandRequiresFrame | lldb.eCommandProcessMustBePaused

    def setup_command_definition(self):
        ov_parser = self.get_parser()
        ov_parser.add_option(
            "e",
            "continuation-expr",
            help = (
                "Semi-colon-separated list of expressions evaluated against the promise object"
                "to get the next coroutine (e.g. `.continuation;.coro_parent`)"
            ),
            value_type = lldb.eArgTypeNone,
            dest = "continuation_expr_arg",
            default = ".continuation",
        )
        ov_parser.add_option(
            "c",
            "count",
            help = "How many frames to display (0 for all)",
            value_type = lldb.eArgTypeCount,
            dest = "count_arg",
            default = 20,
        )
        ov_parser.add_option(
            "s",
            "start",
            help = "Frame in which to start the backtrace",
            value_type = lldb.eArgTypeIndex,
            dest = "frame_index_arg",
            default = 0,
        )
        ov_parser.add_option(
            "u",
            "unfiltered",
            help = "Do not filter out frames according to installed frame recognizers",
            value_type = lldb.eArgTypeBoolean,
            dest = "unfiltered_arg",
            default = False,
        )
        ov_parser.add_argument_set([
            ov_parser.make_argument_element(
                lldb.eArgTypeExpression,
                repeat="optional"
            )
        ])

    def __call__(self, debugger, args_array, exe_ctx, result):
        ov_parser = self.get_parser()
        continuation_paths = ov_parser.continuation_expr_arg.split(";")
        count = ov_parser.count_arg
        if count == 0:
            count = 99999
        frame_index = ov_parser.frame_index_arg
        unfiltered = ov_parser.unfiltered_arg

        frame = exe_ctx.GetFrame()
        if not frame.IsValid():
            result.SetError("invalid frame")
            return

        if len(args_array) > 1:
            result.SetError("At most one expression expected")
            return
        elif len(args_array) == 1:
            expr = args_array.GetItemAtIndex(0).GetStringValue(9999)
            coro_hdl = frame.EvaluateExpression(expr)
            if not coro_hdl.error.Success():
                result.AppendMessage(
                    f'error: expression failed {expr} => {coro_hdl.error}'
                )
                result.SetError(f"Expression `` failed to evaluate")
                return
            _print_async_bt(coro_hdl, result,
                curr_idx = 0, start = frame_index, limit = frame_index + count,
                continuation_paths = continuation_paths)
        else:
            _print_combined_bt(frame, result, unfiltered=unfiltered,
                curr_idx = 0, start = frame_index, limit = frame_index + count,
                continuation_paths = continuation_paths)

class CoroInflightCommand(ParsedCommand):
    def get_short_help(self):
        return "Identify all in-flight coroutines"

    def get_flags(self):
        return lldb.eCommandRequiresTarget | lldb.eCommandProcessMustBePaused

    def setup_command_definition(self):
        ov_parser = self.get_parser()
        ov_parser.add_option(
            "e",
            "continuation-expr",
            help = (
                "Semi-colon-separated list of expressions evaluated against the promise object"
                "to get the next coroutine (e.g. `.continuation;.coro_parent`)"
            ),
            value_type = lldb.eArgTypeNone,
            dest = "continuation_expr_arg",
            default = ".continuation",
        )
        ov_parser.add_option(
            "c",
            "count",
            help = "How many frames to display (0 for all)",
            value_type = lldb.eArgTypeCount,
            dest = "count_arg",
            default = 5,
        )
        ov_parser.add_argument_set([
            ov_parser.make_argument_element(
                lldb.eArgTypeExpression,
                repeat="plus"
            )
        ])

    def __call__(self, debugger, args_array, exe_ctx, result):
        ov_parser = self.get_parser()
        continuation_paths = ov_parser.continuation_expr_arg.split(";")
        count = ov_parser.count_arg

        # Collect all coroutine_handles from the provided containers
        all_coros = []
        for entry in args_array:
            expr = entry.GetStringValue(9999)
            if exe_ctx.frame.IsValid():
                coro_container = exe_ctx.frame.EvaluateExpression(expr)
            else:
                coro_container = exe_ctx.target.EvaluateExpression(expr)
            if not coro_container.error.Success():
                result.AppendMessage(
                    f'error: expression failed {expr} => {coro_container.error}'
                )
                result.SetError(f"Expression `` failed to evaluate")
                return
            for entry in coro_container.children:
                if "coroutine_handle" not in entry.GetType().name:
                    result.SetError(f"Found entry of type {entry.GetType().name} in {expr},"
                                    "  expected a coroutine handle")
                    return
                all_coros.append(entry)

        # Remove all coroutines that are currently waiting for other coroutines to finish
        coro_roots = {c.GetChildMemberWithName("coro_frame").GetValueAsAddress(): c for c in all_coros}
        for coro_hdl in all_coros:
            parent_coro = _get_first_var_path(coro_hdl.GetChildMemberWithName("promise"), continuation_paths)
            parent_addr = parent_coro.GetChildMemberWithName("coro_frame").GetValueAsAddress()
            if parent_addr in coro_roots:
                del coro_roots[parent_addr]

        # Print all remaining coroutines
        for addr, root_hdl in coro_roots.items():
            print(f"coroutine root 0x{addr:x}", file=result)
            _print_async_bt(root_hdl, result,
                            curr_idx=0, start=0, limit=count,
                            continuation_paths=continuation_paths, prefix="    ")

def __lldb_init_module(debugger, internal_dict):
    debugger.HandleCommand("command container add -h 'Debugging utilities for C++20 coroutines' coro")
    debugger.HandleCommand(f"command script add -o -p -c {__name__}.CoroBacktraceCommand coro bt")
    debugger.HandleCommand(f"command script add -o -p -c {__name__}.CoroInflightCommand coro in-flight")
    print("Coro debugging utilities installed. Use `help coro` to see available commands.")

if __name__ == '__main__':
    print("This script should be loaded from LLDB using `command script import <filename>`")
```

### GDB Debugger Script

The following script provides:

- a pretty-printer for coroutine handles
- a frame filter to add coroutine frames to the built-in `bt` command
- the `get_coro_frame` and `get_coro_promise` functions to be used in
  expressions, e.g. `p get_coro_promise(fib.coro_hdl)->current_state`

It can be loaded into GDB using `source gdb_coro_debugging.py`.
To load this by default, add this command to your `~/.gdbinit` file.

````python
# gdb_coro_debugging.py
import gdb
from gdb.FrameDecorator import FrameDecorator

import typing
import re

def _load_pointer_at(addr: int):
    return gdb.Value(addr).reinterpret_cast(gdb.lookup_type('void').pointer().pointer()).dereference()

"""
Devirtualized coroutine frame.

Devirtualizes the promise and frame pointer types by inspecting
the destroy function.

Implements `to_string` and `children` to be used by `gdb.printing.PrettyPrinter`.
Base class for `CoroutineHandlePrinter`.
"""
class DevirtualizedCoroFrame:
    def __init__(self, frame_ptr_raw: int, val: gdb.Value | None = None):
        self.val = val
        self.frame_ptr_raw = frame_ptr_raw

        # Get the resume and destroy pointers.
        if frame_ptr_raw == 0:
            self.resume_ptr = None
            self.destroy_ptr = None
            self.promise_ptr = None
            self.frame_ptr = gdb.Value(frame_ptr_raw).reinterpret_cast(gdb.lookup_type("void").pointer())
            return

        # Get the resume and destroy pointers.
        self.resume_ptr = _load_pointer_at(frame_ptr_raw)
        self.destroy_ptr = _load_pointer_at(frame_ptr_raw + 8)

        # Devirtualize the promise and frame pointer types.
        frame_type = gdb.lookup_type("void")
        promise_type = gdb.lookup_type("void")
        self.destroy_func = gdb.block_for_pc(int(self.destroy_ptr))
        if self.destroy_func is not None:
            frame_var = gdb.lookup_symbol("__coro_frame", self.destroy_func, gdb.SYMBOL_VAR_DOMAIN)[0]
            if frame_var is not None:
                frame_type = frame_var.type
            promise_var = gdb.lookup_symbol("__promise", self.destroy_func, gdb.SYMBOL_VAR_DOMAIN)[0]
            if promise_var is not None:
                promise_type = promise_var.type.strip_typedefs()

        # If the type has a template argument, prefer it over the devirtualized type.
        if self.val is not None:
            promise_type_template_arg = self.val.type.template_argument(0)
            if promise_type_template_arg is not None and promise_type_template_arg.code != gdb.TYPE_CODE_VOID:
                promise_type = promise_type_template_arg

        self.promise_ptr = gdb.Value(frame_ptr_raw + 16).reinterpret_cast(promise_type.pointer())
        self.frame_ptr = gdb.Value(frame_ptr_raw).reinterpret_cast(frame_type.pointer())

        # Try to get the suspension point index and look up the exact line entry.
        self.suspension_point_index = int(self.frame_ptr.dereference()["__coro_index"]) if frame_type.code == gdb.TYPE_CODE_STRUCT else None
        self.resume_func = gdb.block_for_pc(int(self.resume_ptr))
        self.resume_label = None
        if self.resume_func is not None and self.suspension_point_index is not None:
            label_name = f"__coro_resume_{self.suspension_point_index}"
            self.resume_label = gdb.lookup_symbol(label_name, self.resume_func, gdb.SYMBOL_LABEL_DOMAIN)[0]

    def get_function_name(self):
        if self.destroy_func is None:
            return None
        name = self.destroy_func.function.name
        # Strip the "clone" suffix if it exists.
        if "() [clone " in name:
            name = name[:name.index("() [clone ")]
        return name

    def to_string(self):
        result = "coro(" + str(self.frame_ptr_raw) + ")"
        if self.destroy_func is not None:
            result += ": " + self.get_function_name()
        if self.resume_label is not None:
            result += ", line " + str(self.resume_label.line)
        if self.suspension_point_index is not None:
            result += ", suspension point " + str(self.suspension_point_index)
        return result

    def children(self):
        if self.resume_ptr is None:
            return [
                ("coro_frame", self.frame_ptr),
            ]
        else:
            return [
                ("resume", self.resume_ptr),
                ("destroy", self.destroy_ptr),
                ("promise", self.promise_ptr),
                ("coro_frame", self.frame_ptr)
            ]

# Works for both libc++ and libstdc++.
libcxx_corohdl_regex = re.compile('^std::__[A-Za-z0-9]+::coroutine_handle<.+>$|^std::coroutine_handle<.+>(( )?&)?$')

def _extract_coro_frame_ptr_from_handle(val: gdb.Value):
    if libcxx_corohdl_regex.match(val.type.strip_typedefs().name) is None:
        raise ValueError("Expected a std::coroutine_handle, got %s" % val.type.strip_typedefs().name)

    # We expect the coroutine handle to have a single field, which is the frame pointer.
    # This heuristic works for both libc++ and libstdc++.
    fields = val.type.fields()
    if len(fields) != 1:
        raise ValueError("Expected 1 field, got %d" % len(fields))
    return int(val[fields[0]])

"""
Pretty printer for `std::coroutine_handle<T>`

Works for both libc++ and libstdc++.

It prints the coroutine handle as a struct with the following fields:
- resume: the resume function pointer
- destroy: the destroy function pointer
- promise: the promise pointer
- coro_frame: the coroutine frame pointer

Most of the functionality is implemented in `DevirtualizedCoroFrame`.
"""
class CoroutineHandlePrinter(DevirtualizedCoroFrame):
    def __init__(self, val : gdb.Value):
        frame_ptr_raw = _extract_coro_frame_ptr_from_handle(val)
        super(CoroutineHandlePrinter, self).__init__(frame_ptr_raw, val)

def build_pretty_printer():
    pp = gdb.printing.RegexpCollectionPrettyPrinter("coroutine")
    pp.add_printer('std::coroutine_handle', libcxx_corohdl_regex, CoroutineHandlePrinter)
    return pp

gdb.printing.register_pretty_printer(
    gdb.current_objfile(),
    build_pretty_printer())

"""
Get the coroutine frame pointer from a coroutine handle.

Usage:
```
p *get_coro_frame(coroutine_hdl)
```
"""
class GetCoroFrame(gdb.Function):
    def __init__(self):
        super(GetCoroFrame, self).__init__("get_coro_frame")

    def invoke(self, coroutine_hdl_raw):
        return CoroutineHandlePrinter(coroutine_hdl_raw).frame_ptr

GetCoroFrame()

"""
Get the coroutine frame pointer from a coroutine handle.

Usage:
```
p *get_coro_promise(coroutine_hdl)
```
"""
class GetCoroFrame(gdb.Function):
    def __init__(self):
        super(GetCoroFrame, self).__init__("get_coro_promise")

    def invoke(self, coroutine_hdl_raw):
        return CoroutineHandlePrinter(coroutine_hdl_raw).promise_ptr

GetCoroFrame()

"""
Decorator for coroutine frames.

Used by `CoroutineFrameFilter` to add the coroutine frames to the built-in `bt` command.
"""
class CoroutineFrameDecorator(FrameDecorator):
    def __init__(self, coro_frame: DevirtualizedCoroFrame, inferior_frame: gdb.Frame):
        super(CoroutineFrameDecorator, self).__init__(inferior_frame)
        self.coro_frame = coro_frame

    def function(self):
        func_name = self.coro_frame.get_function_name()
        if func_name is not None:
            return "[async] " + func_name
        return "[async] coroutine (coro_frame=" + str(self.coro_frame.frame_ptr_raw) + ")"

    def address(self):
        return None

    def filename(self):
        if self.coro_frame.destroy_func is not None:
            return self.coro_frame.destroy_func.function.symtab.filename
        return None

    def line(self):
        if self.coro_frame.resume_label is not None:
            return self.coro_frame.resume_label.line
        return None

    def frame_args(self):
        return []

    def frame_locals(self):
        return []

def _get_continuation(promise: gdb.Value) -> DevirtualizedCoroFrame | None:
    try:
        # TODO: adjust this according for your coroutine framework
        return DevirtualizedCoroFrame(_extract_coro_frame_ptr_from_handle(promise["continuation"]))
    except Exception as e:
        return None

def _create_coroutine_frames(coro_frame: DevirtualizedCoroFrame, inferior_frame: gdb.Frame):
    while coro_frame is not None:
        yield CoroutineFrameDecorator(coro_frame, inferior_frame)
        coro_frame = _get_continuation(coro_frame.promise_ptr)

"""
Frame filter to add coroutine frames to the built-in `bt` command.
"""
class CppCoroutineFrameFilter():
    def __init__(self):
        self.name = "CppCoroutineFrameFilter"
        self.priority = 50
        self.enabled = True
        # Register this frame filter with the global frame_filters dictionary.
        gdb.frame_filters[self.name] = self

    def filter(self, frame_iter: typing.Iterable[gdb.FrameDecorator]):
        for frame in frame_iter:
            yield frame
            inferior_frame = frame.inferior_frame()
            try:
                promise_ptr = inferior_frame.read_var("__promise")
            except Exception:
                continue
            parent_coro = _get_continuation(promise_ptr)
            if parent_coro is not None:
                yield from _create_coroutine_frames(parent_coro, inferior_frame)

CppCoroutineFrameFilter()
````

### Further Reading

The authors of the Folly libraries wrote a blog post series on how they debug coroutines:

- [Async stack traces in folly: Introduction](https://developers.facebook.com/blog/post/2021/09/16/async-stack-traces-folly-Introduction/)
- [Async stack traces in folly: Synchronous and asynchronous stack traces](https://developers.facebook.com/blog/post/2021/09/23/async-stack-traces-folly-synchronous-asynchronous-stack-traces/)
- [Async stack traces in folly: Forming an async stack from individual frames](https://developers.facebook.com/blog/post/2021/09/30/async-stack-traces-folly-forming-async-stack-individual-frames/)
- [Async Stack Traces for C++ Coroutines in Folly: Walking the async stack](https://developers.facebook.com/blog/post/2021/10/14/async-stack-traces-c-plus-plus-coroutines-folly-walking-async-stack/)
- [Async stack traces in folly: Improving debugging in the developer lifecycle](https://developers.facebook.com/blog/post/2021/10/21/async-stack-traces-folly-improving-debugging-developer-lifecycle/)

Besides some topics also covered here (stack traces from the debugger), Folly's blog post series also covers
additional topics, such as capturing async stack traces in performance profiles via eBPF filters
and printing async stack traces on crashes.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/DebuggingCoroutines.html. Licence: Apache-2.0 with LLVM exceptions.
