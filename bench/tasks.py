"""FenvyrBench: small, real programming mistakes with a visible check and a hidden test.

Each task is (name, language, split, kind, code, visible, hidden, line).
  kind "check": the compiler or syntax checker must find it, then it is fixed.
  kind "test":  the code runs but is wrong; `visible` is a failing test the tool
                may see, `hidden` is a second test it never sees.
`practice` tasks were used while building Fenvyr. `heldout` tasks were not
looked at while tuning, and only their score is reported as a result.
"""

T = []


def add(name, lang, split, kind, line, code, visible, hidden):
    T.append(dict(name=name, lang=lang, split=split, kind=kind, line=line, code=code.strip("\n") + "\n", visible=visible.strip("\n"), hidden=hidden.strip("\n")))


# ------------------------------------------------------------------ practice
add("discount", "javascript", "practice", "test", 2, """
function applyDiscount(price, percent) {
  return price - price * percent;
}
module.exports = { applyDiscount };
""", "assert.strictEqual(m.applyDiscount(200, 10), 180);", "assert.strictEqual(m.applyDiscount(80, 25), 60); assert.strictEqual(m.applyDiscount(5, 0), 5);")
add("sum_bounds", "javascript", "practice", "test", 3, """
function total(items) {
  let sum = 0;
  for (let i = 0; i <= items.length; i++) {
    sum += items[i].price;
  }
  return sum;
}
module.exports = { total };
""", "assert.strictEqual(m.total([{ price: 2 }, { price: 3 }]), 5);", "assert.strictEqual(m.total([]), 0); assert.strictEqual(m.total([{ price: 7 }]), 7);")
add("missing_paren", "javascript", "practice", "check", 2, """
function area(w, h) {
  return Math.max(0, w * h;
}
module.exports = { area };
""", "", "assert.strictEqual(m.area(2, 3), 6); assert.strictEqual(m.area(-2, 3), 0);")
add("mutable_default", "python", "practice", "test", 1, """
def collect(item, bag=[]):
    bag.append(item)
    return bag
""", "m.collect(1); assert m.collect(2) == [2]", "assert m.collect(3) == [3]; b = [1]; assert m.collect(2, b) == [1, 2]")
add("average_empty", "python", "practice", "test", 2, """
def average(numbers):
    return sum(numbers) / len(numbers)
""", "assert m.average([]) == 0", "assert m.average([2, 4]) == 3; assert m.average([]) == 0")
add("missing_colon", "python", "practice", "check", 3, """
def biggest(values):
    best = values[0]
    for v in values
        if v > best:
            best = v
    return best
""", "", "assert m.biggest([1, 9, 3]) == 9")
add("moved_value", "rust", "practice", "check", 9, """
pub fn shout(s: String) -> String {
    s.to_uppercase()
}

pub fn both(s: String) -> (String, usize) {
    let up = shout(s);
    // The length of the original text.
    let n = {
        s.len()
    };
    (up, n)
}
""", "", 'assert_eq!(both("ab".to_string()), ("AB".to_string(), 2));')
add("not_mut", "rust", "practice", "check", 4, """
pub fn squares(n: u32) -> Vec<u32> {
    let out = Vec::new();
    for i in 1..=n {
        out.push(i * i);
    }
    out
}
""", "", "assert_eq!(squares(3), vec![1, 4, 9]);")
add("underflow", "rust", "practice", "test", 2, """
pub fn remaining(limit: u32, used: u32) -> u32 {
    limit - used
}
""", "assert_eq!(remaining(3, 5), 0);", "assert_eq!(remaining(5, 3), 2); assert_eq!(remaining(0, 0), 0);")
add("unused_var", "go", "practice", "check", 4, """
package task

func Area(w, h int) int {
	size := w * h
	return w + h
}
""", "", "if Area(2, 3) != 6 { t.Fatal(Area(2, 3)) }")
add("nil_map", "go", "practice", "test", 6, """
package task

func Count(words []string) map[string]int {
	var out map[string]int
	for _, w := range words {
		out[w]++
	}
	return out
}
""", 'if Count([]string{"a", "a"})["a"] != 2 { t.Fatal("want 2") }', 'c := Count([]string{"x", "y"}); if len(c) != 2 || c["y"] != 1 { t.Fatal(c) }')
add("string_number", "go", "practice", "check", 4, """
package task

func Label(id int) string {
	return "item-" + id
}
""", "", 'if Label(7) != "item-7" { t.Fatal(Label(7)) }')

# ------------------------------------------------------------------ held out
add("celsius", "javascript", "heldout", "test", 2, """
function toFahrenheit(c) {
  return c * 9 / 5 - 32;
}
module.exports = { toFahrenheit };
""", "assert.strictEqual(m.toFahrenheit(100), 212);", "assert.strictEqual(m.toFahrenheit(0), 32); assert.strictEqual(m.toFahrenheit(-40), -40);")
add("sort_numbers", "javascript", "heldout", "test", 2, """
function sorted(numbers) {
  return [...numbers].sort();
}
module.exports = { sorted };
""", "assert.deepStrictEqual(m.sorted([10, 9, 1]), [1, 9, 10]);", "assert.deepStrictEqual(m.sorted([-1, -10, 5, 100]), [-10, -1, 5, 100]);")
add("deep_name", "javascript", "heldout", "test", 2, """
function cityOf(user) {
  return user.address.city;
}
module.exports = { cityOf };
""", "assert.strictEqual(m.cityOf({}), undefined);", "assert.strictEqual(m.cityOf({ address: { city: 'Lahore' } }), 'Lahore'); assert.strictEqual(m.cityOf({ address: null }) ?? 'none', 'none');")
add("const_change", "javascript", "heldout", "test", 4, """
function countVowels(text) {
  const n = 0;
  for (const c of text) {
    if ('aeiou'.includes(c)) n++;
  }
  return n;
}
module.exports = { countVowels };
""", "assert.strictEqual(m.countVowels('hello'), 2);", "assert.strictEqual(m.countVowels('xyz'), 0); assert.strictEqual(m.countVowels('aeiou'), 5);")
add("await_plain", "javascript", "heldout", "check", 2, """
function load(read) {
  const text = await read();
  return JSON.parse(text);
}
module.exports = { load };
""", "", "m.load(async () => '{\"a\":1}').then(v => assert.deepStrictEqual(v, { a: 1 }));")
add("extra_brace", "javascript", "heldout", "check", 6, """
function clamp(n, lo, hi) {
  if (n < lo) {
    return lo;
  }
  return n > hi ? hi : n;
}}
module.exports = { clamp };
""", "", "assert.strictEqual(m.clamp(5, 0, 3), 3); assert.strictEqual(m.clamp(-1, 0, 3), 0); assert.strictEqual(m.clamp(2, 0, 3), 2);")
add("last_item", "python", "heldout", "test", 2, """
def last(items):
    return items[len(items)]
""", "assert m.last([1, 2, 3]) == 3", "assert m.last(['x']) == 'x'")
add("palindrome", "python", "heldout", "test", 2, """
def is_palindrome(text):
    return text == text[::-1]
""", "assert m.is_palindrome('Level')", "assert m.is_palindrome('noon'); assert not m.is_palindrome('Noob'); assert m.is_palindrome('Abba')")
add("text_plus_number", "python", "heldout", "test", 2, """
def greeting(name, age):
    return name + " is " + age
""", "assert m.greeting('Ali', 30) == 'Ali is 30'", "assert m.greeting('Sana', 5) == 'Sana is 5'")
add("missing_key", "python", "heldout", "test", 4, """
def tally(words):
    counts = {}
    for w in words:
        counts[w] += 1
    return counts
""", "assert m.tally(['a', 'b', 'a']) == {'a': 2, 'b': 1}", "assert m.tally([]) == {}; assert m.tally(['z', 'z', 'z']) == {'z': 3}")
add("bad_indent", "python", "heldout", "check", 4, """
def positive(values):
    out = []
    for v in values:
    if v > 0:
        out.append(v)
    return out
""", "", "assert m.positive([1, -2, 3]) == [1, 3]")
add("open_string", "python", "heldout", "check", 2, """
def slug(title):
    parts = title.lower().split(" )
    return "-".join(parts)
""", "", "assert m.slug('My Big Post') == 'my-big-post'")
add("wrong_type", "rust", "heldout", "check", 2, """
pub fn mean(total: u32, count: u32) -> f64 {
    total / count
}
""", "", "assert_eq!(mean(3, 2), 1.5);")
add("borrow_conflict", "rust", "heldout", "check", 3, """
pub fn close_with_first(v: &mut Vec<i32>) {
    let first = &v[0];
    v.push(0);
    v.push(*first);
}
""", "", "let mut v = vec![4, 5]; close_with_first(&mut v); assert_eq!(v, vec![4, 5, 0, 4]);")
add("missing_arm", "rust", "heldout", "check", 8, """
pub enum Light {
    Red,
    Amber,
    Green,
}

pub fn seconds(l: Light) -> u32 {
    match l {
        Light::Red => 30,
        Light::Green => 25,
    }
}
""", "", "assert_eq!(seconds(Light::Red), 30); assert_eq!(seconds(Light::Green), 25); let _ = seconds(Light::Amber);")
add("lifetime", "rust", "heldout", "check", 1, """
pub fn longer(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}
""", "", 'assert_eq!(longer("abc", "de"), "abc"); assert_eq!(longer("a", "de"), "de");')
add("inclusive_range", "rust", "heldout", "test", 2, """
pub fn factorial(n: u64) -> u64 {
    (1..n).product()
}
""", "assert_eq!(factorial(5), 120);", "assert_eq!(factorial(0), 1); assert_eq!(factorial(1), 1); assert_eq!(factorial(6), 720);")
add("char_index", "rust", "heldout", "test", 2, """
pub fn initial(name: &str) -> char {
    name.chars().nth(1).unwrap()
}
""", "assert_eq!(initial(\"Zara\"), 'Z');", "assert_eq!(initial(\"q\"), 'q');")
add("missing_return", "go", "heldout", "check", 7, """
package task

func Sign(n int) int {
	if n < 0 {
		return -1
	}
}
""", "", "if Sign(-4) != -1 || Sign(4) == -1 { t.Fatal(Sign(4)) }")
add("unused_import", "go", "heldout", "check", 5, """
package task

import (
	"fmt"
	"os"
)

func Hello(name string) string {
	return fmt.Sprintf("hello %s", name)
}
""", "", 'if Hello("a") != "hello a" { t.Fatal() }')
add("max_start", "go", "heldout", "test", 4, """
package task

func Max(nums []int) int {
	best := 0
	for _, n := range nums {
		if n > best {
			best = n
		}
	}
	return best
}
""", 'if Max([]int{-3, -7}) != -3 { t.Fatalf("got %d, want -3", Max([]int{-3, -7})) }', "if Max([]int{1, 9, 2}) != 9 || Max([]int{-5}) != -5 { t.Fatal() }")
add("divide_zero", "go", "heldout", "test", 8, """
package task

func Average(nums []int) int {
	sum := 0
	for _, n := range nums {
		sum += n
	}
	return sum / len(nums)
}
""", 'if Average(nil) != 0 { t.Fatal("want 0") }', "if Average([]int{2, 4}) != 3 || Average([]int{}) != 0 { t.Fatal() }")
add("reverse_text", "go", "heldout", "test", 5, """
package task

func Reverse(s string) string {
	r := []rune(s)
	for i, j := 0, len(r); i < j; i, j = i+1, j-1 {
		r[i], r[j] = r[j], r[i]
	}
	return string(r)
}
""", 'if Reverse("abc") != "cba" { t.Fatal(Reverse("abc")) }', 'if Reverse("") != "" || Reverse("ab") != "ba" { t.Fatal() }')
add("wrong_result_type", "go", "heldout", "check", 4, """
package task

func Half(n int) float64 {
	return n / 2
}
""", "", "if Half(3) != 1.5 { t.Fatal(Half(3)) }")
