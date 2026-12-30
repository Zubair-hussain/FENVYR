# uuid --- UUID objects according to 9562: Command-Line Example

Here are some examples of typical usage of the `uuid` command-line interface:

```shell
# generate a random UUID - by default uuid4() is used
$ python -m uuid

# generate a UUID using uuid1()
$ python -m uuid -u uuid1

# generate a UUID using uuid5
$ python -m uuid -u uuid5 -n @url -N example.com

# generate 42 random UUIDs
$ python -m uuid -C 42
```

---
Source: Python documentation, https://docs.python.org/3/library/uuid.html. Licence: PSF License 2, examples 0BSD.
