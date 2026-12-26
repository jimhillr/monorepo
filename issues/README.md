# Issues

Every open task in this monorepo is one Markdown file in the `issues/`
folder of the project that owns it: `<project>/issues/`. This root folder
holds only [`human/`](human/), the tasks only a person can do. An issue
that touches every project still has an owner, the project whose rule,
command or workflow it changes, so a file here fails the audit (ISS-006;
Jim, 2026-12-26: "we have a lot of issues not assigned to a project in a
folder called Repo-wide. We shouldn't have those"). Who owns what is in
[standards/docs/issue-management.md](../standards/docs/issue-management.md#which-project-owns-an-issue),
with the format and the rules. One file per issue means parallel PRs add
and close issues without touching the same file, so they don't conflict.

To see the list, run `mise run //:issues` (it is generated, never
committed).

Which projects agents work first is set by Jim in
[genai/priorities.toml](../genai/priorities.toml) (format in
[genai/docs/priorities.md](../genai/docs/priorities.md)); run
`cargo run --quiet --manifest-path chores/Cargo.toml -- priorities` for
the table. An epic's notes are in the `README.md` of the `issues/` folder
that holds its issues.
