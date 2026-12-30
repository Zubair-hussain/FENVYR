# Author fast-loading HTML pages: Example page structure

- ``<html>``
  - ``<head>``
    - ``<link>``

      CSS files required for page appearance. Minimize the number of files for performance while keeping unrelated CSS in separate files for maintenance.

    - ``<script>``

      JavaScript files for functions **required** during the loading of the page, but not any interaction related JavaScript that can only run after page loads.

      Minimize the number of files for performance while keeping unrelated JavaScript in separate files for maintenance.

  - ``<body>``

    User visible page content in small chunks (``<header>``/ ``<main>`/` ``<table>``) that can be displayed without waiting for the full page to download.
    - ``<script>``

      Any scripts which will be used to perform interactivity. Interaction scripts typically can only run after the page has completely loaded and all necessary objects have been initialized. There is no need to load these scripts before the page content. That only slows down the initial appearance of the page load.

      Minimize the number of files for performance while keeping unrelated JavaScript in separate files for maintenance.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/How_to/Author_fast-loading_HTML_pages. Licence: CC BY-SA 2.5, code examples CC0.
