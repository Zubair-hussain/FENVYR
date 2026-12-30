# Modules across platforms

MDN focuses on JavaScript in the browser, but most developers will also work with other runtimes such as Node, Deno, or Bun. While it's easy to assume that the [rules for the web](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Modules/Modules_on_the_web) apply everywhere, each of these environments (and many tools, such as bundlers and type checkers) has its own rules for resolving and interpreting modules. While we won't try to document every detail of non-browser environments, this section offers a mental model for thinking about modules across platforms, and practical guidance for writing portable module code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Modules/Modules_across_platforms. Licence: CC BY-SA 2.5, code examples CC0.
