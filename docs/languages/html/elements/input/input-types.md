# `<input>` HTML input element: \<input> types

How an `<input>` works varies considerably depending on the value of its [`type`](#type) attribute, hence the different types are covered in their own separate reference pages. If this attribute is not specified, the default type adopted is `text`.

The available types are as follows:

<table class="no-markdown">
  <colgroup>
    <col />
    <col style="width: 50%" />
    <col />
  </colgroup>
  <thead>
    <tr>
      <th>Type</th>
      <th>Description</th>
      <th>Basic Examples</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>`<button>`</td>
      <td>
        A push button with no default behavior displaying the value of the <a href="#value"><code>value</code></a> attribute, empty by default.
      </td>
      <td id="examplebutton">
        <pre class="brush: html hidden">
&#x3C;input type="button" name="button" value="Button" /></pre>

      </td>
    </tr>
    <tr>
      <td>`<checkbox>`</td>
      <td>A checkbox allowing single values to be selected/deselected.</td>
      <td id="examplecheckbox">
        <pre class="brush: html hidden">
&#x3C;input type="checkbox" name="checkbox"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<color>`</td>
      <td>
        A control for specifying a color; opening a color picker when active in supporting browsers.
      </td>
      <td id="examplecolor">
        <pre class="brush: html hidden">
&#x3C;input type="color" name="color"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<date>`</td>
      <td>
        A control for entering a date (year, month, and day, with no time).
        Opens a date picker or numeric wheels for year, month, day when active
        in supporting browsers.
      </td>
      <td id="exampledate">
        <pre class="brush: html hidden">
&#x3C;input type="date" name="date"/></pre>

      </td>
    </tr>
    <tr>
      <td>
        `<datetime-local>`
      </td>
      <td>
        A control for entering a date and time, with no time zone. Opens a date
        picker or numeric wheels for date- and time-components when active in supporting browsers.
      </td>
      <td id="exampledtl">
        <pre class="brush: html hidden">
&#x3C;input type="datetime-local" name="datetime-local"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<email>`</td>
      <td>
        A field for editing an email address. Looks like a
        <code>text</code> input, but has validation parameters and relevant
        keyboard in supporting browsers and devices with dynamic keyboards.
      </td>
      <td id="exampleemail">
        <pre class="brush: html hidden">
&#x3C;input type="email" name="email"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<file>`</td>
      <td>
        A control that lets the user select a file.
        Use the <a href="#accept"><code>accept</code></a> attribute to define the types of files that the control can select.
      </td>
      <td id="examplefile">
        <pre class="brush: html hidden">
&#x3C;input type="file" accept="image/*, text/*" name="file"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<hidden>`</td>
      <td>
        A control that is not displayed but whose value is submitted to the
        server. There is an example in the next column, but it's hidden!
      </td>
      <td id="examplehidden">
        <pre class="brush: html hidden">
&#x3C;input id="userId" name="userId" type="hidden" value="abc123" /></pre
        >

      </td>
    </tr>
    <tr>
      <td>`<image>`</td>
      <td>
        A graphical <code>submit</code> button. Displays an image defined by the <code>src</code> attribute.
        The <a href="#alt"><code>alt</code></a> attribute displays if the image <a href="#src"><code>src</code></a> is missing.
      </td>
      <td id="exampleimage">
        <pre class="brush: html hidden">
&#x3C;input type="image" name="image" src="" alt="image input"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<month>`</td>
      <td>A control for entering a month and year, with no time zone.</td>
      <td id="examplemonth">
        <pre class="brush: html hidden">
&#x3C;input type="month" name="month"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<number>`</td>
      <td>
        A control for entering a number. Displays a spinner and adds default
        validation. Displays a numeric keypad in some devices
        with dynamic keypads.
      </td>
      <td id="examplenumber">
        <pre class="brush: html hidden">
&#x3C;input type="number" name="number"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<password>`</td>
      <td>
        A single-line text field whose value is obscured.
        Will alert user if site is not secure.
      </td>
      <td id="examplepassword">
        <pre class="brush: html hidden">
&#x3C;input type="password" name="password"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<radio>`</td>
      <td>
        A radio button, allowing a single value to be selected out of multiple choices with the same <a href="#name"><code>name</code></a> value.
      </td>
      <td id="exampleradio">
        <pre class="brush: html hidden">
&#x3C;input type="radio" name="radio"/></pre
        >

      </td>
    </tr>
    <tr>
      <td>`<range>`</td>
      <td>
        A control for entering a number whose exact value is not important.
        Displays as a range widget defaulting to the middle value.
        Used in conjunction <a href="#min"><code>min</code></a> and <a href="#max"><code>max</code></a> to define the range of acceptable values.
      </td>
      <td id="examplerange">
        <pre class="brush: html hidden">
&#x3C;input type="range" name="range" min="0" max="25"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<reset>`</td>
      <td>
        A button that resets the contents of the form to default values. Not recommended.
      </td>
      <td id="examplereset">
        <pre class="brush: html hidden">
&#x3C;input type="reset" name="reset"/></pre
        >

      </td>
    </tr>
    <tr>
      <td>`<search>`</td>
      <td>
        A single-line text field for entering search strings. Line-breaks are
        automatically removed from the input value. May include a delete icon in
        supporting browsers that can be used to clear the field. Displays a
        search icon instead of enter key on some devices with dynamic keypads.
      </td>
      <td id="examplesearch">
        <pre class="brush: html hidden">
&#x3C;input type="search" name="search"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<submit>`</td>
      <td>A button that submits the form.</td>
      <td id="examplesubmit">
        <pre class="brush: html hidden">
&#x3C;input type="submit" name="submit"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<tel>`</td>
      <td>
        A control for entering a telephone number. Displays a telephone keypad
        in some devices with dynamic keypads.
      </td>
      <td id="exampletel">
        <pre class="brush: html hidden">
&#x3C;input type="tel" name="tel"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<text>`</td>
      <td>
        The default value. A single-line text field. Line-breaks are
        automatically removed from the input value.
      </td>
      <td id="exampletext">
        <pre class="brush: html hidden">
&#x3C;input type="text" name="text"/></pre
        >

      </td>
    </tr>
    <tr>
      <td>`<time>`</td>
      <td>A control for entering a time value with no time zone.</td>
      <td id="exampletime">
        <pre class="brush: html hidden">
&#x3C;input type="time" name="time"/></pre>

      </td>
    </tr>
    <tr>
      <td>`<url>`</td>
      <td>
        A field for entering a URL. Looks like a <code>text</code> input, but
        has validation parameters and relevant keyboard in supporting browsers
        and devices with dynamic keyboards.
      </td>
      <td id="exampleurl">
        <pre class="brush: html hidden">
&#x3C;input type="url" name="url"/></pre
        >

      </td>
    </tr>
    <tr>
      <td>`<week>`</td>
      <td>
        A control for entering a date consisting of a week-year number and a week number with no time zone.
      </td>
      <td id="exampleweek">
        <pre class="brush: html hidden">
&#x3C;input type="week" name="week"/></pre>

      </td>
    </tr>
    <tr>
      <th colspan="3">Obsolete values</th>
    </tr>
    <tr>
      <td><code>datetime</code> (deprecated)</td>
      <td>
        A control for entering a date and time (hour, minute, second, and fraction of a second) based on UTC time zone.
      </td>
      <td id="exampledatetime">
        <pre class="brush: html hidden">
&#x3C;input type="datetime" name="datetime"/></pre>

      </td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input. Licence: CC BY-SA 2.5, code examples CC0.
