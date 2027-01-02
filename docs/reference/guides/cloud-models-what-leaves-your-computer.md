# What leaves your computer

[Documentation](../README.md) · Cloud models

- Your question, and the parts of files that Fenvyr would show to a model on your computer. Nothing is sent in the background.
- Passwords and keys found in that text are replaced by a name such as `FENVYR_HIDDEN_0_`, and put back into the answer on your computer. This finds the usual forms, not every one.
- Every question is listed on the Watchdog page with its size, without its text.
- The service passes questions on and does not store or log them. Cloudflare, which runs the models, [says](https://developers.cloudflare.com/workers-ai/platform/data-usage/) that it does not keep them after answering and does not train models with them.
- The service keeps the name the owner gave your key, when it ends, and how much was used. It keeps the key itself only as a hash.

The key is in `~/.fenvyr/cloud.json`.

[Source of this page: docs/CLOUD.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/CLOUD.md)
