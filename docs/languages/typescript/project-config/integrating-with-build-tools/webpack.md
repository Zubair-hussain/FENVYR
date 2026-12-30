# Babel: Webpack

### Install

```sh
npm install ts-loader --save-dev
```

### Basic webpack.config.js when using Webpack 5 or 4

```js
const path = require('path');

module.exports = {
  entry: './src/index.ts',
  module: {
    rules: [
      {
        test: /\.tsx?$/,
        use: 'ts-loader',
        exclude: /node_modules/,
      },
    ],
  },
  resolve: {
    extensions: ['.tsx', '.ts', '.js'],
  },
  output: {
    filename: 'bundle.js',
    path: path.resolve(__dirname, 'dist'),
  },
};
```

See [more details on ts-loader here](https://www.npmjs.com/package/ts-loader).

Alternatives:

- [awesome-typescript-loader](https://www.npmjs.com/package/awesome-typescript-loader)

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/project-config/Integrating with Build Tools.html. Licence: CC BY 4.0, code MIT.
