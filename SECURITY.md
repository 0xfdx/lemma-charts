# Security

## Report a problem in private

Please do not open a public issue for a security problem.

Use the **Report a vulnerability** button on the [Security tab](https://github.com/0xfdx/lemma-charts/security/advisories/new) of the repository. Only the maintainer can read what you send there.

Please include:

- what the problem is and what an attacker could do with it,
- the smallest example that shows it (candles, a script, a saved drawing file or a few lines of code),
- the browser and its version, and the commit or the date of the build you used.

The maintainer reads every report and answers in the same private thread. This is a small project, so an answer can take some days. Please give the maintainer time to ship a fix before you write about the problem in public.

## What counts

Lemma Charts runs in the browser. It does not open network connections by itself. The host app gives it candles, scripts and saved drawings. These are security problems:

- An indicator script that gets out of its limits. A script must not read data of the host page, reach the network, or keep the page busy for a long time. The engine stops a script after 200,000 steps.
- A saved drawing file, a candle or a script that makes the engine crash, hang or use memory without limit.
- Text from data, such as a drawing label or a script name, that ends up running as HTML or JavaScript in the page.
- A weak spot in how the package is built and served: the GitHub Actions workflows and the package file on GitHub Pages.

These are not security problems of this library:

- Bugs in the host app, its data source or its login.
- Wrong trading results. The library draws charts and marks signals. It does not place orders.

## Scripts from other people

Treat an indicator script from another person as code. The engine limits what a script can do, but only run scripts that you trust. Never run a shared script without asking the user first.

## Which versions get fixes

Only the newest build from the `main` branch gets fixes. There are no older supported versions yet.
