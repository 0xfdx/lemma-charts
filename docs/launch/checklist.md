# Launch checklist

**Status: draft.** Nothing is posted until the maintainer says yes to each post.

## Before launch day

Do these on the deployed site, not on a local machine.

- [ ] `main` is green on GitHub Actions and the newest deploy is live.
- [ ] Open https://0xfdx.github.io/lemma-charts/ on a desktop browser and on a phone. The live chart starts. Text is readable before it starts.
- [ ] Open every page from the menu. Reload each one. No broken page, picture or script.
- [ ] `node tools/check-links.mjs dist --external` passes on a fresh build.
- [ ] In an empty folder: `npm init -y`, then the install line from the README, then the quick start code. A chart shows up.
- [ ] Paste the home page address into a chat app and into the preview tools of the places you post in. The card shows the logo and the chart, also in the square crop on a phone.
- [ ] Upload `docs/brand/social-preview.png` under **Settings → Social preview** of the repository.
- [ ] The About text, the website link and the topics of the repository match the README.
- [ ] The benchmark page shows the run you want to quote. Each number in a post is on that page.
- [ ] The issue forms work: open one of each kind in a test and close it again.
- [ ] Turn on **Private vulnerability reporting** (Settings → Code security), so the link in SECURITY.md works.
- [ ] Decide on Discussions. See [`../community/discussions.md`](../community/discussions.md).
- [x] Open the draft issues that fit from [`../community/issue-drafts.md`](../community/issue-drafts.md), so new visitors find tasks. Done on 2026-12-21: seven first issues are open, #8 to #14. Four drafts still wait.
- [ ] Write down the numbers in [`measurement.md`](measurement.md) as the baseline.
- [ ] Ask two or three developers who do not know the project to follow the quick start while you watch. Write down each place where they stop or guess. Fix those first.

## Launch day

- [ ] Pick **one** place for the first post. Hacker News fits the story of how it is built. Post in the morning of a working day in the time zone of most readers.
- [ ] Read the rules of that place again on the day. They change. Start from [`posts/rules.md`](posts/rules.md).
- [ ] Write the post text yourself, by hand. Hacker News and the Rust forum do not allow text that an AI tool wrote or edited. The files in `posts/` are lists of facts, not text to paste.
- [ ] Post from your own account. Say that you are the author.
- [ ] Write every reply yourself too.
- [ ] Stay near the post for the next hours. Answer every technical question. Say "I do not know yet" when that is true.
- [ ] When someone finds a mistake in a number or a claim, fix the page first and then say so in the thread.
- [ ] Do not ask anyone to vote, star or comment. Do not post from a second account.

## The next 48 hours

- [ ] Go through every bug report. Try to see the bug yourself. Label it.
- [ ] Fix anything that stops a new user in the quick start the same day.
- [ ] Post in the next places one at a time, with the text written for that place. Leave a day between posts. Do not paste the same text twice.
- [ ] r/webdev: only on the day its rules allow your own project (a copy of the rules says Saturday). r/rust: read its newer rules for project posts first. r/algotrading: only after its moderators say yes.
- [ ] Write a short follow-up in the first thread when a reported problem is fixed.

## After 7 days and after 30 days

- [ ] Fill in the table in [`measurement.md`](measurement.md).
- [ ] Write five lines: what people tried, where they got stuck, what they asked for most, what surprised you, what you will change.
- [ ] Move the roadmap to match. Close or re-label issues that went quiet.
- [ ] Thank contributors by name in the changelog.

## Rules that always hold

- Only made-up data in pictures, clips and examples.
- No bought stars, no vote rings, no mass direct messages, no scraping of user lists.
- No made-up numbers, quotes or rankings. Every performance number links to the saved run.
- "GitHub Trending" is a hope, not a goal you can promise or plan for.
