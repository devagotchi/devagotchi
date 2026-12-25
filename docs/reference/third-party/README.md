# Third-party sources, pinned

The outside projects this product leans on most, each at the exact commit of the version it uses, so
their source can be read beside ours. [pins.tsv](pins.tsv) is the list. The clones themselves stay
out of this repository.

- **They are for reading.** The build takes its packages from crates.io and npm, held by `Cargo.lock`
  and each `package-lock.json`. None of these is a fork, and none is patched.
- **A fork is made only for a change we need and upstream will not take.** It then lives in the
  devagotchi organisation, the manifest names it by commit, and its row here says why.
- **When a version changes** in a manifest, its commit changes here in the same commit.
- **Not listed** is not unpinned: every other package is held by the lock files, and `deny.toml` says
  which licences and sources are allowed.

Get them all, from the repository's root in a POSIX shell, into a folder beside it:

```sh
tail -n +2 docs/reference/third-party/pins.tsv | while IFS="$(printf '\t')" read -r folder repo commit _; do
  [ -d "../third-party/$folder" ] || git init -q "../third-party/$folder"
  git -C "../third-party/$folder" fetch -q --depth 1 "https://github.com/$repo" "$commit" &&
    git -C "../third-party/$folder" checkout -q --detach FETCH_HEAD && echo "$folder $commit"
done
```
