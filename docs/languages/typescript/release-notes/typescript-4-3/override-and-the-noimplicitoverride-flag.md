# Separate Write Types on Properties: override and the --noImplicitOverride Flag

When extending classes in JavaScript, the language makes it super easy (pun intended) to override methods - but unfortunately, there are some mistakes that you can run into.

One big one is missing renames.
For example, take the following classes:

```ts
class SomeComponent {
  show() {
    // ...
  }
  hide() {
    // ...
  }
}

class SpecializedComponent extends SomeComponent {
  show() {
    // ...
  }
  hide() {
    // ...
  }
}
```

`SpecializedComponent` subclasses `SomeComponent`, and overrides the `show` and `hide` methods.
What happens if someone decides to rip out `show` and `hide` and replace them with a single method?

```diff
 class SomeComponent {
-    show() {
-        // ...
-    }
-    hide() {
-        // ...
-    }
+    setVisible(value: boolean) {
+        // ...
+    }
 }
 class SpecializedComponent extends SomeComponent {
     show() {
         // ...
     }
     hide() {
         // ...
     }
 }
```

_Oh no!_
Our `SpecializedComponent` didn't get updated.
Now it's just adding these two useless `show` and `hide` methods that probably won't get called.

Part of the issue here is that a user can't make it clear whether they meant to add a new method, or to override an existing one.
That's why TypeScript 4.3 adds the `override` keyword.

```ts
class SpecializedComponent extends SomeComponent {
    override show() {
        // ...
    }
    override hide() {
        // ...
    }
}
```

When a method is marked with `override`, TypeScript will always make sure that a method with the same name exists in a the base class.

```ts
// @noImplicitOverride
// @errors: 4113
class SomeComponent {
    setVisible(value: boolean) {
        // ...
    }
}
class SpecializedComponent extends SomeComponent {
    override show() {

    }
}
```

This is a big improvement, but it doesn't help if you _forget_ to write `override` on a method - and that's a big mistake users can run into also.

For example, you might accidentally "trample over" a method that exists in a base class without realizing it.

```ts
class Base {
  someHelperMethod() {
    // ...
  }
}

class Derived extends Base {
  // Oops! We weren't trying to override here,
  // we just needed to write a local helper method.
  someHelperMethod() {
    // ...
  }
}
```

That's why TypeScript 4.3 _also_ provides a new [`noImplicitOverride`](/tsconfig#noImplicitOverride) flag.
When this option is turned on, it becomes an error to override any method from a superclass unless you explicitly use an `override` keyword.
In that last example, TypeScript would error under [`noImplicitOverride`](/tsconfig#noImplicitOverride), and give us a clue that we probably need to rename our method inside of `Derived`.

We'd like to extend our thanks to our community for the implementation here.
The work for these items was implemented in [a pull request](https://github.com/microsoft/TypeScript/pull/39669) by [Wenlu Wang](https://github.com/Kingwl), though an earlier pull request implementing only the `override` keyword by [Paul Cody Johnston](https://github.com/pcj) served as a basis for direction and discussion.
We extend our gratitude for putting in the time for these features.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.3.html. Licence: CC BY 4.0, code MIT.
