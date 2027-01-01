# Answering from documentation, not the internet

[Documentation](../README.md) · How it works

`engine/src/docs.rs` looks in five places: the built-in guide (`knowledge/errors.md`), `rustc --explain`, `go doc`, the [language manuals](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/languages), and any folder you add.

The manuals are the official ones, split so that each topic has its own page. `release/manuals.py` builds them from the projects that write them, and a release carries them in one file, `docs/manuals.pack`. A question that names a language is answered only from that language. Tutorials and language references come before rare parts.

[Source of this page: docs/HOW_IT_WORKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/HOW_IT_WORKS.md)
