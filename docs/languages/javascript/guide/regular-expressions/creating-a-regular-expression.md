# Regular expressions: Creating a regular expression

You construct a regular expression in one of two ways:

- Using a regular expression literal, which consists of a pattern enclosed between slashes, as follows:

  ```js
  const re = /ab+c/;
  ```

  The syntax of a regular expression literal is checked when the script is parsed.
  If the regular expression remains constant, this form is more concise and statically analyzable.

- Or calling the constructor function of the `RegExp` object, as follows:

  ```js
  const re = new RegExp("ab+c");
  ```

  The constructor checks the pattern when it is called.
  Use the constructor function when part of the pattern depends on an external data source, such as user input, and therefore cannot be explicitly written in source code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Regular_expressions. Licence: CC BY-SA 2.5, code examples CC0.
