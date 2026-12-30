# Available Checkers: Experimental Checkers

*These are checkers with known issues or limitations that keep them from being on by default. They are likely to have false positives. Bug reports and especially patches are welcome.*

### alpha.clone

#### alpha.clone.CloneChecker (C, C++, ObjC)

Reports similar pieces of code.

```c
void log();

int max(int a, int b) { // warn
  log();
  if (a > b)
    return a;
  return b;
}

int maxClone(int x, int y) { // similar code here
  log();
  if (x > y)
    return x;
  return y;
}
```

### alpha.core

#### alpha.core.BoolAssignment (ObjC)

Warn about assigning non-{0,1} values to boolean variables.

```objc
void test() {
  BOOL b = -1; // warn
}
```

#### alpha.core.C11Lock

Similarly to `alpha.unix.PthreadLock`, checks for
the locking/unlocking of `mtx_t` mutexes.

```cpp
mtx_t mtx1;

void bad1(void)
{
  mtx_lock(&mtx1);
  mtx_lock(&mtx1); // warn: This lock has already been acquired
}
```

#### alpha.core.CastToStruct (C, C++)

Check for cast from non-struct pointer to struct pointer.

```cpp
// C
struct s {};

void test(int *p) {
  struct s *ps = (struct s *) p; // warn
}

// C++
class c {};

void test(int *p) {
  c *pc = (c *) p; // warn
}
```

#### alpha.core.Conversion (C, C++, ObjC)

Loss of sign/precision in implicit conversions.

```c
void test(unsigned U, signed S) {
  if (S > 10) {
    if (U < S) {
    }
  }
  if (S < -10) {
    if (U < S) { // warn (loss of sign)
    }
  }
}

void test() {
  long long A = 1LL << 60;
  short X = A; // warn (loss of precision)
}
```

#### alpha.core.DynamicTypeChecker (ObjC)

Check for cases where the dynamic and the static type of an object are unrelated.

```objc
id date = [NSDate date];

// Warning: Object has a dynamic type 'NSDate *' which is
// incompatible with static type 'NSNumber *'"
NSNumber *number = date;
[number doubleValue];
```

#### alpha.core.PointerArithm (C)

Check for pointer arithmetic on locations other than array elements.

```c
void test() {
  int x;
  int *p;
  p = &x + 1; // warn
}
```

#### alpha.core.StackAddressAsyncEscape (ObjC)

Check that addresses to stack memory do not escape the function that involves dispatch_after or dispatch_async.
This checker is a part of `core.StackAddressEscape`, but is temporarily disabled until some false positives are fixed.

```c
dispatch_block_t test_block_inside_block_async_leak() {
  int x = 123;
  void (^inner)(void) = ^void(void) {
    int y = x;
    ++y;
  };
  void (^outer)(void) = ^void(void) {
    int z = x;
    ++z;
    inner();
  };
  return outer; // warn: address of stack-allocated block is captured by a
                //       returned block
}
```

#### alpha.core.StdVariant (C++)

Check if a value of active type is retrieved from an `std::variant` instance with `std::get`.
In case of bad variant type access (the accessed type differs from the active type)
a warning is emitted. Currently, this checker does not take exception handling into account.

```cpp
void test() {
  std::variant<int, char> v = 25;
  char c = stg::get<char>(v); // warn: "int" is the active alternative
}
```

#### alpha.core.TestAfterDivZero (C)

Check for division by variable that is later compared against 0.
Either the comparison is useless or there is division by zero.

```c
void test(int x) {
  var = 77 / x;
  if (x == 0) { } // warn
}
```

#### alpha.core.UseAfterLifetimeEnd (C, C++)

Check for returned pointers and references that are bound to an object whose
lifetime ends when the function returns. The checker only analyzes code that
is annotated with the `[[clang::lifetimebound]]` attribute. The annotation
tells the checker which object the returned value is bound to.

```cpp
int *bound(int *p [[clang::lifetimebound]]);

int *direct_return() {
  int i = 5; // note: 'i' initialized here
  return bound(&i); // warn: returning value bound to 'i' that will go out of scope
}
```

The attribute states that the returned value is dangling after the lifetime
of the annotated parameter, or of the implicit object argument, has ended.
Refer to the [documentation](../AttributeReference.md#lifetimebound)
of this Clang attribute.

```cpp
struct Wrapper {
  int value;
  int &get() [[clang::lifetimebound]];
};

int &method_return() {
  Wrapper w;
  return w.get(); // warn: returning value bound to 'w' that will go out of scope
}
```

**Related Checkers**

`core-stackaddressescape` reports returning the address of a local object
directly. This checker extends that detection through functions that are
annotated with `[[clang::lifetimebound]]`.

`core-stackuseafterscope` reports use-after-scope errors anywhere in
the function and does not rely on annotations. This checker reports the value
that is returned from the function.

`cplusplus-innerpointer` reports similar errors for inner pointers of C++
containers that are used after re/deallocation without relying on annotations.

```cpp
void consume(std::string);

void deref_inner_pointer() {
  std::string s = "some string";
  const char *c = s.data();
  s = "a new string";
  consume(c); // warn: Inner pointer of container used after re/deallocation
}
```

**Limitations**

The checker trusts the annotation, so any incorrect annotation can cause false
positives.

A dangling pointer that is stored in a compound value is never reported
regardless of how the value is used. This includes struct fields and arrays of
pointers.

Only objects whose memory region is on the stack are tracked. A returned value
that is bound to heap-allocated memory is not reported.

#### alpha.core.StoreToImmutable (C, C++)

Check for writes to immutable memory regions. This implements part of SEI CERT Rule ENV30-C.

This checker detects attempts to write to memory regions that are marked as immutable,
including const variables, string literals, and other const-qualified memory.

**Solution**

Avoid writing to const-qualified memory regions. If you need to modify the data,
remove the const qualifier from the original declaration or use a mutable copy.

### alpha.cplusplus

#### alpha.cplusplus.DeleteWithNonVirtualDtor (C++)

Reports destructions of polymorphic objects with a non-virtual destructor in their base class.

```cpp
class NonVirtual {};
class NVDerived : public NonVirtual {};

NonVirtual *create() {
  NonVirtual *x = new NVDerived(); // note: Casting from 'NVDerived' to
                                   //       'NonVirtual' here
  return x;
}

void foo() {
  NonVirtual *x = create();
  delete x; // warn: destruction of a polymorphic object with no virtual
            //       destructor
}
```

#### alpha.cplusplus.InvalidatedIterator (C++)

Check for use of invalidated iterators.

```cpp
void bad_copy_assign_operator_list1(std::list &L1,
                                    const std::list &L2) {
  auto i0 = L1.cbegin();
  L1 = L2;
  *i0; // warn: invalidated iterator accessed
}
```

#### alpha.cplusplus.IteratorRange (C++)

Check for iterators used outside their valid ranges.

```cpp
void simple_bad_end(const std::vector &v) {
  auto i = v.end();
  *i; // warn: iterator accessed outside of its range
}
```

#### alpha.cplusplus.MismatchedIterator (C++)

Check for use of iterators of different containers where iterators of the same container are expected.

```cpp
void bad_insert3(std::vector &v1, std::vector &v2) {
  v2.insert(v1.cbegin(), v2.cbegin(), v2.cend()); // warn: container accessed
                                                  //       using foreign
                                                  //       iterator argument
  v1.insert(v1.cbegin(), v1.cbegin(), v2.cend()); // warn: iterators of
                                                  //       different containers
                                                  //       used where the same
                                                  //       container is
                                                  //       expected
  v1.insert(v1.cbegin(), v2.cbegin(), v1.cend()); // warn: iterators of
                                                  //       different containers
                                                  //       used where the same
                                                  //       container is
                                                  //       expected
}
```

#### alpha.cplusplus.SmartPtr (C++)

Check for dereference of null smart pointers.

```cpp
void deref_smart_ptr() {
  std::unique_ptr<int> P;
  *P; // warn: dereference of a default constructed smart unique_ptr
}
```

### alpha.deadcode

#### alpha.deadcode.UnreachableCode (C, C++)

Check unreachable code.

```cpp
// C
int test() {
  int x = 1;
  while(x);
  return x; // warn
}

// C++
void test() {
  int a = 2;

  while (a > 1)
    a--;

  if (a > 1)
    a++; // warn
}

// Objective-C
void test(id x) {
  return;
  [x retain]; // warn
}
```

### alpha.fuchsia

#### alpha.fuchsia.Lock

Similarly to `alpha.unix.PthreadLock`, checks for
the locking/unlocking of fuchsia mutexes.

```cpp
spin_lock_t mtx1;

void bad1(void)
{
  spin_lock(&mtx1);
  spin_lock(&mtx1);    // warn: This lock has already been acquired
}
```

### alpha.llvm

#### alpha.llvm.Conventions

Check code for LLVM codebase conventions:

- A StringRef should not be bound to a temporary std::string whose lifetime is shorter than the StringRef's.
- Clang AST nodes should not have fields that can allocate memory.

### alpha.osx

#### alpha.osx.cocoa.DirectIvarAssignment (ObjC)

Check for direct assignments to instance variables.

```objc
@interface MyClass : NSObject {}
@property (readonly) id A;
- (void) foo;
@end

@implementation MyClass
- (void) foo {
  _A = 0; // warn
}
@end
```

#### alpha.osx.cocoa.DirectIvarAssignmentForAnnotatedFunctions (ObjC)

Check for direct assignments to instance variables in
the methods annotated with `objc_no_direct_instance_variable_assignment`.

```objc
@interface MyClass : NSObject {}
@property (readonly) id A;
- (void) fAnnotated __attribute__((
    annotate("objc_no_direct_instance_variable_assignment")));
- (void) fNotAnnotated;
@end

@implementation MyClass
- (void) fAnnotated {
  _A = 0; // warn
}
- (void) fNotAnnotated {
  _A = 0; // no warn
}
@end
```

#### alpha.osx.cocoa.InstanceVariableInvalidation (ObjC)

Check that the invalidatable instance variables are
invalidated in the methods annotated with objc_instance_variable_invalidator.

```objc
@protocol Invalidation <NSObject>
- (void) invalidate
  __attribute__((annotate("objc_instance_variable_invalidator")));
@end

@interface InvalidationImpObj : NSObject <Invalidation>
@end

@interface SubclassInvalidationImpObj : InvalidationImpObj {
  InvalidationImpObj *var;
}
- (void)invalidate;
@end

@implementation SubclassInvalidationImpObj
- (void) invalidate {}
@end
// warn: var needs to be invalidated or set to nil
```

#### alpha.osx.cocoa.MissingInvalidationMethod (ObjC)

Check that the invalidation methods are present in classes that contain invalidatable instance variables.

```objc
@protocol Invalidation <NSObject>
- (void)invalidate
  __attribute__((annotate("objc_instance_variable_invalidator")));
@end

@interface NeedInvalidation : NSObject <Invalidation>
@end

@interface MissingInvalidationMethodDecl : NSObject {
  NeedInvalidation *Var; // warn
}
@end

@implementation MissingInvalidationMethodDecl
@end
```

#### alpha.osx.cocoa.localizability.PluralMisuseChecker (ObjC)

Warns against using one vs. many plural pattern in code when generating localized strings.

```objc
NSString *reminderText =
  NSLocalizedString(@"None", @"Indicates no reminders");
if (reminderCount == 1) {
  // Warning: Plural cases are not supported across all languages.
  // Use a .stringsdict file instead
  reminderText =
    NSLocalizedString(@"1 Reminder", @"Indicates single reminder");
} else if (reminderCount >= 2) {
  // Warning: Plural cases are not supported across all languages.
  // Use a .stringsdict file instead
  reminderText =
    [NSString stringWithFormat:
      NSLocalizedString(@"%@ Reminders", @"Indicates multiple reminders"),
        reminderCount];
}
```

### alpha.security

#### alpha.security.ReturnPtrRange (C)

Check for an out-of-bound pointer being returned to callers.

```c
static int A[10];

int *test() {
  int *p = A + 10;
  return p; // warn
}

int test(void) {
  int x;
  return x; // warn: undefined or garbage returned
}
```

### alpha.unix

#### alpha.unix.PthreadLock (C)

Simple lock -> unlock checker.
Applies to: `pthread_mutex_lock, pthread_rwlock_rdlock, pthread_rwlock_wrlock, lck_mtx_lock, lck_rw_lock_exclusive`
`lck_rw_lock_shared, pthread_mutex_trylock, pthread_rwlock_tryrdlock, pthread_rwlock_tryrwlock, lck_mtx_try_lock,
lck_rw_try_lock_exclusive, lck_rw_try_lock_shared, pthread_mutex_unlock, pthread_rwlock_unlock, lck_mtx_unlock, lck_rw_done`.

**Options**

- `WarnOnLockOrderReversal` (boolean). If set to true, the checker will warn
  on non-LIFO unlock order (possible lock order reversal). Defaults to false
  because detecting real lock order violations requires cross-path analysis of
  acquisition order, which the analyzer's single-path engine does not support.

```c
pthread_mutex_t mtx;

void test() {
  pthread_mutex_lock(&mtx);
  pthread_mutex_lock(&mtx);
    // warn: this lock has already been acquired
}

// The following warnings require WarnOnLockOrderReversal=true:

lck_mtx_t lck1, lck2;

void test() {
  lck_mtx_lock(&lck1);
  lck_mtx_lock(&lck2);
  lck_mtx_unlock(&lck1);
    // warn: this was not the most recently acquired lock
}

lck_mtx_t lck1, lck2;

void test() {
  if (lck_mtx_try_lock(&lck1) == 0)
    return;

  lck_mtx_lock(&lck2);
  lck_mtx_unlock(&lck1);
    // warn: this was not the most recently acquired lock
}
```

#### alpha.unix.cstring.BufferOverlap (C)

Checks for overlap in two buffer arguments. Applies to: `memcpy, mempcpy, wmemcpy, wmempcpy`.

```c
void test() {
  int a[4] = {0};
  memcpy(a + 2, a + 1, 8); // warn
}
```

#### alpha.unix.cstring.OutOfBounds (C)

Check for out-of-bounds access in string functions, such as:
`memcpy, bcopy, strcpy, strncpy, strcat, strncat, memmove, memcmp, memset` and more.

This check also works with string literals, except there is a known bug in that
the analyzer cannot detect embedded NULL characters when determining the string length.

```c
void test1() {
  const char str[] = "Hello world";
  char buffer[] = "Hello world";
  memcpy(buffer, str, sizeof(str) + 1); // warn
}

void test2() {
  const char str[] = "Hello world";
  char buffer[] = "Helloworld";
  memcpy(buffer, str, sizeof(str)); // warn
}
```

### alpha.WebKit

#### alpha.webkit.ForwardDeclChecker

Check for local variables, member variables, and function arguments that are forward declared.

```cpp
struct Obj;
Obj* provide();

struct Foo {
  Obj* ptr; // warn
};

 void foo() {
   Obj* obj = provide(); // warn
   consume(obj); // warn
 }
```

#### alpha.webkit.MemoryUnsafeCastChecker

Check for all casts from a base type to its derived type as these might be memory-unsafe.

Example:

```cpp
class Base { };
class Derived : public Base { };

void f(Base* base) {
    Derived* derived = static_cast<Derived*>(base); // ERROR
}
```

For all cast operations (C-style casts, static_cast, reinterpret_cast, dynamic_cast), if the source type a `Base*` and the destination type is `Derived*`, where `Derived` inherits from `Base`, the static analyzer should signal an error.

This applies to:

- C structs, C++ structs and classes, and Objective-C classes and protocols.
- Pointers and references.
- Inside template instantiations and macro expansions that are visible to the compiler.

For types like this, instead of using built in casts, the programmer will use helper functions that internally perform the appropriate type check and disable static analysis.

#### alpha.webkit.NoDeleteChecker

Check that `[[clang::annotate_type("webkit.nodelete")]]` annotation does not appear on a function which could delete an object.

```cpp
void [[clang::annotate_type("webkit.nodelete")]] someFunction(RefCountable* obj) { // warn
  delete obj;
};

Foo [[clang::annotate_type("webkit.nodelete")]] trivialFunction(RefCountable* obj) {
  return obj->anotherTrivialFunction();
};
```

`[[clang::annotate_type("webkit.nodelete")]]` annotation makes the function ignored for the purpose of other WebKit smart pointer checkers.
For example, `alpha.webkit.UncountedCallArgsChecker` will ignore a function call with this annotation.

#### alpha.webkit.NoUncheckedPtrMemberChecker

Raw pointers and references to an object which supports CheckedPtr or CheckedRef can't be used as class members. Only CheckedPtr, CheckedRef, RefPtr, or Ref are allowed.

```cpp
struct CheckableObj {
  void incrementCheckedPtrCount() {}
  void decrementCheckedPtrCount() {}
};

struct Foo {
  CheckableObj* ptr; // warn
  CheckableObj& ptr; // warn
  // ...
};
```

See [WebKit Guidelines for Safer C++ Programming](https://github.com/WebKit/WebKit/wiki/Safer-CPP-Guidelines) for details.

#### alpha.webkit.NoUnretainedMemberChecker

Raw pointers and references to a NS or CF object can't be used as class members or ivars. Only RetainPtr is allowed for CF types regardless of whether ARC is enabled or disabled. Only RetainPtr or OSObjectPtr is allowed for NS types when ARC is disabled.

```cpp
struct Foo {
  NSObject *ptr; // warn
  dispatch_queue_t queue; // warn
  // ...
};
```

See [WebKit Guidelines for Safer C++ Programming](https://github.com/WebKit/WebKit/wiki/Safer-CPP-Guidelines) for details.

#### alpha.webkit.UnretainedLambdaCapturesChecker

Raw pointers and references to NS or CF types can't be captured in lambdas. Only RetainPtr is allowed for CF types regardless of whether ARC is enabled or disabled, and only RetainPtr or OSObjectPtr is allowed for NS types when ARC is disabled.

```cpp
void foo(NSObject *a, NSObject *b, dispatch_queue_t c) {
  [&, a](){ // warn about 'a'
    do_something(b); // warn about 'b'
    dispatch_queue_get_specific(c, "some"); // warn about 'c'
  };
};
```

#### alpha.webkit.UncountedCallArgsChecker

The goal of this rule is to make sure that lifetime of any dynamically allocated ref-countable object passed as a call argument spans past the end of the call. This applies to call to any function, method, lambda, function pointer or functor. Ref-countable types aren't supposed to be allocated on stack so we check arguments for parameters of raw pointers and references to uncounted types.

Here are some examples of situations that we warn about as they *might* be potentially unsafe. The logic is that either we're able to guarantee that an argument is safe or it's considered if not a bug then bug-prone.

> ```cpp
> RefCountable* provide_uncounted();
> void consume(RefCountable*);
>
> // In these cases we can't make sure callee won't directly or indirectly call `deref()` on the argument which could make it unsafe from such point until the end of the call.
>
> void foo1() {
>   consume(provide_uncounted()); // warn
> }
>
> void foo2() {
>   RefCountable* uncounted = provide_uncounted();
>   consume(uncounted); // warn
> }
> ```

Although we are enforcing member variables to be ref-counted by `webkit.NoUncountedMemberChecker` any method of the same class still has unrestricted access to these. Since from a caller's perspective we can't guarantee a particular member won't get modified by callee (directly or indirectly) we don't consider values obtained from members safe.

Note: It's likely this heuristic could be made more precise with fewer false positives - for example calls to free functions that don't have any parameter other than the pointer should be safe as the callee won't be able to tamper with the member unless it's a global variable.

> ```cpp
> struct Foo {
>   RefPtr<RefCountable> member;
>   void consume(RefCountable*) { /* ... */ }
>   void bugprone() {
>     consume(member.get()); // warn
>   }
> };
> ```

The implementation of this rule is a heuristic - we define a whitelist of kinds of values that are considered safe to be passed as arguments. If we can't prove an argument is safe it's considered an error.

Allowed kinds of arguments:

- values obtained from ref-counted objects (including temporaries as those survive the call too)

  ```cpp
  RefCountable* provide_uncounted();
  void consume(RefCountable*);

  void foo() {
    RefPtr<RefCountable> rc = makeRef(provide_uncounted());
    consume(rc.get()); // ok
    consume(makeRef(provide_uncounted()).get()); // ok
  }
  ```

- forwarding uncounted arguments from caller to callee

  ```cpp
  void foo(RefCountable& a) {
    bar(a); // ok
  }
  ```

  Caller of `foo()` is responsible for `a`'s lifetime.

- `this` pointer

  ```cpp
  void Foo::foo() {
    baz(this);  // ok
  }
  ```

  Caller of `foo()` is responsible for keeping the memory pointed to by `this` pointer safe.

- constants

  ```cpp
  foo(nullptr, NULL, 0); // ok
  ```

We also define a set of safe transformations which if passed a safe value as an input provide (usually it's the return value) a safe value (or an object that provides safe values). This is also a heuristic.

- constructors of ref-counted types (including factory methods)
- getters of ref-counted types
- member overloaded operators
- casts
- unary operators like `&` or `*`

#### alpha.webkit.UncheckedCallArgsChecker

The goal of this rule is to make sure that lifetime of any dynamically allocated CheckedPtr capable object passed as a call argument keeps its memory region past the end of the call. This applies to call to any function, method, lambda, function pointer or functor. CheckedPtr capable objects aren't supposed to be allocated on stack so we check arguments for parameters of raw pointers and references to unchecked types.

The rules of when to use and not to use CheckedPtr / CheckedRef are same as alpha.webkit.UncountedCallArgsChecker for ref-counted objects.

#### alpha.webkit.UncheckedLambdaCapturesChecker

Raw pointers and references to unchecked types can't be captured in lambdas. Only CheckedPtr or CheckedRef is allowed.

```cpp
struct CheckedObject {
  void incrementCheckedPtr() {}
  void decrementCheckedPtr() {}
};

void foo(CheckedObject* a, CheckedObject& b) {
  [&, a](){ // warn about 'a'
    do_something(b); // warn about 'b'
  };
};
```

#### alpha.webkit.UnretainedCallArgsChecker

The goal of this rule is to make sure that lifetime of any dynamically allocated NS or CF objects passed as a call argument keeps its memory region past the end of the call. This applies to call to any function, method, lambda, function pointer or functor. NS or CF objects aren't supposed to be allocated on stack so we check arguments for parameters of raw pointers and references to unretained types.

The rules of when to use and not to use RetainPtr or OSObjectPtr are same as alpha.webkit.UncountedCallArgsChecker for ref-counted objects.

#### alpha.webkit.UncountedLocalVarsChecker

The goal of this rule is to make sure that any uncounted local variable is backed by a ref-counted object with lifetime that is strictly larger than the scope of the uncounted local variable. To be on the safe side we require the scope of an uncounted variable to be embedded in the scope of ref-counted object that backs it.

These are examples of cases that we consider safe:

> ```cpp
> void foo1() {
>   RefPtr<RefCountable> counted;
>   // The scope of uncounted is EMBEDDED in the scope of counted.
>   {
>     RefCountable* uncounted = counted.get(); // ok
>   }
> }
>
> void foo2(RefPtr<RefCountable> counted_param) {
>   RefCountable* uncounted = counted_param.get(); // ok
> }
>
> void FooClass::foo_method() {
>   RefCountable* uncounted = this; // ok
> }
> ```

Here are some examples of situations that we warn about as they *might* be potentially unsafe. The logic is that either we're able to guarantee that a local variable is safe or it's considered unsafe.

> ```cpp
> void foo1() {
>   RefCountable* uncounted = new RefCountable; // warn
> }
>
> RefCountable* global_uncounted;
> void foo2() {
>   RefCountable* uncounted = global_uncounted; // warn
> }
>
> void foo3() {
>   RefPtr<RefCountable> counted;
>   // The scope of uncounted is not EMBEDDED in the scope of counted.
>   RefCountable* uncounted = counted.get(); // warn
> }
> ```

#### alpha.webkit.UncheckedLocalVarsChecker

The goal of this rule is to make sure that any unchecked local variable is backed by a CheckedPtr or CheckedRef with lifetime that is strictly larger than the scope of the unchecked local variable. To be on the safe side we require the scope of an unchecked variable to be embedded in the scope of CheckedPtr/CheckRef object that backs it.

These are examples of cases that we consider safe:

> ```cpp
> void foo1() {
>   CheckedPtr<RefCountable> counted;
>   // The scope of uncounted is EMBEDDED in the scope of counted.
>   {
>     RefCountable* uncounted = counted.get(); // ok
>   }
> }
>
> void foo2(CheckedPtr<RefCountable> counted_param) {
>   RefCountable* uncounted = counted_param.get(); // ok
> }
>
> void FooClass::foo_method() {
>   RefCountable* uncounted = this; // ok
> }
> ```

Here are some examples of situations that we warn about as they *might* be potentially unsafe. The logic is that either we're able to guarantee that a local variable is safe or it's considered unsafe.

> ```cpp
> void foo1() {
>   RefCountable* uncounted = new RefCountable; // warn
> }
>
> RefCountable* global_uncounted;
> void foo2() {
>   RefCountable* uncounted = global_uncounted; // warn
> }
>
> void foo3() {
>   RefPtr<RefCountable> counted;
>   // The scope of uncounted is not EMBEDDED in the scope of counted.
>   RefCountable* uncounted = counted.get(); // warn
> }
> ```

#### alpha.webkit.UnretainedLocalVarsChecker

The goal of this rule is to make sure that any NS or CF local variable is backed by a RetainPtr or OSObjectPtr with lifetime that is strictly larger than the scope of the unretained local variable. To be on the safe side we require the scope of an unretained variable to be embedded in the scope of RetainPtr or OSObjectPtr object that backs it.

The rules of when to use and not to use RetainPtr or OSObjectPtr are same as alpha.webkit.UncountedCallArgsChecker for ref-counted objects.

These are examples of cases that we consider safe:

> ```cpp
> void foo1() {
>   RetainPtr<NSObject> retained;
>   // The scope of unretained is EMBEDDED in the scope of retained.
>   {
>     NSObject* unretained = retained.get(); // ok
>   }
> }
>
> void foo2(RetainPtr<NSObject> retained_param) {
>   NSObject* unretained = retained_param.get(); // ok
> }
>
> void FooClass::foo_method() {
>   NSObject* unretained = this; // ok
> }
> ```

Here are some examples of situations that we warn about as they *might* be potentially unsafe. The logic is that either we're able to guarantee that a local variable is safe or it's considered unsafe.

> ```cpp
> void foo1() {
>   NSObject* unretained = [[NSObject alloc] init]; // warn
> }
>
> NSObject* global_unretained;
> void foo2() {
>   NSObject* unretained = global_unretained; // warn
> }
>
> void foo3() {
>   RetainPtr<NSObject> retained;
>   // The scope of unretained is not EMBEDDED in the scope of retained.
>   NSObject* unretained = retained.get(); // warn
> }
> ```

#### alpha.webkit.UnborrowedLocalVarsChecker

A *CanBorrow* type tracks views into its interior at runtime. It calls `crashIfBorrowed()` in methods that destroy its interior. `WTF::Vector` is a motivating example: `append()` calls `crashIfBorrowed()`.

`Borrow<T>` is an RAII object that tracks a view into a `CanBorrow` type: while a `Borrow<T>` on a `CanBorrow` object is in scope, views into the object remain valid (otherwise the program crashes).

The goal of this rule is to require a pointer/reference/view into a `CanBorrow` type to be guarded by an overlooking `Borrow<T>`.

These are examples do not warn:

> ```cpp
> void foo1(Vector<char>& buffer) {
>   Borrow<Vector<char>> borrowed(buffer);
>   char& c = borrowed.get()[0]; // ok, the loan is reached through a Borrow
> }
>
> void foo2(Vector<char>& buffer) {
>   Vector<char>& alias = buffer; // ok, names the object rather than its interior
>   Vector<char>* p = &buffer;    // ok, same
> }
>
> void foo3(Vector<char>& buffer) {
>   char c = buffer[0]; // ok, a copy of an element is not a loan
> }
>
> void foo4(Vector<char>& buffer) {
>   // ok, every loan is bound to the Borrow temporary, which C++23 extends
>   // across the loop
>   for (char& c : borrow(buffer).get()) { }
> }
> ```

These are examples warn:

> ```cpp
> void foo1(Vector<char>& buffer) {
>   char& c = buffer[0];    // warn
>   buffer.append('x');     // this would invalidate c without a crash
> }
>
> void foo2(Vector<char>& buffer) {
>   char* data = buffer.data(); // warn
>   someFunction();             // this might invalidate data without a crash
> }
>
> void foo3(Vector<Vector<char>>& outer) {
>   Vector<char>& inner = outer[0]; // warn
>   someFunction();                 // this might invalidate inner without a crash
> }
>
> void foo4(Vector<char>& buffer) {
>   for (char& c : buffer) { // warn
>     someFunction();        // this might invalidate c without a crash
>   }
> }
>
> void foo5() {
>   // warn: the temporary lives across the loop, but an iterator can hold a
>   // pointer back to it, so its interior can still be destroyed. Bind it to
>   // a name and borrow it instead.
>   for (char& c : makeVector()) {
>     someFunction();
>   }
> }
>
> class Node : public CanBorrow {   // owns a Vector<Node> of children
> public:
>   Node& firstChild() [[clang::lifetimebound]];
>   void appendChild();
> };
>
> void foo6(Node& node) {
>   Node& child = node.firstChild(); // warn
>   node.appendChild();              // this would invalidate child without a crash
> }
> ```

A value counts as a loan when it reaches its origin through a `[[clang::lifetimebound]]` edge. That attribute does not distinguish a view into an object's interior from another name for the object itself. `foo6` shows why the checker resolves that ambiguity toward reporting.

The cost is that an identity function is reported even though its result really is an alias:

> ```cpp
> Vector<char>& identity(Vector<char>& v [[clang::lifetimebound]]);
>
> void foo7(Vector<char>& buffer) {
>   Vector<char>& alias = identity(buffer); // warn, although this is an alias
>   someFunction();
> }
> ```

Includes built-in recognition for std view types. For example:

> ```cpp
> void foo8(Vector<char>& buffer) {
>   for (char& c : buffer | std::views::reverse) // warn
>     someFunction();
> }
>
> void foo9(Vector<char>& buffer) {
>   // ok, C++23 extends the borrow() temporary across the loop
>   for (char& c : borrow(buffer).get() | std::views::reverse)
>     someFunction();
> }
>
> void foo10(Vector<char>& buffer) {
>   char* p = std::data(buffer); // warn
>   someFunction();
> }
> ```

#### alpha.webkit.UnborrowedCallArgsChecker

The same rule as alpha.webkit.UnborrowedLocalVarsChecker, applied to function arguments.

> ```cpp
> void someFunction(char* pointer);
> void someFunction(char& reference);
> void someFunction(std::span<char> view);
> void someFunctionByCopy(char value);
>
> void foo1(Vector<char>& buffer) {
>   someFunction(buffer.data());   // warn
>   someFunction(buffer[0]);       // warn
>   someFunction(buffer.span());   // warn
>   someFunctionByCopy(buffer[0]); // ok, someFunctionByCopy() receives a copy
>                                  // of the element, not a view
> }
>
> void foo2(Vector<char>& buffer) {
>   buffer.append(buffer[0]);      // warn
> }
> ```

The implicit object argument counts as an argument:

> ```cpp
> class Element {
> public:
>   void someMethod();
> };
>
> void foo3(Vector<Element>& elements) {
>   elements[0].someMethod(); // warn: 'this' is a pointer into elements
> }
> ```

These examples do not warn:

> ```cpp
> void foo4(Vector<char>& buffer) {
>   Borrow<Vector<char>> borrowed(buffer);
>   someFunction(borrowed.get().data()); // ok, guarded by Borrow<T>
>   someFunction(borrowed.get()[0]);     // ok, guarded by Borrow<T>
> }
> ```

#### alpha.webkit.UnborrowedLambdaCapturesChecker

The same rule as alpha.webkit.UnborrowedLocalVarsChecker, applied to lambda captures.

Note: It is impossible for an escaping closure to capture a Borrow since Borrow is stack-only.

> ```cpp
> void takesCallback(const Function<void()>&);
> void takesNoEscapeCallback([[clang::noescape]] const Function<void()>&);
>
> void foo1(Vector<char>& buffer) {
>   takesCallback([data = buffer.data()] { use(data); }); // warn
>
>   Borrow<Vector<char>> borrowed(buffer);
>   takesCallback([data = borrowed.get().data()] { use(data); }); // warn
>   takesCallback([&borrowed] { use(borrowed.get().data()); }); // warn
> }
> ```

A NOESCAPE callee runs the lambda before returning, so a `Borrow` in the enclosing scope protects the capture:

> ```cpp
> void foo2(Vector<char>& buffer) {
>   Borrow<Vector<char>> borrowed(buffer);
>   takesNoEscapeCallback([data = borrowed.get().data()] { use(data); }); // ok
>   takesNoEscapeCallback([&borrowed] { use(borrowed.get().data()); }); // ok
>
>   takesNoEscapeCallback([&buffer] {
>     Borrow<Vector<char>> b(buffer);
>     use(b.get().data()); // ok
>   });
> }
> ```

#### webkit.RetainPtrCtorAdoptChecker

The goal of this rule is to make sure the constructors of RetainPtr and OSObjectPtr as well as adoptNS, adoptCF, and adoptOSObject are used correctly.
When creating a RetainPtr or OSObjectPtr with +1 semantics, adoptNS, adoptCF, or adoptOSObject should be used, and in +0 semantics, RetainPtr or OSObjectPtr constructor should be used.
Warn otherwise.

These are examples of cases that we consider correct:

> ```cpp
> RetainPtr ptr = adoptNS([[NSObject alloc] init]); // ok
> RetainPtr ptr = CGImageGetColorSpace(image); // ok
> OSObjectPtr ptr = adoptOSObject(dispatch_queue_create("some queue", nullptr)); // ok
> ```

Here are some examples of cases that we consider incorrect use of RetainPtr constructor and adoptCF

> ```cpp
> RetainPtr ptr = [[NSObject alloc] init]; // warn
> auto ptr = adoptCF(CGImageGetColorSpace(image)); // warn
> OSObjectPtr ptr = dispatch_queue_create("some queue", nullptr); // warn
> ```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/checkers.html. Licence: Apache-2.0 with LLVM exceptions.
