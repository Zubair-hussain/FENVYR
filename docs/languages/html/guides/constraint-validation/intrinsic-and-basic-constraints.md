# Using HTML form validation and the Constraint Validation API: Intrinsic and basic constraints

In HTML, basic constraints are declared in two ways:

- By choosing the most semantically appropriate value for the [`type`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#type) attribute of the `<input>` element, e.g., choosing the `email` type automatically creates a constraint that checks whether the value is a valid email address.
- By setting values on validation-related attributes, allowing basic constraints to be described without the need for JavaScript.

### Semantic input types

The intrinsic constraints for the [`type`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#type) attribute are:

| Input type                                                                    | Constraint description                                                                                                                                                           | Associated violation                                                                    |
| ----------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| [`<input type="URL">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/url)     | The value must be an absolute [URL](https://developer.mozilla.org/en-US/docs/Learn_web_development/Howto/Web_mechanics/What_is_a_URL), as defined in the [URL Living Standard](https://url.spec.whatwg.org/). | **[TypeMismatch](https://developer.mozilla.org/en-US/docs/Web/API/ValidityState/typeMismatch)** constraint violation |
| [`<input type="email">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/email) | The value must be a syntactically valid email address, which generally has the format `username@hostname.tld` but can also be local such as `username@hostname`.                 | **[TypeMismatch](https://developer.mozilla.org/en-US/docs/Web/API/ValidityState/typeMismatch)** constraint violation |

For the `email` input type, if the [`multiple`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#multiple) attribute is set, several values can be set as a comma-separated list. If any of the values in the list do not satisfy the condition described here, the **Type mismatch** constraint violation is triggered.

Note that most input types don't have intrinsic constraints, as some are barred from constraint validation or have a sanitization algorithm transforming incorrect values to a correct default.

### Validation-related attributes

In addition to the `type` attribute described above, the following attributes are used to describe basic constraints:

<table class="standard-table">
  <thead>
    <tr>
      <th scope="col">Attribute</th>
      <th scope="col">Input types supporting the attribute</th>
      <th scope="col">Possible values</th>
      <th scope="col">Constraint description</th>
      <th scope="col">Associated violation</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>
        <code
          ><a href="/en-US/docs/Web/HTML/Reference/Attributes/pattern">pattern</a></code
        >
      </td>
      <td>
        <code>text</code>, <code>search</code>, <code>url</code>,
        <code>tel</code>, <code>email</code>, <code>password</code>
      </td>
      <td>
        A
        <a href="/en-US/docs/Web/JavaScript/Guide/Regular_expressions"
          >JavaScript regular expression</a
        >
        (compiled with the `global`, `ignoreCase`, and
        `multiline` flags <em>disabled</em>)
      </td>
      <td>The value must match the pattern.</td>
      <td>
        <a href="/en-US/docs/Web/API/ValidityState/patternMismatch"
          ><strong><code>patternMismatch</code></strong></a
        >
        constraint violation
      </td>
    </tr>
    <tr>
      <td rowspan="3">
        <code><a href="/en-US/docs/Web/HTML/Reference/Attributes/min">min</a></code>
      </td>
      <td><code>range</code>, <code>number</code></td>
      <td>A valid number</td>
      <td rowspan="3">The value must be greater than or equal to the value.</td>
      <td rowspan="3">
        <strong
          ><code
            ><a href="/en-US/docs/Web/API/ValidityState/rangeUnderflow"
              >rangeUnderflow</a
            ></code
          ></strong
        >
        constraint violation
      </td>
    </tr>
    <tr>
      <td><code>date</code>, <code>month</code>, <code>week</code></td>
      <td>A valid date</td>
    </tr>
    <tr>
      <td>
        <code>datetime-local</code>, <code>time</code>
      </td>
      <td>A valid date and time</td>
    </tr>
    <tr>
      <td rowspan="3">
        <code><a href="/en-US/docs/Web/HTML/Reference/Attributes/max">max</a></code>
      </td>
      <td><code>range</code>, <code>number</code></td>
      <td>A valid number</td>
      <td rowspan="3">The value must be less than or equal to the value</td>
      <td rowspan="3">
        <strong
          ><code
            ><a href="/en-US/docs/Web/API/ValidityState/rangeOverflow"
              >rangeOverflow</a
            ></code
          ></strong
        >
        constraint violation
      </td>
    </tr>
    <tr>
      <td><code>date</code>, <code>month</code>, <code>week</code></td>
      <td>A valid date</td>
    </tr>
    <tr>
      <td>
        <code>datetime-local</code>, <code>time</code>
      </td>
      <td>A valid date and time</td>
    </tr>
    <tr>
      <td>
        <code
          ><a href="/en-US/docs/Web/HTML/Reference/Attributes/required">required</a></code
        >
      </td>
      <td>
        <code>text</code>, <code>search</code>, <code>url</code>,
        <code>tel</code>, <code>email</code>, <code>password</code>,
        <code>date</code>, <code>datetime-local</code>,
        <code>month</code>, <code>week</code>, <code>time</code>,
        <code>number</code>, <code>checkbox</code>, <code>radio</code>,
        <code>file</code>; also on the `<select>` and
        `<textarea>` elements
      </td>
      <td>
        <em>none</em> as it is a Boolean attribute: its presence means
        <em>true</em>, its absence means <em>false</em>
      </td>
      <td>There must be a value (if set).</td>
      <td>
        <strong
          ><code
            ><a href="/en-US/docs/Web/API/ValidityState/valueMissing"
              >valueMissing</a
            ></code
          ></strong
        >
        constraint violation
      </td>
    </tr>
    <tr>
      <td rowspan="5">
        <code><a href="/en-US/docs/Web/HTML/Reference/Attributes/step">step</a></code>
      </td>
      <td><code>date</code></td>
      <td>An integer number of days</td>
      <td rowspan="5">
        Unless the step is set to the <code>any</code> literal, the value must
        be <strong>min</strong> + an integral multiple of the step.
      </td>
      <td rowspan="5">
        <strong
          ><code
            ><a href="/en-US/docs/Web/API/ValidityState/stepMismatch"
              >stepMismatch</a
            ></code
          ></strong
        >
        constraint violation
      </td>
    </tr>
    <tr>
      <td><code>month</code></td>
      <td>An integer number of months</td>
    </tr>
    <tr>
      <td><code>week</code></td>
      <td>An integer number of weeks</td>
    </tr>
    <tr>
      <td>
        <code>datetime-local</code>, <code>time</code>
      </td>
      <td>An integer number of seconds</td>
    </tr>
    <tr>
      <td><code>range</code>, <code>number</code></td>
      <td>An integer</td>
    </tr>
    <tr>
      <td>
        <code
          ><a href="/en-US/docs/Web/HTML/Reference/Attributes/minlength"
            >minlength</a
          ></code
        >
      </td>
      <td>
        <code>text</code>, <code>search</code>, <code>url</code>,
        <code>tel</code>, <code>email</code>, <code>password</code>; also on the
        `<textarea>` element
      </td>
      <td>An integer length</td>
      <td>
        The number of characters (code points) must not be less than the value
        of the attribute, if non-empty. All newlines are normalized to a single
        character (as opposed to CRLF pairs) for
        `<textarea>`.
      </td>
      <td>
        <strong
          ><code
            ><a href="/en-US/docs/Web/API/ValidityState/tooShort"
              >tooShort</a
            ></code
          ></strong
        >
        constraint violation
      </td>
    </tr>
    <tr>
      <td>
        <code
          ><a href="/en-US/docs/Web/HTML/Reference/Attributes/maxlength"
            >maxlength</a
          ></code
        >
      </td>
      <td>
        <code>text</code>, <code>search</code>, <code>url</code>,
        <code>tel</code>, <code>email</code>, <code>password</code>; also on the
        `<textarea>` element
      </td>
      <td>An integer length</td>
      <td>
        The number of characters (code points) must not exceed the value of the
        attribute.
      </td>
      <td>
        <strong
          ><code
            ><a href="/en-US/docs/Web/API/ValidityState/tooLong"
              >tooLong</a
            ></code
          ></strong
        >
        constraint violation
      </td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Constraint_validation. Licence: CC BY-SA 2.5, code examples CC0.
