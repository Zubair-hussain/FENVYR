# concurrent.interpreters --- Multiple interpreters in the same process: Basic usage

Creating an interpreter and running code in it:

```python
from concurrent import interpreters

interp = interpreters.create()

# Run in the current OS thread.

interp.exec('print("spam!")')

interp.exec("""if True:
    print('spam!')
    """)

from textwrap import dedent
interp.exec(dedent("""
    print('spam!')
    """))

def run(arg):
    return arg

res = interp.call(run, 'spam!')
print(res)

def run():
    print('spam!')

interp.call(run)

# Run in new OS thread.

t = interp.call_in_thread(run)
t.join()
```

Communicating between interpreters with a queue:

```python
from concurrent import interpreters

interp = interpreters.create()
queue = interpreters.create_queue()

def worker(queue):
    queue.put('spam!')

t = interp.call_in_thread(worker, queue)
print(queue.get())
t.join()
```

---
Source: Python documentation, https://docs.python.org/3/library/concurrent.interpreters.html. Licence: PSF License 2, examples 0BSD.
