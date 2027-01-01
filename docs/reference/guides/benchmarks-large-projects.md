# Large projects

[Documentation](../README.md) · Benchmarks

35,605 files, 11,257,815 lines, 338 MB: five copies of the Go source code, with the functions and types renamed in each copy.

<table><tr><th></th><th>Time</th></tr><tr><td>First read</td><td>7.3 s</td></tr><tr><td>Read again, nothing changed</td><td>1.4 s</td></tr><tr><td>Ranked search</td><td>1.4 s</td></tr><tr><td>Exact search</td><td>1.5 s</td></tr><tr><td>Find a definition</td><td>1.4 s</td></tr><tr><td>Audit of everything</td><td>4.9 s</td></tr></table>

Memory: 570 MB at most. The index file is 43 MB. These times are for files that Windows had read before. With files that were brand new, the first read had not finished after 110 seconds, when it was stopped. Most of that is the disk and the virus scanner, which checks each new file.

```
python bench/scale.py C:\path\to\a\large\project
```

[Source of this page: docs/BENCHMARKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/BENCHMARKS.md)
