# Babel: Grunt

### Using `grunt-ts` (no longer maintained)

#### Install

```sh
npm install grunt-ts --save-dev
```

#### Basic Gruntfile.js

```js
module.exports = function (grunt) {
  grunt.initConfig({
    ts: {
      default: {
        src: ["**/*.ts", "!node_modules/**/*.ts"],
      },
    },
  });
  grunt.loadNpmTasks("grunt-ts");
  grunt.registerTask("default", ["ts"]);
};
```

More details: [TypeStrong/grunt-ts](https://github.com/TypeStrong/grunt-ts)

### Using `grunt-browserify` combined with `tsify`

#### Install

```sh
npm install grunt-browserify tsify --save-dev
```

#### Basic Gruntfile.js

```js
module.exports = function (grunt) {
  grunt.initConfig({
    browserify: {
      all: {
        src: "src/main.ts",
        dest: "dist/main.js",
        options: {
          plugin: ["tsify"],
        },
      },
    },
  });
  grunt.loadNpmTasks("grunt-browserify");
  grunt.registerTask("default", ["browserify"]);
};
```

More details: [jmreidy/grunt-browserify](https://github.com/jmreidy/grunt-browserify), [TypeStrong/tsify](https://github.com/TypeStrong/tsify)

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/project-config/Integrating with Build Tools.html. Licence: CC BY 4.0, code MIT.
