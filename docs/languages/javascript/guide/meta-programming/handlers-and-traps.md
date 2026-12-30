# Meta programming: Handlers and traps

The following table summarizes the available traps available to `Proxy` objects. See the [reference pages](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Proxy/Proxy) for detailed explanations and examples.

<table class="standard-table">
  <thead>
    <tr>
      <th>Handler / trap</th>
      <th>Interceptions</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>
        `handler.getPrototypeOf()`
      </td>
      <td>
        `Object.getPrototypeOf()`<br />`Reflect.getPrototypeOf()`<br />`__proto__`<br />`Object.prototype.isPrototypeOf()`<br />`instanceof`
      </td>
    </tr>
    <tr>
      <td>
        `handler.setPrototypeOf()`
      </td>
      <td>
        `Object.setPrototypeOf()`<br />`Reflect.setPrototypeOf()`
      </td>
    </tr>
    <tr>
      <td>
        `handler.isExtensible()`
      </td>
      <td>
        `Object.isExtensible()`<br />`Reflect.isExtensible()`
      </td>
    </tr>
    <tr>
      <td>
        `handler.preventExtensions()`
      </td>
      <td>
        `Object.preventExtensions()`<br />`Reflect.preventExtensions()`
      </td>
    </tr>
    <tr>
      <td>
        `handler.getOwnPropertyDescriptor()`
      </td>
      <td>
        `Object.getOwnPropertyDescriptor()`<br />`Reflect.getOwnPropertyDescriptor()`
      </td>
    </tr>
    <tr>
      <td>
        `handler.defineProperty()`
      </td>
      <td>
        `Object.defineProperty()`<br />`Reflect.defineProperty()`
      </td>
    </tr>
    <tr>
      <td>
        `handler.has()`
      </td>
      <td>
        <dl>
          <dt>Property query</dt>
          <dd><code>foo in proxy</code></dd>
          <dt>Inherited property query</dt>
          <dd>
            <code>foo in Object.create(<var>proxy</var>)</code
            ><br />`Reflect.has()`
          </dd>
        </dl>
      </td>
    </tr>
    <tr>
      <td>
        `handler.get()`
      </td>
      <td>
        <dl>
          <dt>Property access</dt>
          <dd>
            <code><var>proxy</var>[foo]</code><br /><code
              ><var>proxy</var>.bar</code
            >
          </dd>
          <dt>Inherited property access</dt>
          <dd>
            <!-- markdownlint-disable MD011 -->
            <code>Object.create(<var>proxy</var>)[foo]</code
            ><br />`Reflect.get()`
          </dd>
        </dl>
      </td>
    </tr>
    <tr>
      <td>
        `handler.set()`
      </td>
      <td>
        <dl>
          <dt>Property assignment</dt>
          <dd>
            <code><var>proxy</var>[foo] = bar</code><br /><code
              ><var>proxy</var>.foo = bar</code
            >
          </dd>
          <dt>Inherited property assignment</dt>
          <dd>
            <code>Object.create(<var>proxy</var>)[foo] = bar</code
            ><br />`Reflect.set()`
          </dd>
            <!-- markdownlint-enable MD011 -->
        </dl>
      </td>
    </tr>
    <tr>
      <td>
        `handler.deleteProperty()`
      </td>
      <td>
        <dl>
          <dt>Property deletion</dt>
          <dd>
            <code>delete <var>proxy</var>[foo]</code><br /><code
              >delete <var>proxy</var>.foo</code
            ><br />`Reflect.deleteProperty()`
          </dd>
        </dl>
      </td>
    </tr>
    <tr>
      <td>
        `handler.ownKeys()`
      </td>
      <td>
        `Object.getOwnPropertyNames()`<br />`Object.getOwnPropertySymbols()`<br />`Object.keys()`<br />`Reflect.ownKeys()`
      </td>
    </tr>
    <tr>
      <td>
        `handler.apply()`
      </td>
      <td>
        <code>proxy(..args)</code
        ><br />`Function.prototype.apply()` and
        `Function.prototype.call()`<br />`Reflect.apply()`
      </td>
    </tr>
    <tr>
      <td>
        `handler.construct()`
      </td>
      <td>
        <code>new proxy(...args)</code
        ><br />`Reflect.construct()`
      </td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Meta_programming. Licence: CC BY-SA 2.5, code examples CC0.
