# Library Structures: Consuming Dependencies

There are several kinds of dependencies your library might have.
This section shows how to import them into the declaration file.

### Dependencies on Global Libraries

If your library depends on a global library, use a `/// <reference types="..." />` directive:

```ts
/// <reference types="someLib" />

function getThing(): someLib.thing;
```

### Dependencies on Modules

If your library depends on a module, use an `import` statement:

```ts
import * as moment from "moment";

function getThing(): moment;
```

### Dependencies on UMD libraries

#### From a Global Library

If your global library depends on a UMD module, use a `/// <reference types` directive:

```ts
/// <reference types="moment" />

function getThing(): moment;
```

#### From a Module or UMD Library

If your module or UMD library depends on a UMD library, use an `import` statement:

```ts
import * as someLib from "someLib";
```

Do _not_ use a `/// <reference` directive to declare a dependency to a UMD library!

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/declaration-files/Library Structures.html. Licence: CC BY 4.0, code MIT.
