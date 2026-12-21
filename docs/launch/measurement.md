# What to measure

**Status: draft plan.** The library has no tracking code and should not get any by default. Everything below comes from GitHub itself or from watching people use the quick start.

## Baseline

Read on 20 December 2026, the day the repository was created.

| Number | Value | Where it comes from |
| --- | ---: | --- |
| Stars | 0 | Repository page |
| Forks | 0 | Repository page |
| Watchers | 0 | Repository page |
| Open issues | 0 | Issues tab |
| Open pull requests | 0 | Pull requests tab |
| Views in the last 14 days | 0 | Insights → Traffic |
| Unique visitors in the last 14 days | 0 | Insights → Traffic |
| Clones in the last 14 days | 0 | Insights → Traffic |
| Referring sites | none | Insights → Traffic |

GitHub keeps traffic numbers for 14 days only. Write them down on the same weekday each week, or they are gone.

## How to read the numbers again

```sh
gh api repos/0xfdx/lemma-charts --jq '{stars: .stargazers_count, forks: .forks_count, watchers: .subscribers_count, open_issues: .open_issues_count}'
gh api repos/0xfdx/lemma-charts/traffic/views --jq '{count, uniques}'
gh api repos/0xfdx/lemma-charts/traffic/clones --jq '{count, uniques}'
gh api repos/0xfdx/lemma-charts/traffic/popular/referrers --jq 'map({referrer, count, uniques})'
gh api repos/0xfdx/lemma-charts/traffic/popular/paths --jq 'map({path, count, uniques})'
```

The traffic calls need an account with push access to the repository.

## The table to fill in

Compare windows of seven days with each other.

| Number | Baseline | Day 7 | Day 30 |
| --- | ---: | ---: | ---: |
| Unique visitors (7 days) | 0 | | |
| Unique cloners (7 days) | 0 | | |
| Stars | 0 | | |
| Forks | 0 | | |
| Issues opened by other people | 0 | | |
| … of these, bug reports with steps that show the bug | 0 | | |
| Pull requests from other people | 0 | | |
| … of these, merged | 0 | | |
| People with a second merged pull request | 0 | | |
| Top three referring sites | none | | |
| npm downloads (7 days) | 0 | | |

**Read npm downloads with care.** The number counts every fetch, also by mirrors and build machines. Use it as a trend, not as a count of people. The file on GitHub Pages gives no download counts.

## The quick start test

This is the number that matters most before launch. Sit next to a developer who has not seen the project, or share a screen.

1. Give them only the address of the repository.
2. Ask them to get a chart with their own numbers on screen. Do not help.
3. Start a timer when they open the page. Stop it when the chart shows.

Write down for each person:

| Person | Setup they chose | Chart on screen? | Minutes | Where they stopped or guessed |
| --- | --- | --- | ---: | --- |
| 1 | | | | |
| 2 | | | | |
| 3 | | | | |

A good result is every person done in under five minutes. Each place where someone stops is a bug in the docs.

## Keep what you saw apart from what you think

Write two lists after each window.

- **Seen:** things you can point at. "Eleven visitors came from news.ycombinator.com." "Three people asked how to use it with Next.js."
- **Guess:** your reading of why. "The Hacker News post brought the stars." Mark each guess as a guess. A star count that goes up after a post is not proof that the post caused it.

## What not to do

- Do not add analytics scripts, tracking pixels or a "phone home" call to the library, the examples or the website.
- Do not collect names or contact details of the people who starred or forked.
- Do not compare star counts with other projects in public posts.
