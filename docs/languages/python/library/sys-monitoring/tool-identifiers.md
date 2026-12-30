# sys.monitoring --- Execution event monitoring: Tool identifiers

A tool identifier is an integer and the associated name.
Tool identifiers are used to discourage tools from interfering with each
other and to allow multiple tools to operate at the same time.
Currently tools are completely independent and cannot be used to
monitor each other. This restriction may be lifted in the future.

Before registering or activating events, a tool should choose an identifier.
Identifiers are integers in the range 0 to 5 inclusive.

### Registering and using tools

**`use_tool_id(tool_id: int, name: str, /) -> None`**

   Must be called before *tool_id* can be used.
   *tool_id* must be in the range 0 to 5 inclusive.
   Raises a `ValueError` if *tool_id* is in use.

**`clear_tool_id(tool_id: int, /) -> None`**

   Unregister all events and callback functions associated with *tool_id*.

   New in version 3.14

**`free_tool_id(tool_id: int, /) -> None`**

   Should be called once a tool no longer requires *tool_id*.
   Will call `clear_tool_id` before releasing *tool_id*.

   Changed in version 3.14
      Now calls `clear_tool_id` before releasing *tool_id*.
      Previously, it would not disable global or local events associated
      with *tool_id*, nor unregister any callback functions.

**`get_tool(tool_id: int, /) -> str | None`**

   Returns the name of the tool if *tool_id* is in use,
   otherwise it returns `None`.
   *tool_id* must be in the range 0 to 5 inclusive.

All IDs are treated the same by the VM with regard to events, but the
following IDs are pre-defined to make co-operation of tools easier:

```python
sys.monitoring.DEBUGGER_ID = 0
sys.monitoring.COVERAGE_ID = 1
sys.monitoring.PROFILER_ID = 2
sys.monitoring.OPTIMIZER_ID = 5
```

---
Source: Python documentation, https://docs.python.org/3/library/sys.monitoring.html. Licence: PSF License 2, examples 0BSD.
