# subprocess --- Subprocess management: Security Considerations

Unlike some other popen functions, this library will not
implicitly choose to call a system shell.  This means that all characters,
including shell metacharacters, can safely be passed to child processes.
If the shell is invoked explicitly, via `shell=True`, it is the application's
responsibility to ensure that all whitespace and metacharacters are
quoted appropriately to avoid
[shell injection](https://en.wikipedia.org/wiki/Shell_injection#Shell_injection)
vulnerabilities. On `some platforms`, it is possible
to use `shlex.quote` for this escaping.

On Windows, batch files (`*.bat` or `*.cmd`) may be launched by the
operating system in a system shell regardless of the arguments passed to this
library. This could result in arguments being parsed according to shell rules,
but without any escaping added by Python. If you are intentionally launching a
batch file with arguments from untrusted sources, consider passing
`shell=True` to allow Python to escape special characters. See `114539`
for additional discussion.

---
Source: Python documentation, https://docs.python.org/3/library/subprocess.html. Licence: PSF License 2, examples 0BSD.
