# subprocess --- Subprocess management: Replacing Older Functions with the subprocess Module

In this section, "a becomes b" means that b can be used as a replacement for a.

**Note:**

   All "a" functions in this section fail (more or less) silently if the
   executed program cannot be found; the "b" replacements raise `OSError`
   instead.

   In addition, the replacements using `check_output` will fail with a
   `CalledProcessError` if the requested operation produces a non-zero
   return code. The output is still available as the
   `CalledProcessError.output` attribute of the raised exception.

In the following examples, we assume that the relevant functions have already
been imported from the `subprocess` module.

### Replacing `/bin/sh` shell command substitution

```bash
output=$(mycmd myarg)
```

becomes:

```python
output = check_output(["mycmd", "myarg"])
```

### Replacing shell pipeline

```bash
output=$(dmesg | grep hda)
```

becomes:

```python
p1 = Popen(["dmesg"], stdout=PIPE)
p2 = Popen(["grep", "hda"], stdin=p1.stdout, stdout=PIPE)
p1.stdout.close()  # Allow p1 to receive a SIGPIPE if p2 exits.
output = p2.communicate()[0]
```

The `p1.stdout.close()` call after starting the p2 is important in order for
p1 to receive a SIGPIPE if p2 exits before p1.

Alternatively, for trusted input, the shell's own pipeline support may still
be used directly:

```bash
output=$(dmesg | grep hda)
```

becomes:

```python
output = check_output("dmesg | grep hda", shell=True)
```

### Replacing `os.system`

```python
sts = os.system("mycmd" + " myarg")
# becomes
retcode = call("mycmd" + " myarg", shell=True)
```

Notes:

* Calling the program through the shell is usually not required.
* The `call` return value is encoded differently to that of
  `os.system`.

* The `os.system` function ignores SIGINT and SIGQUIT signals while
  the command is running, but the caller must do this separately when
  using the `subprocess` module.

A more realistic example would look like this:

```python
try:
    retcode = call("mycmd" + " myarg", shell=True)
    if retcode < 0:
        print("Child was terminated by signal", -retcode, file=sys.stderr)
    else:
        print("Child returned", retcode, file=sys.stderr)
except OSError as e:
    print("Execution failed:", e, file=sys.stderr)
```

### Replacing the `os.spawn` family

P_NOWAIT example:

```python
pid = os.spawnlp(os.P_NOWAIT, "/bin/mycmd", "mycmd", "myarg")
==>
pid = Popen(["/bin/mycmd", "myarg"]).pid
```

P_WAIT example:

```python
retcode = os.spawnlp(os.P_WAIT, "/bin/mycmd", "mycmd", "myarg")
==>
retcode = call(["/bin/mycmd", "myarg"])
```

Vector example:

```python
os.spawnvp(os.P_NOWAIT, path, args)
==>
Popen([path] + args[1:])
```

Environment example:

```python
os.spawnlpe(os.P_NOWAIT, "/bin/mycmd", "mycmd", "myarg", env)
==>
Popen(["/bin/mycmd", "myarg"], env={"PATH": "/usr/bin"})
```

### Replacing `os.popen`

Return code handling translates as follows:

```python
pipe = os.popen(cmd, 'w')
...
rc = pipe.close()
if rc is not None and rc >> 8:
    print("There were some errors")
==>
process = Popen(cmd, stdin=PIPE)
...
process.stdin.close()
if process.wait() != 0:
    print("There were some errors")
```

---
Source: Python documentation, https://docs.python.org/3/library/subprocess.html. Licence: PSF License 2, examples 0BSD.
