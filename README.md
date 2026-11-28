<h1 align="center">Mem Labs 2026 - Knowledge Workspace and Idea Resurfacing Tool on Windows 10/11</h1>

<p align="center"><i>A local-first memory workspace that links notes, files and bookmarks into one searchable graph. Written for researchers, writers and ops staff who keep a long-running knowledge base and need related material to surface while they type. This page documents requirements, configuration paths, shortcuts, CLI flags and fixes.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0969da?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Mem Labs 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://greenteamsky.github.io/mem-labs-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#index-comparison">Index Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Mem Labs 2026 stores every note, linked file and saved URL as a node in a local index, then runs background similarity scoring so related items appear in a side rail as you write. Everything lives under your user profile; no account is required to start.

### What It Does

The application captures text notes in Markdown, attaches files by reference rather than copy, and tags any item with free-form labels or typed relations. A background indexer tokenizes content and maintains embeddings so the resurfacing panel can rank neighbors within a few hundred milliseconds.

### Who It Is For

Primary users are writers working across long projects, analysts maintaining a personal reference library, and small teams that want a shared vault on a network share. Single-user local vaults are the default and require no server component.

### What Ships in the Build

The installer delivers the desktop client, the `memlabs-cli.exe` helper binary, a portable vault exporter, and the local index engine. The optional sync relay is shipped as a separate signed MSIX and is not required for local use.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (build 19044) | Windows 11 23H2 or later |
| CPU | 2 cores, x64 | 4 cores or higher, AVX2 |
| RAM | 4 GB | 16 GB for vaults over 50k items |
| GPU or display | DirectX 11, 1280x720 | DirectX 12, 1920x1080, 125% scaling |
| Storage | 1.5 GB install, 10 GB vault space | SSD with 40 GB free for large attachment caches |
| Vault location | Local NTFS path | NTFS or ReFS; exFAT unsupported for vaults over 20k items |

## Key Features

* **Resurfacing Rail**, ranks related notes, files and links against the sentence under the caret and refreshes every 400 ms of idle typing.
* **Typed Relations**, connects items with relations like supports, contradicts, cites and supersedes, filterable in graph view.
* **Attachment Referencing**, links files by absolute or vault-relative path without copying bytes into the vault.
* **Full-Text and Semantic Search**, combines keyword BM25 with vector recall in a single query bar, toggled per search.
* **Vault Snapshots**, writes point-in-time manifests to `snapshots\` so a mistaken bulk edit can be rolled back.
* **CLI Ingestion**, imports folders of Markdown or text through `memlabs-cli.exe` with dry-run preview.
* **Tag Rules**, applies automatic tags to new items based on path globs and extension lists.
* **Read-Only Share Mode**, mounts a vault on a network share as read-only with the index served from the local machine.

## Configuration

| Path | Purpose |
| --- | --- |
| `%APPDATA%\MemLabs\2026\config.toml` | Primary user settings, keybinds, indexing scope |
| `%LOCALAPPDATA%\MemLabs\2026\Index\` | Vector and BM25 index shards, rebuilt on demand |
| `%LOCALAPPDATA%\MemLabs\2026\Cache\thumbs\` | Attachment thumbnail cache, safe to delete |
| `%LOCALAPPDATA%\MemLabs\2026\Logs\` | Rolling logs, 10 files at 5 MB each |
| `%PROGRAMDATA%\MemLabs\2026\Policies\` | Machine-wide tag rules and sync relay policy |
| `%APPDATA%\MemLabs\2026\Vaults\default\` | Default vault root, contains notes, files, snapshots |

| Setting | Default | Notes |
| --- | --- | --- |
| `resurface.interval_ms` | `400` | Idle delay before the rail recomputes; raise on low-end CPUs |
| `resurface.max_items` | `8` | Rows shown in the rail, 3 to 20 |
| `index.engine` | `hybrid` | `hybrid`, `bm25` or `vector`; see Index Comparison |
| `index.exclude_globs` | `node_modules/**, .git/**` | Paths skipped during ingestion |
| `update.channel` | `stable` | `stable` or `preview`; preview ships index format changes early |
| `log.level` | `warn` | `error`, `warn`, `info`, `debug`, `trace` |
| `telemetry.enabled` | `false` | Off by default; opt-in sends crash traces only |

## Index Comparison

| Engine | Recall (50k items) | Query latency (p50) | RAM at idle | Best for |
| --- | --- | --- | --- | --- |
| `bm25` | Keyword exact only | 22 ms | 90 MB | Vaults where you remember exact terms |
| `vector` | Semantic, paraphrases | 180 ms | 640 MB | Concept-driven writing and research |
| `hybrid` | Keyword plus semantic | 210 ms | 720 MB | Default; best balance for mixed vaults |
| `hybrid` with `resurface.interval_ms=800` | Same recall | 210 ms, fewer reruns | 720 MB | Low-power laptops on battery |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Open quick capture window | `Ctrl+Alt+M` |
| Toggle resurfacing rail | `Ctrl+Shift+R` |
| Focus search bar with current selection | `Ctrl+Shift+F` |
| Insert link to selected vault item | `Ctrl+K` |
| Cycle relation type on selected pair | `Ctrl+Shift+Y` |
| Snapshot current vault state | `Ctrl+Shift+S` |
| Open graph view for current note | `Ctrl+G` |
| Paste clipboard as attachment reference | `Ctrl+Shift+V` |
| Global tray: pause indexing | `Ctrl+Alt+P` |
| Global tray: capture clipboard to inbox | `Ctrl+Alt+C` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--vault` | path | Selects the vault root for the current invocation |
| `--import` | path | Imports a folder of Markdown or text files recursively |
| `--dry-run` | none | Prints the import plan without writing to the vault |
| `--reindex` | `shard` or `full` | Rebuilds the index from vault contents |
| `--snapshot` | label | Writes a snapshot manifest under `snapshots\` |
| `--tag-rule` | glob=tag | Applies a path glob rule to matching items on import |
| `--engine` | `bm25`, `vector`, `hybrid` | Overrides `index.engine` for one run |
| `--export` | path | Exports the vault as a portable bundle |

```bash
memlabs-cli.exe --vault "%APPDATA%\MemLabs\2026\Vaults\default" --import "D:\reading" --dry-run --tag-rule "**/papers/*=research"
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Completed successfully |
| `2` | Invalid flag or missing argument |
| `3` | Vault locked by a running desktop instance |
| `5` | Import plan rejected due to exclusion or tag rule conflict |
| `7` | Index rebuild failed; see Logs folder |

## Troubleshooting

### Resurfacing rail stays empty while typing

The rail depends on a warm index; if ingestion was paused or excluded the panel has nothing to rank.
1. Check the tray icon is not in paused state (`Ctrl+Alt+P` resumes).
2. Run `memlabs-cli.exe --reindex shard` against the active vault.
3. Confirm `index.exclude_globs` does not match your current vault path.
4. Set `log.level` to `debug`, reproduce, then inspect `%LOCALAPPDATA%\MemLabs\2026\Logs\`.
5. Restart the desktop client so the revised config is loaded.

### Import fails with exit code 3

A desktop instance holds the vault lock; the CLI cannot write while it is open.
1. Close the Mem Labs 2026 window and confirm the tray icon has exited.
2. Check Task Manager for a lingering `MemLabs.exe` process and end it.
3. Retry the same command; `--dry-run` first if you want a preview.
4. If the lock persists, delete `%LOCALAPPDATA%\MemLabs\2026\Index\.lock` after ensuring no instance is running.

### Index rebuild consumes excessive RAM

Full rebuilds on large vaults can peak well above steady-state usage.
1. Switch `index.engine` to `bm25` for the rebuild and back to `hybrid` afterward.
2. Raise `resurface.interval_ms` to `800` to reduce rerun churn.
3. Close other Electron-based apps to free shared memory.
4. Consider splitting the vault into per-project roots.

### Attachments show as missing after moving the vault

File references are stored as recorded at link time; moving the vault root breaks absolute paths.
1. Run `memlabs-cli.exe --vault <newroot> --reindex full`.
2. In Settings, run the relink tool under Vault > Repair to rewrite absolute paths to relative.
3. Verify a sample of attachments opens from within the app.

## FAQ

### Does Mem Labs 2026 index vaults on a network share?

Read-only share mode is supported: the index is built and served from the local machine while the vault contents stay on the share. Write access from multiple machines at once is not supported and can corrupt the index lock.

### What happens to my vault if the index is deleted?

The index folder is disposable. Deleting `%LOCALAPPDATA%\MemLabs\2026\Index\` forces a rebuild on next launch from the vault contents, which are stored separately under `Vaults\`. Only derived data is lost.

### Can I keep the preview channel and stable channel on the same machine?

No. Both channels write the same config and index locations under `%APPDATA%` and `%LOCALAPPDATA%`. Preview builds may change the on-disk index format, so pin one channel per user profile.

## Notes

Mem Labs 2026 is an independent product. Windows, Windows 10 and Windows 11 are trademarks of Microsoft Corporation. All other product names are the property of their respective owners and are used for identification only.