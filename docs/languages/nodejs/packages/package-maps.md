# Modules: Packages: Package maps

> Stability: 1 - Experimental. Enable this API with [`--experimental-package-map`][].

Package maps provide a mechanism to control package resolution without relying
on the `node_modules` folder structure. When enabled via the
[`--experimental-package-map`][] flag, Node.js uses a JSON configuration file
to determine how bare specifiers are resolved.

This feature is useful for:

* **Monorepos**: Define explicit dependency relationships between workspace
  packages without symlinks or hoisting complexities.
* **Dependency isolation**: Prevent packages from accessing undeclared
  dependencies (phantom dependencies).
* **Low file system coupling**: The package resolution algorithm runs without
  inspecting the file system, relying instead on static data tables.

### Configuration file format

The package map configuration file is a JSON file with a `packages` object.
Each key in `packages` is called a package ID and is a unique identifier for a package entry:

```json
{
  "packages": {
    "app": {
      "url": "./packages/app",
      "dependencies": {
        "@myorg/utils": "utils",
        "@myorg/ui-lib": "ui-lib"
      }
    },
    "utils": {
      "url": "./packages/utils"
    },
    "ui-lib": {
      "url": "./packages/ui-lib",
      "dependencies": {
        "@myorg/utils": "utils"
      }
    }
  }
}
```

Each package entry has the following fields:

* `url` {string} **Required.** An absolute or relative URL. This is parsed using
  the WHATWG [`URL`][] API, using the configuration file URL as base. Only
  `file:` protocol is supported. Multiple packages are allowed to share the
  same URL; consumers must key module instances by both module url **and package IDs**
  to differentiate them.
* `dependencies` {Object} An object mapping bare specifiers to package keys.
  Each key is the import name used in source code, and each value is the
  corresponding package key in the `packages` object. Defaults to an empty
  object.

### Resolution algorithm

When a bare specifier is encountered:

1. Node.js determines which package performs the resolution request.
   * If possible the package ID for the importer file should be provided to the resolution algorithm.
   * Failing that, the resolution will check if the file path is within any
     package location decoded from its `url`.
2. If no package ID is provided and the importing file is not within any mapped package, an
   [`ERR_PACKAGE_MAP_EXTERNAL_FILE`][] error is thrown.
3. Node.js looks up the specifier's package name in the importing package's
   `dependencies` object to find the corresponding package key.
4. If found, the resolution algorithm locates the target package location from the
   package's `url` field in the package map.
5. If the specifier is not in `dependencies`, a
   `MODULE_NOT_FOUND` error is thrown.
6. The package location is forwarded to the regular Node.js resolution algorithm to
   finish the resolution (`index.js`, exports field, etc).

More details can be found in the [resolution algorithm pseudo-code][].

### Multiple package versions

Different packages can depend on different versions of the same package.
Because `dependencies` maps bare specifiers to package keys, two packages
can map the same specifier to different targets:

```json
{
  "packages": {
    "app": {
      "url": "./app",
      "dependencies": {
        "component": "component-v2"
      }
    },
    "legacy": {
      "url": "./legacy",
      "dependencies": {
        "component": "component-v1"
      }
    },
    "component-v1": {
      "url": "./vendor/component-1.0.0"
    },
    "component-v2": {
      "url": "./vendor/component-2.0.0"
    }
  }
}
```

Both `app` and `legacy` can `import 'component'`, but they resolve to
different paths based on their declared dependencies.

### Multiple packages for the same URL

To address complex hoisting situations, multiple packages may share the same
URL, which introduces ambiguity when determining which package an import
originates from:

```json
{
  "packages": {
    "app-old": {
      "url": "./app-old",
      "dependencies": {
        "lib": "lib-old"
      }
    },
    "app-new": {
      "url": "./app-new",
      "dependencies": {
        "lib": "lib-new"
      }
    },
    "lib-old": {
      "url": "./lib",
      "dependencies": {
        "react": "react-15"
      }
    },
    "lib-new": {
      "url": "./lib",
      "dependencies": {
        "react": "react-18"
      }
    }
  }
}
```

In the example above both `lib-old` and `lib-new` use the same `./lib` folder to
store their sources, the only difference being in which version of `react` they'll
access when performing `require` calls or using `import`.

Because multiple package entries share the same URL, resolving a bare specifier
from a file within that URL is ambiguous unless the originating package ID is
known. If the package ID cannot be determined (for example, because the caller
did not propagate it from a previous resolution), Node.js will throw an error
rather than guess.

To support this pattern, implementers must key module instances by package ID
and propagate it from each resolution result to subsequent resolution requests.
This ensures that when `lib` requires `react`, the runtime knows whether the
request comes from `lib-old` or `lib-new` and can select the correct dependency.

### Interaction with other resolution

Package maps only apply to bare specifiers that are not Node.js builtin
modules. The following cases are not affected by package maps and continue
to use standard resolution:

* Relative paths or URLs (`./` or `../`).
* Absolute paths or URLs.
* Node.js builtin modules (`node:fs`, etc.).

### Limitations

* Package maps must be a single static file; dynamic configuration is not
  supported.
* Circular dependency detection is not performed by the package map resolver.
* The package map file is loaded synchronously at startup.

---
Source: Node.js documentation, https://nodejs.org/api/packages.html. Licence: MIT.
