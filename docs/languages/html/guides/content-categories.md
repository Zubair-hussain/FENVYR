# Content categories

Most [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML) elements are a member of one or more **content categories** — these categories group elements that share common characteristics. This is a loose grouping (it doesn't actually create a relationship among elements of these categories), but they help define and describe the categories' shared behavior and their associated rules. It's possible for [elements to not be a member of _any_ of these categories](#elements_without_a_category).

The content categories are used to define the _content model_ of elements, in other words, what each element can take as descendants. For example, the `<p>` element can only contain _phrasing content_, while the `<div>` element can contain _flow content_. Some elements, like `<ins>`, have a [_transparent_ content model](#transparent_content_model).

There are seven main content categories, which can be summarized with the Venn diagram below:

![A Venn diagram showing how the various content categories interrelate. The following sections explain these relationships in text.](content_categories_venn.png)

> [!NOTE]
> A more detailed discussion of these content categories and their comparative functionalities is beyond the scope of this article; for that, you may wish to read the [relevant portions of the HTML specification](https://html.spec.whatwg.org/multipage/dom.html#kinds-of-content).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Content_categories. Licence: CC BY-SA 2.5, code examples CC0.
