# Updates

[Documentation](../README.md) · How it works

After every change of the program on `main` that passes all checks, `scripts/next_version.py` picks the next number, and the workflow tags and publishes it. `ui/internal/update` reads the number of the newest release from GitHub. When the user agrees, it downloads the archive, compares its SHA-256 with the published one, and swaps the files one by one. If a step fails, everything goes back. The hash protects against damaged downloads; that the file comes from the project rests on GitHub and HTTPS. The new version takes over the address and the key of the open window.

[Source of this page: docs/HOW_IT_WORKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/HOW_IT_WORKS.md)
