// The case studies and articles of the website. node site/build.mjs turns them into pages.
// Every number here was measured on this project: see docs/BENCHMARKS.md.
export default [
  { id: "shop", kind: "Case study", alt: "A list of four errors: three fixed and one not fixed", title: "Three of four errors fixed, and one honest no",
    intro: "A small Rust shop had four errors that stopped it from compiling. Fenvyr repaired three and explained why it left the fourth alone.",
    body: `<p>The project is <a href="https://github.com/Zubair-hussain/FENVYR/tree/main/examples/shop">examples/shop</a>: a cart that adds up prices. Its errors are the kind that everybody who learns Rust meets. We typed <code>/fix</code> and watched.</p>
<h2>What it changed</h2>
<ul><li><strong>Line 13.</strong> A function wanted to change the cart but had only borrowed it to read. The fix was one word: <code>&amp;self</code> became <code>&amp;mut self</code>.</li><li><strong>Line 17.</strong> A sum mixed two sizes of number. The values are now converted before they are added.</li><li><strong>Line 18.</strong> The total had the wrong type for the function that returns it. It is now converted.</li></ul>
<figure><img src="../art/terminal-1418.webp" alt="The terminal after /fix: three changes proved by cargo and one error that was not fixed" width="1418" height="1282"><figcaption>The real run, from start to finish.</figcaption></figure>
<h2>What it refused</h2>
<p>The last error needs two changes that belong together. The first two methods caused a new error on another line. The third deleted working code. Fenvyr checked each try with the compiler, threw it away and put the file back as it was.</p>
<p>A tool that writes something in every case leaves you to find out which answers were wrong. Here the report says 3 of 4, and the fourth is yours.</p>
<h2>What to take from it</h2>
<p>Read the changes before you keep them. The conversion on line 18 stops the program if the total ever becomes too large, which is fine for a small shop and wrong for a bank. <code>/undo</code> takes back the newest change.</p>` },
  { id: "eleven-million-lines", kind: "Case study", alt: "11,257,815 lines searched in 1.4 seconds", title: "Searching eleven million lines on an old laptop",
    intro: "35,605 files, 338 MB of code and a laptop from 2017 with 16 GB of memory. A ranked search takes 1.4 seconds.",
    body: `<p>Most assistants see the file you have open. The question you really have is often somewhere else in the project, so Fenvyr reads all of it first.</p>
<h2>The test</h2>
<p>We made five copies of the source code of the Go language and gave the functions and types new names in each copy, so that nothing could be found twice. The laptop has an Intel Core i7-7700HQ.</p>
<table><tr><th>Step</th><th>Time</th></tr><tr><td>First read</td><td>7.3 s</td></tr><tr><td>Read again, nothing changed</td><td>1.4 s</td></tr><tr><td>Ranked search</td><td>1.4 s</td></tr><tr><td>Exact search</td><td>1.5 s</td></tr><tr><td>Find a definition</td><td>1.4 s</td></tr><tr><td>Security audit of everything</td><td>4.9 s</td></tr></table>
<h2>How it works</h2>
<p>All cores read at the same time. For each file Fenvyr keeps the words in it, with the parts of long names, so <code>parseHttpHeader</code> is found by “header”. The whole index is one file of 43 MB. Next time, only files that changed are read again.</p>
<h2>Where it was slow</h2>
<p>These times are for files that Windows had opened before. With files that were brand new, the first read had not finished after 110 seconds, and we stopped it. Most of that is the disk and the virus scanner, which looks at every new file. On a fresh copy of a very large project, start it and get a coffee.</p>` },
  { id: "the-audit-stopped-us", kind: "Case study", alt: "The audit command and the two problems it found", title: "The day our own audit stopped this website",
    intro: "Every change to Fenvyr goes through its own security rules. When we uploaded this page, they turned red.",
    body: `<p>Fenvyr comes with <code>/sightaud</code>, a plugin with 56 rules for risky code. The same rules run on GitHub each time something in the project changes. A finding of high severity stops the check.</p>
<h2>Two findings</h2>
<ul><li><strong>Dangerous code in a page script.</strong> It was the sample code that you can load into <a href="../index.html#audit">the audit on the front page</a>. It is full of holes on purpose, but it sat in the middle of a script that we ship.</li><li><strong>Text run as a program.</strong> A build script read one of our own files and ran it with <code>new Function</code>. The file was ours, so it was harmless. The habit goes wrong as soon as the text comes from somewhere else.</li></ul>
<h2>What we did</h2>
<p>We did not silence the rules. The samples moved to a folder named <code>examples</code>, which the audit knows is not part of the program. The build script now uses an ordinary <code>import</code>, which does the same job in one line.</p>
<p>The next run counted 0 critical, 0 high, 20 medium and 42 low findings in 10,944 lines. The low ones are places where the program ends instead of explaining what went wrong. They are still on the list.</p>
<h2>What to take from it</h2>
<p>The rules look for known patterns and do not understand your program. A finding is a place to look. A clean result is not a promise that the code is safe.</p>` },
  { id: "compiles-but-wrong", kind: "Article", alt: "24 squares: 20 repaired, 2 wrong, 2 left alone", title: "A fix that compiles can still be wrong",
    intro: "We gave Fenvyr 24 broken programs and judged the repairs with tests it never saw. Two of them looked perfect and were not.",
    body: `<p>It is easy to make a coding assistant look good: count every answer that compiles. We wanted to know how many answers are right.</p>
<h2>How we measured</h2>
<p>There were 24 small programs in JavaScript, Python, Rust and Go, each with one mistake. Fenvyr repaired what it could. Then a hidden test ran on each result.</p>
<table><tr><th>Model</th><th>Really repaired</th><th>Looked repaired but wrong</th></tr><tr><td>1.5B, the default</td><td>20 of 24</td><td>2</td></tr><tr><td>0.5B, for small computers</td><td>14 of 24</td><td>4</td></tr></table>
<h2>The two that fooled the compiler</h2>
<p>One program divided whole numbers. The compiler's own suggestion made the types fit, and 3 divided by 2 was still 1. The other compiled after the change and then failed its test.</p>
<h2>More methods did not help</h2>
<p>Fenvyr tries up to three methods with the model, one after the other. We expected this to raise the score. On these 24 programs the first method alone repaired 21, one more than the whole chain. A difference of one is too small to say which is better, but it is not the result we hoped for, so it stands in the documentation.</p>
<h2>What you can do</h2>
<p>Give it your tests. <code>/fix run go test ./...</code> keeps a change only when your own tests pass, which is a much harder judge than a compiler.</p>` },
  { id: "make-a-film", kind: "Article", alt: "Four painted scenes of a fox with a lantern", title: "Make a short film from four pictures",
    intro: "You need four pictures and one line. On our laptop the film was ready in 22 seconds.",
    body: `<p>This fox film began as four drawings. This is how to make your own.</p>
<h2>1. Draw the scenes</h2>
<p>Describe one scene per picture, and keep the main character the same in each sentence:</p>
<pre>/image a small red fox holding a lantern in a snowy forest at night</pre>
<p>If a picture is nearly right, change it instead of starting over. <code>/edit make it a golden sunrise</code> keeps the fox where it is.</p>
<h2>2. Put them together</h2>
<pre>/video 20s the fox finds its way home --pictures 1.png,2.png,3.png,4.png</pre>
<video controls preload="none" poster="../art/film.jpg" src="../art/film.mp4" width="960" height="540"></video>
<p>The camera moves through each picture, the scenes flow into one another and the title appears on top. Add <code>--music song.mp3</code> if you have a song that you may use.</p>
<h2>What it is not</h2>
<p>The fox does not walk. These are drawn scenes with a moving camera, so choose pictures that tell the story while they stand still. And drawing is hard work for a small graphics card: update its driver and save your other work first. During our tests Windows crashed once.</p>` },
  { id: "before-you-publish", kind: "Article", alt: "A command built from text, replaced by a list of arguments", title: "Six things to check before you publish your code",
    intro: "The moment a repository becomes public, everything in its history does too. Here is what we look for first.",
    body: `<h2>1. Keys in the history</h2>
<p>Deleting a password in the newest version is not enough, because older versions stay readable. Search the whole history. If you find a key, replace it at the service first and clean up afterwards.</p>
<h2>2. Commands built from text</h2>
<p>A line such as <code>os.system("tar czf backup.tgz " + folder)</code> runs whatever the folder is called. Pass a list of arguments, so that a name stays a name.</p>
<h2>3. Questions to a database</h2>
<p>If you join text to build SQL, a visitor can add their own. Use placeholders and send the values separately.</p>
<h2>4. Files that can run code</h2>
<p>Python's <code>pickle</code> runs code while it loads. Only load files that you made yourself, or use JSON.</p>
<h2>5. Old ways to hide passwords</h2>
<p>MD5 and SHA-1 can be tried billions of times per second. Use a method made for passwords, such as Argon2.</p>
<h2>6. The libraries underneath</h2>
<p>Your own code can be clean while something it uses has a known hole. Tools such as <code>cargo audit</code> and <code>govulncheck</code> compare your list with the public reports.</p>
<h2>Let a machine do it every time</h2>
<p>You can <a href="../index.html#audit">paste a file into the audit</a> now. For a whole project, install Fenvyr and type <code>/sightaud</code>. Our own <a href="https://github.com/Zubair-hussain/FENVYR/blob/main/.github/workflows/security.yml">security workflow</a> covers most of this list, and you are free to copy it.</p>` },
  { id: "why-offline", kind: "Article", alt: "The docs command answering with the wifi off", title: "Why your assistant should work without the internet",
    intro: "A small model on your own computer cannot do everything. It can do more than you may think, and nobody else reads along.",
    body: `<p>Most assistants send your code to a data centre. For many people that is fine. For a customer's project, a school without a good connection or a train through the mountains, it is not.</p>
<h2>What stays with you</h2>
<p>After the download, Fenvyr needs no connection and no account. Your code, your questions and your pictures stay on your disk. Answers about programming come from documentation on your computer, and Fenvyr names the page it used.</p>
<h2>What it costs</h2>
<p>The model for code is 1.1 GB. It is far smaller than the models behind the large services, which will solve much harder problems. We have not compared them, and we do not claim to be better.</p>
<h2>How a small model becomes useful</h2>
<p>We do not ask it to find mistakes, because small models report problems that are not there. Compilers and tests find them. The model only suggests a repair, and the same compiler decides whether it stays. That is a job a small model can do.</p>
<h2>When to choose which</h2>
<p>For a typing error, a wrong type or a question about your own project, the assistant on your computer is quick to reach and private. For a change across twenty files, use a larger one, or your own head.</p>` },
];
