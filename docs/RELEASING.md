# How to make a release

Only the maintainer makes a release. No workflow in this repository can publish, because there is no registry token here.

The package is on the npm registry as [`lemma-charts`](https://www.npmjs.com/package/lemma-charts). The newest build of `main` is also a file on GitHub Pages, `lemma-charts.tgz`. That file is built again on every push to `main` and has no fixed version.

This page has six parts: the dry run that anyone can do, the package name, a release by hand, a release from a workflow, what to do when a release is broken, and the text for release notes.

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

The name is `lemma-charts`. The first publish gives the name to the npm account that runs it. So log in with the account that should own the project before the first publish. More owners can be added later with `npm owner add`.

The list of versions on npm also has `0.0.0-stage`. npm made that version by itself while it processed the first publish. It holds a short note and no code. A plain `npm install lemma-charts` does not pick it.

## A release by hand

Version 0.1.0 was made this way. npm does not let a workflow publish a package that does not exist yet, so the first release must come from the maintainer's machine. Use these steps for a later release too, as long as there is no release workflow.

Do these in order. Stop at the first step that fails.

1. The maintainer has said yes to this release and to the version number.
2. Make a branch for the release. In `CHANGELOG.md`, move the lines under **Unreleased** to a new heading with the version and the date. Check the version rules in [VERSIONING.md](VERSIONING.md).
3. Set the same version in `package.json` and in `Cargo.toml` (`[workspace.package]`). Run `cargo check` so `Cargo.lock` follows.
4. Open a pull request and wait until its checks are green.
5. Build the package once from that commit and test that exact file:

   ```sh
   npm ci
   npm run build
   npm run site
   node tools/consumer-test.mjs dist/lemma-charts.tgz
   cp dist/lemma-charts.tgz lemma-charts-<version>.tgz
   shasum -a 256 lemma-charts-<version>.tgz
   ```

   Keep the copy. It is the file that gets published. Do not build again after this step.

   Always build with `npm run build`. It keeps the folder names of your machine out of the WebAssembly file. Those names hold your user name, and a published file can not be changed later. The check after the build stops with an error when a folder of your machine is still inside.
6. Open the playground from that build on a phone and on a desktop browser.
7. Log in and publish the file. npm asks for your second sign-in step. Keep the `./` in front of the file name. Without it npm can take the name for an address on GitHub.

   ```sh
   npm login
   npm publish ./lemma-charts-<version>.tgz
   ```

   To see what would be sent without sending it, add `--dry-run`.

   npm answers that the package is being processed. The new version is not there at once. For 0.1.0 it took about two minutes. Wait until this command prints the version and not an error:

   ```sh
   npm view lemma-charts@<version> version
   ```

8. Check the copy on the registry. Get it into an empty folder and run the same test on it:

   ```sh
   npm pack lemma-charts@<version> --pack-destination /tmp
   shasum -a 256 /tmp/lemma-charts-<version>.tgz
   node tools/consumer-test.mjs /tmp/lemma-charts-<version>.tgz
   ```

   The sum must be the one from step 5.

   A plain `npm install lemma-charts` can still give the older version for a few minutes on a machine that asked npm shortly before. npm remembers an answer for five minutes.

9. Merge the pull request to `main`. Move `main` forward to the commit of the pull request, so the commit keeps its hash and the tag in the next step points at a commit on `main`:

   ```sh
   git push origin <branch>:main
   ```

   The rules of `main` allow this push when the check **All checks passed** is green on that commit. The squash and rebase buttons on GitHub make a new commit with another hash.

10. Tag the commit the package was built from and make a GitHub release with the same file:

    ```sh
    git tag v<version> <commit>
    git push origin v<version>
    node tools/release-notes.mjs <version> > notes.md
    gh release create v<version> ./lemma-charts-<version>.tgz --title "Lemma Charts <version>" --notes-file notes.md
    ```

A published version number can never be used again. If step 8 fails, do not try to publish the same number once more. Follow [When a release is broken](#when-a-release-is-broken).

## A release from a workflow

This is not set up yet. It can be added now that the package exists on the registry. What the job must do:

- Run only for tags that match `v*`, in a GitHub environment that needs a review by the maintainer.
- Use npm trusted publishing (OpenID Connect), so no long-lived token is stored in the repository. The job gets `id-token: write` and nothing more. The maintainer adds the repository and the workflow file as a trusted publisher in the settings of the package on npmjs.com. Read [npm's page about trusted publishers](https://docs.npmjs.com/trusted-publishers) first. It says a new trusted publisher must be used for a publish soon after it is added, so add it shortly before the first release from the workflow.
- Publish the file that the tests ran against. Do not build a second time.
- Attach the same file and its SHA-256 sum to a GitHub release.
- Never run for pull requests.

## When a release is broken

A published version number can never be used again. So the fix is always a new version.

1. **Tell users.** Mark the bad version: `npm deprecate lemma-charts@<bad> "Broken: use <good> instead"`. Do not unpublish it. Unpublishing breaks the builds of people who already use it.
2. **Fix forward.** Make the fix, raise the patch number, run the steps again and release.
3. **If the fix takes long,** release the last good code again under a new patch number.
4. **The file on GitHub Pages** follows `main`. To bring back the last good file, revert the bad commit on `main`. The next deploy replaces the file.
5. Write what happened in `CHANGELOG.md` under the new version.

Users who need the same file every time should keep a copy of the tarball and their lockfile. The lockfile holds a checksum, so a changed file is noticed.

### When a file must come off npm

This is for a file that must not stay public, for example one that holds something private. A version that is only broken stays, with a warning, as said above.

Do these in order. Versions 0.1.0 and 0.2.0 were removed this way on 2026-12-21, and two of the steps were learned then.

1. Publish the fixed version first.
2. **Wait until npm shows it.** npm works on a new version for some minutes. Go on only when this prints the version:

   ```sh
   npm view lemma-charts@<new> version
   ```

3. Remove the old version. npm always allows this in the first 72 hours after a publish.

   ```sh
   npm unpublish lemma-charts@<bad>
   ```

4. **Check which version a plain install gives.** When the removed version was the newest one, npm moves the name `latest` to the highest version that is left. That can be the placeholder `0.0.0-stage`, which holds no code.

   ```sh
   npm dist-tag ls lemma-charts
   npm dist-tag add lemma-charts@<new> latest
   ```

5. Take the file off GitHub too. This repository has immutable releases turned on, so a file can not be removed from a published release. Only the whole release can be deleted, with `gh release delete v<bad>`. The tag stays.

Other sites can keep a copy of a file that was public, even for a short time. So treat what was in it as known.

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

Built once and tested as the packed file: native tests, browser tests on desktop and touch, install in an empty project.
```
