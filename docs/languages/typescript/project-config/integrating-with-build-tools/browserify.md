# Babel: Browserify

### Install

```sh
npm install tsify
```

### Using Command Line Interface

```sh
browserify main.ts -p [ tsify --noImplicitAny ] > bundle.js
```

### Using API

```js
var browserify = require("browserify");
var tsify = require("tsify");

browserify()
  .add("main.ts")
  .plugin("tsify", { noImplicitAny: true })
  .bundle()
  .pipe(process.stdout);
```

More details: [smrq/tsify](https://github.com/smrq/tsify)

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/project-config/Integrating with Build Tools.html. Licence: CC BY 4.0, code MIT.
