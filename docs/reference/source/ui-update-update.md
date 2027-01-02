# ui/internal/update/update.go: source of Fenvyr

[Documentation](../README.md) · Source files

Package update notices a new version of Fenvyr and installs it when the user says so. It asks GitHub for the name of the newest release and sends nothing about the user or their projects. FENVYR_NO_UPDATE=1 switches it off.

## Functions

- [`version`](../source/ui-update-update-version.md) version asks the engine, because both programs are always installed together.
- [`Newer`](../source/ui-update-update-newer.md) Newer compares versions by their numbers: 0.1.10 is newer than 0.1.9.
- [`Check`](../source/ui-update-update-check.md) Check finds out whether there is a newer version.
- [`newest`](../source/ui-update-update-newest.md) newest reads the version from the address that &quot;latest&quot; leads to.
- [`self`](../source/ui-update-update-self.md) self is this program&#x27;s own folder.
- [`installed`](../source/ui-update-update-installed.md) 
- [`archive`](../source/ui-update-update-archive.md) archive is the name of the download for this computer. See scripts/package.sh.
- [`arch`](../source/ui-update-update-arch.md) 
- [`Install`](../source/ui-update-update-install.md) Install puts the newest version in place of this one. What runs keeps running: the old files are moved aside and…
- [`install`](../source/ui-update-update-install-2.md) 
- [`wanted`](../source/ui-update-update-wanted.md) 
- [`download`](../source/ui-update-update-download.md) 
- [`place`](../source/ui-update-update-place.md) place writes one file of an archive. A name that leads out of the folder is refused.
- [`unzip`](../source/ui-update-update-unzip.md) 
- [`untar`](../source/ui-update-update-untar.md) 
- [`swap`](../source/ui-update-update-swap.md) swap moves the old files aside and the new ones in, one by one: Windows does not move a folder while a program in it…
- [`Clean`](../source/ui-update-update-clean.md) Clean removes what an earlier update left behind.
- [`Start`](../source/ui-update-update-start.md) Start runs the version that is now installed and waits for it, so the terminal stays with it. Values in more are added…

[ui/internal/update/update.go on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)
