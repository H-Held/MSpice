# Releasing LoHuWiKa

How to build the download archives of a release and upload them to GitHub.
Ticket: LoHuWiKa#077. The upload is a manual step by Henry (or his AI on
order); CI wiring comes later.

## Archives

| System | Command | Archive |
|---|---|---|
| Linux x86_64 | `scripts/package.sh` | `dist/lohuwika-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Windows x86_64 | `powershell -ExecutionPolicy Bypass -File scripts\package.ps1` | `dist\lohuwika-<version>-x86_64-pc-windows-msvc.zip` |

- Both scripts build `cargo build --release --locked -p lohuwika-cli` and pack
  into one folder `lohuwika-<version>-<target>/`: `lohuwika` (`lohuwika.exe`),
  `LICENSE`, `NOTICE`, `THIRD_PARTY.md`, `README.md`, `CHANGELOG.md`,
  `examples/`, `library/` (only files under version control).
- `<version>` comes from `[workspace.package]` in [Cargo.toml](../Cargo.toml).
- `dist/SHA256SUMS` (`sha256sum` format): each script replaces the line of
  its own archive and keeps the others, so run both and upload one file.
- Same commit and same toolchain give byte-identical archives: sorted
  entries, time stamps = commit time, fixed owner and modes, gzip without
  name and time. The build remaps the source and cargo registry paths
  (`--remap-path-prefix`), so the binary holds no path of the build machine.
- The scripts stop with exit 1 and write nothing when:
  - the working tree has changes: `package: working tree not clean`
  - `HEAD` has a tag `v...` that is not the Cargo version:
    `package: tag v<t> does not match Cargo.toml <v>`

The [GitHub Action](ci.md) downloads the Linux archive and `SHA256SUMS`
from the release `v<version>` and checks the hash.

## Steps of a release

1. On `main` (after the release merge, see `docs/RELEASE_<version>.md`):
   version in `Cargo.toml` and the `CHANGELOG.md` section are final: the
   release changes only `[workspace.package] version` (drop `-dev`, for
   example `0.1.0-dev` -> `0.1.0`); text, JSON and archive names follow it
   (LoHuWiKa#115). After the release `dev` gets the next version with `-dev`.
2. Tag: `git tag -s v<version> -m "LoHuWiKa <version>"`, `git push origin v<version>`.
3. Linux: `scripts/package.sh`. Windows (same commit): `scripts\package.ps1`;
   copy its `.zip` and the line of `dist\SHA256SUMS` to the Linux `dist/`
   (or the other way round).
4. Check: `cd dist && sha256sum -c SHA256SUMS` gives `OK` for every archive.
5. Upload:

   ```sh
   gh release create v<version> --title "LoHuWiKa <version>" --notes-file <notes> \
     dist/lohuwika-<version>-x86_64-unknown-linux-gnu.tar.gz \
     dist/lohuwika-<version>-x86_64-pc-windows-msvc.zip \
     dist/SHA256SUMS
   ```

   Notes: the version section of `CHANGELOG.md`.
6. Test: unpack each archive in an empty folder, run `lohuwika --version` and
   `lohuwika run examples/ci/pass/rc.cir`.
7. Website: add the release to `site/releases.json` (`version`, `tag`, per
   asset `file`, `size` in bytes, `sha256`), run
   `LOHUWIKA_SITE_WRITE=1 cargo test -p lohuwika-cli --test site` and commit
   `site/releases.json` and `site/download.html` (LoHuWiKa#073).

Not yet: installer (LoHuWiKa#053), code signing, macOS.
