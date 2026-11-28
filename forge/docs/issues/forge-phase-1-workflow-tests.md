# Phase 1: point the workflow tests at the neutral CI definition

- Epic: forge
- Phase: 1
- Priority: medium

`jimhillr/workflow_tests` has 17 test files, `pinned_actions_tests.rs` among them, and they parse `.github/workflows/*.yml` directly. Once `chores forge render` exists, these tests should check the neutral definition, and the drift check (conformance case 11) should prove each host's output matches. Keep the action-pinning test for the GitHub and Forgejo output. Add an image-digest pinning test for the GitLab output.
