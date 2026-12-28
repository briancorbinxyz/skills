---
name: joy-release-notes
description: "Release notes, What's New, TestFlight and update text for customers. Invoke when preparing a release or asked what's new. Do not invoke for changelog entries, commits or PRs."
license: MIT OR Apache-2.0
---

# Release notes

The changelog is the complete record, said plainly and exactly. Release notes are the few changes
a customer will feel, said warmly. Write them from the changelog; never paste it.

If the project has its own release-notes rules or file, such as `RELEASING.md` or the top of
`RELEASE_NOTES.md`, they win over this skill.

## Steps

1. **Find what's new since the last release a customer could install.** Compare with that release's
   tag, not with last week's main. Read the changelog's section, or the commits if there isn't one.
2. **Drop what no customer will feel:** refactors, tests, CI, docs for contributors, and any bug
   that was made and fixed since that release. Then drop what few would miss: the changelog has it.
3. **Order by what they'll feel most,** then write each item by the rules below.
4. **Save it where the project keeps its notes:** `release-notes/X.Y.Z.md`, or a new section at the
   top of `RELEASE_NOTES.md`. If it has neither, use `release-notes/X.Y.Z.md`.
5. **Run `scripts/check --for X.Y.Z`** (in this skill's folder) from the project's root, and fix
   what it reports.
6. **Show the notes, and say what you left out.** Tagging, publishing and submitting are the
   owner's call.

## Rules

- **Every release has an item, and every item a bold headline** of a few words.
  `no-item`, `no-headline`
- **One or two sentences an item.** Exceptions, limits and exact figures stay in the changelog,
  unless the reader must act on one. Small crashes and stability fixes share one item. (judgement)
- **Something new: benefit first.** Say what they can now do, not how it works. Vary the opening:
  "Now you can …", "Meet …", "Your recipes now …". Show a moment they'd use it, such as planning
  Sunday lunch, rather than listing its options. (judgement)
- **A fix: before and after.** "Previously …; now …". `previously-now`
- **Only bugs that shipped.** If nobody could have met the bug, it gets no line. (judgement)
- **Only a "before" that happened.** Say who met the problem and when. If it was already fine for
  most people, don't write as if it was broken for everyone. (judgement)
- **Only what the changelog or the code says.** When an entry doesn't say which feature or
  setting it means, look in the code. If you still can't tell, keep the entry's own loose words in
  the notes and ask the owner; never publish the guess, even flagged. (judgement)
- **Say what else they'll notice.** A score that may rise, a saved file that no longer replays, a
  setting that moved. A breaking change says what to do about it. (judgement)
- **No issue, pull request or decision numbers.** `number-named`
- **Plain words.** No file names or internal names. Name a setting, type or command only where the
  reader needs it to use the change. (judgement)
- **Each product's notes read alone.** Don't mention a sibling edition or platform unless the
  reader has to act on it. (judgement)

An optional sentence above the items says what the release is about. A file for one release has no
title: the page it's published on has one. A one-fix patch needs one item
and no sentence.

## Wrong and right

A fix, in a developer tool:

- Changelog: **A package that depends on proptastic builds under `xcodebuild`.** Xcode builds a
  dependency with `-suppress-warnings`, which proptastic's warnings-as-errors setting conflicted
  with, so `xcodebuild test` stopped before compiling a test.
- Wrong: **Fixed `-suppress-warnings` conflict (#212).** Warnings-as-errors now holds only in our
  own builds.
- Right: **Builds under Xcode.** Previously `xcodebuild test` stopped before compiling a single
  test in a package that depends on proptastic; now it builds and runs your properties.

A feature, in a made-up recipe app:

- Wrong: **Added `StepTimerView`.** Durations are parsed from each step's text and scheduled as
  local notifications.
- Right: **Timers where you need them.** Now you can tap "simmer for 20 minutes" in any recipe to
  start the timer, and your phone tells you when it's done.

A "before" that didn't happen, in the same app:

- Changelog: The camera permission prompt moved from the first scan to the welcome screen. Scanning
  worked before for anyone who accepted the prompt.
- Wrong: **Scanning fixed.** Previously you couldn't scan a recipe card; now you can.
- Right: **Ready for your first scan.** The app now asks to use the camera when you set it up, so
  your first recipe card scans without a pause.

## Where the notes will be read

Write the notes once, then fit them to each place. Never let two places say different things.

- **GitHub release:** the notes as they are, then a link to the changelog's section.
- **App Store "What's New":** plain text, so no Markdown. One opening line, then `•` items with the
  headline as a short sentence. Trim to the changes people will feel most.
- **TestFlight, or an update message in the app:** a short, plain sentence or two for each change,
  in your readers' own words.
