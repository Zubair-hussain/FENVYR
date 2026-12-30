# Formats

The `node:formats/*` modules read data interchange formats into JavaScript
values, and some also write them. Each format has its own module, and each module is documented in its
own section with its own stability index.

The modules are only available under the `node:` scheme.

| Module               | Format                     |
| -------------------- | -------------------------- |
| `node:formats/json5` | [JSON5][]                  |
| `node:formats/jsonc` | JSON with comments (JSONC) |
| `node:formats/toml`  | [TOML v1.1.0][]            |
| `node:formats/yaml`  | [YAML 1.2][]               |

The modules are designed to read data the application trusts, such as its own
configuration files. An application that reads data from another source is
responsible for limiting its size and validating the input.

---
Source: Node.js documentation, https://nodejs.org/api/formats.html. Licence: MIT.
