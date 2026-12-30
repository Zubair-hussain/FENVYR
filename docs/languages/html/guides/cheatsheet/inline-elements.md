# HTML cheatsheet for syntax and common tasks: Inline elements

An "element" is a single part of a webpage. Some elements are large and hold smaller elements like containers. Some elements are small and are "nested" inside larger ones. By default, "inline elements" appear next to one another in a webpage. They take up only as much width as they need in a page and fit together horizontally like words in a sentence or books shelved side-by-side in a row. All inline elements can be placed within the `<body>` element.

<table class="standard-table">
  <caption>Inline elements: usage and examples</caption>
  <thead>
    <tr>
      <th scope="col">Usage</th>
      <th scope="col">Element</th>
      <th scope="col">Example</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>A link</td>
      <td>`<a>`</td>
      <td id="a-example">
        <pre class="brush: html">
&#x3C;a href="https://example.org">
A link to example.org&#x3C;/a>.</pre
        >

      </td>
    </tr>
    <tr>
      <td>An image</td>
      <td>`<img>`</td>
      <td id="img-example">
        <pre class="brush: html">&#x3C;img src="beast.png" width="50" /></pre>

      </td>
    </tr>
    <tr>
      <td>An inline container</td>
      <td>`<span>`</td>
      <td id="span-example">
        <pre class="brush: html">
Used to group elements: for example,
to &#x3C;span style="color:blue">style
them&#x3C;/span>.</pre
        >

      </td>
    </tr>
    <tr>
      <td>Emphasize text</td>
      <td>`<em>`</td>
      <td id="em-example">
        <pre class="brush: html">&#x3C;em>I'm posh&#x3C;/em>.</pre>

      </td>
    </tr>
    <tr>
      <td>Italic text</td>
      <td>`<i>`</td>
      <td id="i-example">
        <pre class="brush: html">
Mark a phrase in &#x3C;i>italics&#x3C;/i>.</pre
        >

      </td>
    </tr>
    <tr>
      <td>Bold text</td>
      <td>`<b>`</td>
      <td id="b-example">
        <pre class="brush: html">Bold &#x3C;b>a word or phrase&#x3C;/b>.</pre>

      </td>
    </tr>
    <tr>
      <td>Important text</td>
      <td>`<strong>`</td>
      <td id="strong-example">
        <pre class="brush: html">&#x3C;strong>I'm important!&#x3C;/strong></pre>

      </td>
    </tr>
    <tr>
      <td>Highlight text</td>
      <td>`<mark>`</td>
      <td id="mark-example">
        <pre class="brush: html">&#x3C;mark>Notice me!&#x3C;/mark></pre>

      </td>
    </tr>
    <tr>
      <td>Strikethrough text</td>
      <td>`<s>`</td>
      <td id="s-example">
        <pre class="brush: html">&#x3C;s>I'm irrelevant.&#x3C;/s></pre>

      </td>
    </tr>
    <tr>
      <td>Subscript</td>
      <td>`<sub>`</td>
      <td id="sub-example">
        <pre class="brush: html">H&#x3C;sub>2&#x3C;/sub>O</pre>

      </td>
    </tr>
    <tr>
      <td>Small text</td>
      <td>`<small>`</td>
      <td id="small-example">
        <pre class="brush: html">
Used to represent the &#x3C;small>small
print &#x3C;/small>of a document.</pre
        >

      </td>
    </tr>
    <tr>
      <td>Address</td>
      <td>`<address>`</td>
      <td id="address-example">
        <pre class="brush: html">
&#x3C;address>Main street 67&#x3C;/address></pre
        >

      </td>
    </tr>
    <tr>
      <td>Textual citation</td>
      <td>`<cite>`</td>
      <td id="cite-example">
        <pre class="brush: html">
For more monsters,
see &#x3C;cite>The Monster Book of Monsters&#x3C;/cite>.</pre
        >

      </td>
    </tr>
    <tr>
      <td>Superscript</td>
      <td>`<sup>`</td>
      <td id="sup-example">
        <pre class="brush: html">x&#x3C;sup>2&#x3C;/sup></pre>

      </td>
    </tr>
    <tr>
      <td>Inline quotation</td>
      <td>`<q>`</td>
      <td id="q-example">
        <pre class="brush: html">&#x3C;q>Me?&#x3C;/q>, she said.</pre>

      </td>
    </tr>
    <tr>
      <td>A line break</td>
      <td>`<br>`</td>
      <td id="br-example">
        <pre class="brush: html">Line 1&#x3C;br />Line 2</pre>

      </td>
    </tr>
    <tr>
      <td>A possible line break</td>
      <td>`<wbr>`</td>
      <td id="wbr-example">
        <pre class="brush: html">
&#x3C;div style="width: 200px">
  Llanfair&#x3C;wbr />pwllgwyngyll&#x3C;wbr />gogerychwyrndrobwllllantysiliogogogoch.
&#x3C;/div></pre
        >

      </td>
    </tr>
    <tr>
      <td>Date</td>
      <td>`<time>`</td>
      <td id="time-example">
        <pre class="brush: html">
Used to format the date. For example:
&#x3C;time datetime="2020-05-24">
published on 23-05-2020&#x3C;/time>.</pre
        >

      </td>
    </tr>
    <tr>
      <td>Code format</td>
      <td>`<code>`</td>
      <td id="code-example">
        <pre class="brush: html">
This text is in normal format,
but &#x3C;code>this text is in code
format&#x3C;/code>.</pre
        >

      </td>
    </tr>
    <tr>
      <td>Audio</td>
      <td>`<audio>`</td>
      <td id="audio-example">
        <pre class="brush: html">
&#x3C;audio controls>
  &#x3C;source src="/shared-assets/audio/t-rex-roar.mp3" type="audio/mpeg" />
&#x3C;/audio>
        </pre>

      </td>
    </tr>
    <tr>
      <td>Video</td>
      <td>`<video>`</td>
      <td id="video-example">
        <pre class="brush: html">
&#x3C;video controls width="250"
  src="/shared-assets/videos/flower.webm" >
  &#x3C;a href="/shared-assets/videos/flower.webm">Download WebM video&#x3C;/a>
&#x3C;/video></pre
        >

      </td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Cheatsheet. Licence: CC BY-SA 2.5, code examples CC0.
