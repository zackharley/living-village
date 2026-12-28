# Publishing a milestone

Use main for integrated source and GitHub Releases for downloads. Keep feature branches short-lived. The gh-pages branch serves the website. Old milestone branches and download branches are historical.

1. Add an entry at the top of CHANGELOG.md with a unique heading such as `## M20 — Production chains`. Use lowercase tags such as `m20` or `m20.1`. The tag identifies the project milestone. The app version in visual/export_presets.cfg is a separate numeric version. Update both app version fields, the Observer banner and its guide.
2. Follow observatory/guide.md. Regenerate the reading room, run scripts/verify, review the changes and integrate them on main. Wait for the Observatory check to pass.
3. From the intended main commit, run `git tag -a m20 -m "M20 — Production chains"` and `git push origin refs/tags/m20`, substituting the new milestone. Never move a published tag.
4. The Mac milestone release workflow checks the tag against main and the changelog. It builds the universal app on macOS, checks signatures and runs the Chronicle and Observer smoke tests. A separate publishing job attaches Village-Observer-Mac.zip and SHA256SUMS to the release. GitHub supplies source archives.
5. Check the [latest release](https://github.com/zackharley/living-village/releases/latest). Download both assets to an empty folder and run `shasum -a 256 -c SHA256SUMS`. Test on physical Macs before claiming hardware compatibility. These development builds are ad hoc signed and unnotarized.

For a transient failure, rerun the failed job. For a source correction, add a patch entry and tag a new main commit. Do not commit ZIP files. For a local build on macOS, use Godot 4.4.1 with the matching export template, Rust, Xcode command line tools and a Godot executable named Godot on PATH. Run scripts/package-mac.

If a Mac runner is unavailable, use Actions → Mac milestone release → Run workflow on main with the existing tag and another runner. Cancel a queued duplicate once the replacement starts.
