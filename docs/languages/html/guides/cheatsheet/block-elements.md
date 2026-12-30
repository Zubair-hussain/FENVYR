# HTML cheatsheet for syntax and common tasks: Block elements

"Block elements," on the other hand, take up the entire width of a webpage. They also take up a full line of a webpage; they do not fit together side-by-side. Instead, they stack like paragraphs in an essay or toy blocks in a tower.

> [!NOTE]
> Because this cheat sheet is limited to a few elements representing specific structures or having special semantics, the [`div`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/div) element is intentionally not included — because the `div` element doesn't represent anything and doesn't have any special semantics.

<table class="standard-table">
  <thead>
    <tr>
      <th scope="col">Usage</th>
      <th scope="col">Element</th>
      <th scope="col">Example</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>A simple paragraph</td>
      <td>`<p>`</td>
      <td id="p-example">
        <pre class="brush: html">
&#x3C;p>I'm a paragraph&#x3C;/p>
&#x3C;p>I'm another paragraph&#x3C;/p></pre
        >

      </td>
    </tr>
    <tr>
      <td>An extended quotation</td>
      <td>`<blockquote>`</td>
      <td id="blockquote-example">
        <pre class="brush: html">
They said:
&#x3C;blockquote>The blockquote element indicates
an extended quotation.&#x3C;/blockquote></pre
        >

      </td>
    </tr>
    <tr>
      <td>Additional information</td>
      <td>`<details>`</td>
      <td id="details-example">
        <pre class="brush: html">
&#x3C;details>
  &#x3C;summary>HTML Cheat Sheet&#x3C;/summary>
  &#x3C;p>Inline elements&#x3C;/p>
  &#x3C;p>Block elements&#x3C;/p>
&#x3C;/details></pre
        >

      </td>
    </tr>
    <tr>
      <td>An unordered list</td>
      <td>`<ul>`</td>
      <td id="ul-example">
        <pre class="brush: html">&#x3C;ul>
  &#x3C;li>I'm an item&#x3C;/li>
  &#x3C;li>I'm another item&#x3C;/li>
&#x3C;/ul></pre>

      </td>
    </tr>
    <tr>
      <td>An ordered list</td>
      <td>`<ol>`</td>
      <td id="ol-example">
        <pre class="brush: html">&#x3C;ol>
  &#x3C;li>I'm the first item&#x3C;/li>
  &#x3C;li>I'm the second item&#x3C;/li>
&#x3C;/ol></pre>

      </td>
    </tr>
    <tr>
      <td>A definition list</td>
      <td>`<dl>`</td>
      <td id="dl-example">
        <pre class="brush: html">&#x3C;dl>
  &#x3C;dt>A Term&#x3C;/dt>
  &#x3C;dd>Definition of a term&#x3C;/dd>
  &#x3C;dt>Another Term&#x3C;/dt>
  &#x3C;dd>Definition of another term&#x3C;/dd>
&#x3C;/dl></pre>

      </td>
    </tr>
    <tr>
      <td>A horizontal rule</td>
      <td>`<hr>`</td>
      <td id="hr-example">
        <pre class="brush: html">before&#x3C;hr />after</pre>

      </td>
    </tr>
    <tr>
      <td>Text Heading</td>
      <td>
        `<&lt;h1&gt;-&lt;h6&gt;>`
      </td>
      <td id="h1-h6-example">
        <pre class="brush: html">
&#x3C;h1> This is Heading 1 &#x3C;/h1>
&#x3C;h2> This is Heading 2 &#x3C;/h2>
&#x3C;h3> This is Heading 3 &#x3C;/h3>
&#x3C;h4> This is Heading 4 &#x3C;/h4>
&#x3C;h5> This is Heading 5 &#x3C;/h5>
&#x3C;h6> This is Heading 6 &#x3C;/h6></pre
        >

      </td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Cheatsheet. Licence: CC BY-SA 2.5, code examples CC0.
