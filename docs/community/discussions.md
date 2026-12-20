# Plan for GitHub Discussions

**Status: draft. Discussions are switched off today.** Switching them on is a change of the repository settings, so the maintainer decides.

## Groups to create

| Group | Kind | What goes there |
| --- | --- | --- |
| Questions | Question and answer | "How do I ...?" Someone marks the best answer. |
| Show your chart | Open talk | Pictures, demos and examples built with the library. Made-up or public data only. |
| Ideas | Open talk | Early ideas that are not yet a clear feature request. A good idea becomes an issue. |
| Indicator scripts | Open talk | Rhai scripts to share and improve. Remind people to read a script before they run it. |
| Announcements | Only the maintainer posts | Releases and breaking changes. |

Remove the default groups that are not in this list, so there are few places to look.

## First posts to pin

1. **Welcome.** What the library is, a link to the playground, the quick start and the roadmap. One line on the rules: be kind, use made-up data, no trading advice.
2. **Where did the quick start go wrong for you?** One thread to collect every place where a new user got stuck.

## After Discussions are on

Add this entry to `.github/ISSUE_TEMPLATE/config.yml`, so people with a question go to the right place:

```yaml
  - name: Ask a question
    url: https://github.com/0xfdx/lemma-charts/discussions/categories/questions
    about: For "how do I" questions. Issues are for bugs and feature requests.
```

Add a "Questions" link to the README and to the footer of the website too.
