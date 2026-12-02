# Step folders

One folder per step of the [storyboard](../storyboard.md). Each folder is a complete project that builds on its own.

| Folder | State |
|---|---|
| `step-0` | Poor start: one crate, `a / b`, `unwrap`, one happy-path test, twelve prose rules |
| `step-1` | Types: `NonZeroI32`, `ApiError`, Problem Details |
| `step-2` | Clippy: three lints, `clippy.toml`, `checked_div` |
| `step-3` | Architecture: workspace with four crates, `deny.toml` |
| `step-4` | Tests: unit, stub, property, end-to-end |
| `step-5` | `justfile` |
| `step-6` | Stop hook in `.claude/` |
| `step-7` | CI and CODEOWNERS; code and harness as in the repository root |

Every folder has its own `AGENTS.md`, so the file shrinks from folder to folder.

## Start

Work in a copy outside this repository, with its own git history:

```bash
cp -r steps/step-0 ~/divide-workshop
cd ~/divide-workshop
git init -b main && git add -A && git commit -m "step 0" && git tag step-0
bash doctor.sh
```

Why outside: an agent started inside this repository also reads the repository's own `AGENTS.md` and hook configuration, which belong to the finished state. And the storyboard uses `git restore` and branches, which need a repository of your own.

## Catch up

Replace the content of your working copy with the next folder. `.git` and `target` stay:

```bash
rsync -a --delete --exclude .git --exclude target /path/to/this/repo/steps/step-3/ .
git add -A && git commit -m "step 3" && git tag step-3
```

Without `rsync`: delete everything except `.git` and `target`, then copy the folder's content including the hidden files.

## See what a step changes

```bash
diff -ru steps/step-2 steps/step-3
```

## Notes

- `Cargo.toml` in steps 0 to 2 contains an empty `[workspace]` table. It only keeps the folder independent of this repository's root workspace, so that `cargo` also works when run inside `steps/`.
- `doctor.sh` is the setup check from the storyboard. It is in every folder and is the only file in `step-7` that the repository root does not have.
- `step-7/.github` is inert here: GitHub only reads `.github` in the repository root.
