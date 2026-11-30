# Repository instructions

## Commit, push, and release together

Whenever committing and pushing changes in this repository, publish a new
Windows release unless the user explicitly requests otherwise. This includes
documentation-only changes.

1. Check the working tree and commit only the intended changes.
2. Fetch version tags from `origin`. Use the version requested by the user;
   otherwise increment the patch number of the highest existing stable
   `vMAJOR.MINOR.PATCH` tag, comparing versions numerically. Start with `v0.1.0`
   if no version tags exist.
3. Commit the changes and create a fresh version tag pointing to that exact
   commit. Never move or reuse an existing release tag.
4. Push the intended branch and its new tag together:
   `git push --atomic origin <branch> refs/tags/<version>`.
   A branch-only push does not trigger a release.
5. Monitor the **Windows release** workflow for the new tag. Confirm it succeeds
   and the GitHub Release contains `FinalNinjaVsToxic2-windows-x64.zip` before
   reporting the release as published. If it fails, investigate and fix the
   failure; do not describe a queued or failed build as an available download.

The workflow in `.github/workflows/windows-release.yml` runs formatting, tests,
Clippy, release builds, and packaged self-tests before uploading both games,
their required assets, and the README. Keep generated executables and
`rust/dist` out of Git; distribute them as GitHub Release assets instead.
