# How to make a release

**Publishing is switched off.** `package.json` has `"private": true`, so `npm publish` refuses to run. Only the maintainer may switch it on. Until then the package is the file `lemma-charts.tgz` on GitHub Pages. It is built again on every push to `main`.

This page has five parts: the dry run that anyone can do, the package name, the checklist for a real release, what to do when a release is broken, and the text for release notes.

## Dry run

A dry run does everything a release does except publishing.

- On GitHub: open **Actions**, pick **Release dry run**, press **Run workflow**. The run builds the package once, installs that exact file in an empty project, tests it in Chrome and writes the size and the release notes to the run summary. The package file is kept for three days.
- On your machine:

  ```sh
  npm ci
  npm run build
  npm run site
  node tools/consumer-test.mjs dist/lemma-charts.tgz
  node tools/release-notes.mjs
  ```

## The package name

On 20 December 2026 the name `lemma-charts` was free on the npm registry (`npm view lemma-charts` answered "not found"). Nobody has claimed it for this project yet. Check again right before the first release. If the name is taken by then, pick a scoped name such as `@0xfdx/lemma-charts`, and get the maintainer's yes before anything in the docs changes.

## Checklist for a real release

Do these in order. Stop at the first step that fails.

1. The maintainer has said yes to this release, to the package name and to the version number.
2. `main` is green on GitHub Actions.
3. `CHANGELOG.md`: move the lines under **Unreleased** to a new heading with the version and the date. Check the version rules in [VERSIONING.md](VERSIONING.md).
4. Set the same version in `package.json` and in `Cargo.toml` (`[workspace.package]`). Run `cargo check` so `Cargo.lock` follows.
5. Run the dry run. Read the size report and the release notes.
6. Open the playground from the dry-run build on a phone and on a desktop browser.
7. Merge the version change to `main` through a pull request.
8. Tag that commit `v<version>` from a protected tag rule. Only the maintainer can push such a tag.
9. The release job (not written yet, see below) builds once, tests that file and publishes that same file.
10. Install from the registry in an empty folder and render a chart. Only then change the install line in the README.

### What the release job must do when it is added

- Run only for tags that match `v*`, in a GitHub environment that needs a review by the maintainer.
- Use npm trusted publishing (OpenID Connect), so no long-lived token is stored in the repository. The job gets `id-token: write` and nothing more.
- Publish the file that the tests ran against. Do not build a second time.
- Attach the same file and its SHA-256 sum to a GitHub release.
- Never run for pull requests.

## When a release is broken

A published version number can never be used again. So the fix is always a new version.

1. **Tell users.** Mark the bad version: `npm deprecate lemma-charts@<bad> "Broken: use <good> instead"`. Do not unpublish it. Unpublishing breaks the builds of people who already use it.
2. **Fix forward.** Make the fix, raise the patch number, run the checklist again and release.
3. **If the fix takes long,** release the last good code again under a new patch number.
4. **The file on GitHub Pages** follows `main`. To bring back the last good file, revert the bad commit on `main`. The next deploy replaces the file.
5. Write what happened in `CHANGELOG.md` under the new version.

Users who need the same file every time should keep a copy of the tarball and their lockfile. The lockfile holds a checksum, so a changed file is noticed.

## Release notes

`node tools/release-notes.mjs` prints this text with the changelog part filled in.

```md
## Lemma Charts <version>

<One sentence: what is the main thing in this version?>

### Install

npm install lemma-charts@<version>

### Changes

<The part of CHANGELOG.md for this version.>

### Breaking changes

<"None." or each change with the code to write instead.>

### Sizes

<File sizes from the size report.>

### Checks

Built once on GitHub Actions and tested as the packed file: native tests, browser tests on desktop and touch, install in an empty project.
```
