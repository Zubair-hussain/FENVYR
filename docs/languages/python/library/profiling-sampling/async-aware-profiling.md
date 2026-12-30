# profiling.sampling --- Statistical profiler: Async-aware profiling

For programs using `asyncio`, the profiler offers async-aware mode
(`--async-aware`) that reconstructs call stacks based on the task structure
rather than the raw Python frames:

```python
python -m profiling.sampling run --async-aware async_script.py
```

Standard profiling of async code can be confusing because the physical call
stack often shows event loop internals rather than the logical flow of your
coroutines. Async-aware mode addresses this by tracking which task is running
and presenting stacks that reflect the `await` chain.

```python
import asyncio

async def fetch(url):
    await asyncio.sleep(0.1)
    return url

async def main():
    for _ in range(50):
        await asyncio.gather(fetch("a"), fetch("b"), fetch("c"))

if __name__ == "__main__":
    asyncio.run(main())
```

```python
python -m profiling.sampling run --async-aware --flamegraph -o out.html script.py
```

**Note:**

   Async-aware profiling requires the target process to have the `asyncio`
   module loaded. If you profile a script before it imports asyncio, async-aware
   mode will not be able to capture task information.

### Async modes

The `--async-mode` option controls which tasks appear in the profile:

```python
python -m profiling.sampling run --async-aware --async-mode=running async_script.py
python -m profiling.sampling run --async-aware --async-mode=all async_script.py
```

With `--async-mode`\ `=running` (the default), only the task currently executing
on the CPU is profiled. This shows where your program is actively spending time
and is the typical choice for performance analysis.

With `--async-mode`\ `=all`, tasks that are suspended (awaiting I/O, locks, or
other tasks) are also included. This mode is useful for understanding what your
program is waiting on, but produces larger profiles since every suspended task
appears in each sample.

### Task markers and stack reconstruction

In async-aware profiles, you will see `<task>` frames that mark boundaries
between asyncio tasks. These are synthetic frames inserted by the profiler to
show the task structure. The task name appears as the function name in these
frames.

When a task awaits another task, the profiler reconstructs the logical call
chain by following the `await` relationships. Only "leaf" tasks (tasks that
no other task is currently awaiting) generate their own stack entries. Tasks
being awaited by other tasks appear as part of their awaiter's stack instead.

If a task has multiple awaiters (a diamond pattern in the task graph), the
profiler deterministically selects one parent and annotates the task marker
with the number of parents, for example `MyTask (2 parents)`. This indicates
that alternate execution paths exist but are not shown in this particular stack.

### Option restrictions

Async-aware mode uses a different stack reconstruction mechanism and is
incompatible with: `--native`, `--no-gc`, `--all-threads`, and

---
Source: Python documentation, https://docs.python.org/3/library/profiling.sampling.html. Licence: PSF License 2, examples 0BSD.
