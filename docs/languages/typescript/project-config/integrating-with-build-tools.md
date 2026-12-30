# Babel

### Install

```sh
npm install @babel/cli @babel/core @babel/preset-typescript --save-dev
```

### .babelrc

```js
{
  "presets": ["@babel/preset-typescript"]
}
```

### Using Command Line Interface

```sh
./node_modules/.bin/babel --out-file bundle.js src/index.ts
```

### package.json

```js
{
  "scripts": {
    "build": "babel --out-file bundle.js main.ts"
  },
}
```

### Execute Babel from the command line

```sh
npm run build
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/project-config/Integrating with Build Tools.html. Licence: CC BY 4.0, code MIT.
