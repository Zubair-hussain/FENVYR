# profiling.sampling --- Statistical profiler: Quick examples

Profile a script and see the results immediately:

```python
python -m profiling.sampling run script.py
```

Profile a module with arguments:

```python
python -m profiling.sampling run -m mypackage.module arg1 arg2
```

Generate an interactive flame graph:

```python
python -m profiling.sampling run --flamegraph -o profile.html script.py
```

Attach to a running process by PID:

```python
python -m profiling.sampling attach 12345
```

Print a single snapshot of a running process's stack:

```python
python -m profiling.sampling dump 12345
```

Use live mode for real-time monitoring (press `q` to quit):

```python
python -m profiling.sampling run --live script.py
```

Profile for 60 seconds with a faster sampling rate:

```python
python -m profiling.sampling run -d 60 -r 20khz script.py
```

Generate a line-by-line heatmap:

```python
python -m profiling.sampling run --heatmap script.py
```

Enable opcode-level profiling to see which bytecode instructions are executing:

```python
python -m profiling.sampling run --opcodes --flamegraph script.py
```

---
Source: Python documentation, https://docs.python.org/3/library/profiling.sampling.html. Licence: PSF License 2, examples 0BSD.
