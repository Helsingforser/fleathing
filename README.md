<h1 align="center">
    <picture width="128">
        <source media="(prefers-color-scheme: dark)" srcset="./doc/flea-dark.png">
        <source media="(prefers-color-scheme: light)" srcset="./doc/flea-light.png">
        <img width="128" alt="fleathing logo" src="./doc/flea-light.png">
    </picture>
    <div>Fleathing</div>
</h1>

> Eat, eat the delicious roots!

A tool for impermanent BTRFS setups: make a backup snapshot of your system
root and then wipe it clean by snapshotting a pristine version on top of it.
Keep old versions of roots and clean them by age and/or number.

See the [usage guide](#usage-guide) for a more in-depth explanation.

- [Installation](#installation)
    - [NixOS](#nixos)
    - [Building from source](#building-from-source)
- [Usage guide](#usage-guide)
- [Hacking](#hacking)
- [Anti-AI Disclaimer](#anti-ai-disclaimer)

---

> [!WARNING]
>
> Think long and hard about security before using this software.
>
> This program can seriously mess up your system. A bug could make it delete
> _all_ the files you care about _permanently_. If the program were malicious,
> it could also risk your privacy by snooping on your files, or security by
> installing more malware.
>
> Even if you trust yours truly _now_ to write good quality and nonmalicious
> software (aww, thank you), this project could be infected in the future:
> there is plenty of precedent of trusted open source software being infected
> years later after initial publication, like the infamous XZ Utils incident.
>
> **You run this at your own peril.**

---

## Installation

### NixOS

This repo is a flake with both `x86_64-linux` and `aarch64-linux` package
outputs. Add the package to e.g. your `systemPackages` list and call it as
`fleathing`. For now, plumbing Fleathing up to a Systemd unit is up to you
but a NixOS Module for this is planned.

### Building from source

Install a rust toolchain, preferably the same toolchain version as pinned in
[`pins.toml`](./.tack/pins.toml). Run `cargo build --profile release` and wait
for compilation to finish (circa eight seconds on an AMD Ryzen 7 7800X3D). The
built binary will appear as `./target/release/fleathing`.

## Usage guide

Programs on your system write all kinds of temporary and junk data which can be
difficult to track down and delete. The idea of so-called _system impermanence_
is to make a copy of your whole file system in a known "clean" state and roll
back to it at e.g. every boot, in effect wiping all changes written to the disk
during operation.

Fleathing is a tool to enable this kind of impermanence on systems installed on
a BTRFS file system. BTRFS has a concept called _subvolumes_: self-contained
file hierarchies which can be very efficiently moved and copied around. For us,
the idea is to install your system on its own subvolume and make a copy (called
a _snapshot_ in BTRFS lingo) of it to use as the "clean slate" to roll back to.

Making snapshots without Fleathing is very easy: you can run e.g.

```bash
$ btrfs subvolume snapshot <path to clean subvol> <path to dirty subvol>
```

Fleathing, however, makes it easier to _store_ the dirty versions of your file
system for some time: with raw impermanence you might accidentally delete some
important file by forgetting to copy it to a safe place before you reboot and
the system wipes itself. Fleathing has a command, `keep`, to snapshot the root
subvolume (with a timestamp) into some other subvolume that you supposedly do
_not_ wipe automatically. To help manage these "backups" (in scare-quotes since
you MUST NOT rely on them as _real_ backups), Fleathing also has a command,
`tidy` to automatically delete them based on their age or how many have been
stowed away in the safekeeping subvolume.

### Creating a clean snapshot

We assume you have installed your system on some subvolume (we'll assume it is
named `@root`) and have the device containing it mounted somewhere:

```bash
$ mount /dev/sda /mnt

$ lsblk
NAME   TYPE MOUNT
sda    disk
├─sda1 part /boot
└─sda2 part /     # The subvolume `@root` in `/dev/sda2` mounted as `/`
            /mnt  # The whole `/dev/sda2` mounted as `/mnt`

$ ls -l /mnt
@root/
```

Create the snapshot to act as the clean slate (we'll name it `@base`):

```bash
$ btrfs subvolume snapshot /mnt/@root /mnt/@base 
```

Now, using any method you like (e.g. a Systemd unit), you could do e.g. the
following before the root is mounted for impermanence:

```bash
$ mount /dev/sda /mnt

$ btrfs subvolume delete --recursive /mnt/@root
$ btrfs subvolume snapshot /mnt/@base /mnt/@root
```

With fleathing, the delete and snapshot are a single command away and with
(hopefully) clearer named arguments:

```bash
$ fleathing wipe --clean /mnt/@base --dirty /mnt/@root
```

### Storing snapshots

Before wiping, you can call `keep` to store a copy of the root in case you
need it for something after all. Here we assume you have made a subvolume
called `@baks` for these "backups":

```bash
$ fleathing keep --from /mnt/@root --into /mnt/@baks
$ ls -l /mnt/@baks
flea::@root::2026-11-29T11:09:45.973500458+00:00[UTC]/
```

To cull old snapshots, use `tidy`. The following deletes snapshots older than
a week, keeping at least the latest one (regardless of its age):

```bash
$ fleathing tidy --from /mnt/@baks --keep 1 --time 1w
```

## Hacking

This repo is a Nix flake with a dev shell. Run `nix develop` to enter it.

## Anti-AI Disclaimer

No code or text &c. was generated using LLMs.
I even drew the logo by hand on paper.
