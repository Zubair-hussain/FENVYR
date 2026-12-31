// Questions people ask, with answers that are true today. Shown on the page, in its data for search engines and in llms.txt.
export default [
  ["What is Fenvyr?", "Fenvyr is a free, open-source coding assistant for Windows, macOS and Linux. It finds errors with your compilers, repairs them with a language model on your own computer, and keeps a change only if the same check passes afterwards."],
  ["Is Fenvyr free?", "Yes. The code is under the MIT license, and there is no account, key, trial or paid plan. The models it downloads are open too, under Apache 2.0."],
  ["Can I try it without installing it?", "Yes. The Try page is a free chat with memory and plugins, without an account. It downloads a small model of 398 MB once and runs it inside your browser. That model makes more mistakes than the installed app, which checks its repairs with your compiler."],
  ["Does it work without the internet?", "Yes. You need a connection once, to install it and download a model. After that it works offline, including 18,057 pages of official language manuals."],
  ["Does my code leave my computer?", "Fenvyr sends your code nowhere. Its engine only talks to the model running on the same computer. Tools it starts for you, such as cargo, can still download your project's own dependencies."],
  ["What computer do I need?", "A 64-bit computer with 8 GB of memory and 2 GB of free disk space. A graphics card makes answers faster but is optional. Pictures, videos and chat need 16 GB of memory and 5.3 GB more disk space."],
  ["Which programming languages does it support?", "Rust and Go get full checks. JavaScript and Python get syntax checks and anything your tests catch. TypeScript, React, C, C++ and Java use their own compilers if you have them. The security audit and the search also cover C#, Kotlin, PHP, Ruby, Swift and Shell in part."],
  ["Is it as good as Claude Code, Codex or Cursor?", "It has not been compared with them. They use far larger models and will solve much harder problems. Fenvyr repaired 20 of 24 small test programs with its default model, runs offline and costs nothing."],
  ["How do I uninstall it?", "Delete the folder .fenvyr in your user folder. On macOS and Linux, also delete fenvyr and fenvyr-engine in ~/.local/bin. Pictures and videos you made are in the folder Fenvyr, so keep that one if you want them."],
];
