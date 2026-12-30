# uuid --- UUID objects according to 9562: Command-Line Usage

New in version 3.12

The `uuid` module can be executed as a script from the command line.

```sh
python -m uuid [-h] [-u {uuid1,uuid3,uuid4,uuid5,uuid6,uuid7,uuid8}] [-n NAMESPACE] [-N NAME]
```

The following options are accepted:

**`-h, --help`**

   Show the help message and exit.

**`-u <uuid>`**

            --uuid <uuid>

   Specify the function name to use to generate the uuid. By default `uuid4`
   is used.

   Changed in version 3.14
      Allow generating UUID versions 6, 7 and 8.

**`-n <namespace>`**

            --namespace <namespace>

   The namespace is a `UUID`, or `@ns` where `ns` is a well-known predefined UUID
   addressed by namespace name. Such as `@dns`, `@url`, `@oid`, and `@x500`.
   Only required for `uuid3` / `uuid5` functions.

**`-N <name>`**

            --name <name>

   The name used as part of generating the uuid. Only required for
   `uuid3` / `uuid5` functions.

**`-C <num>`**

            --count <num>

   Generate *num* fresh UUIDs.

   New in version 3.14

---
Source: Python documentation, https://docs.python.org/3/library/uuid.html. Licence: PSF License 2, examples 0BSD.
