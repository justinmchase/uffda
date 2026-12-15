---
id: cli-distribution-009
title: A failed JSR publish fails the job with the publish exit status
spec_ref: ".agents/specifications/languages/cli/distribution-and-release.spec.md#failure-and-rollback-contract"
---

# JSR Publish Failure Status

## Requirement

Preconditions:

- The Publish workflow's JSR job runs `npx jsr publish` and may retry that
  command. The job authenticates with GitHub OIDC (`contents: read` and
  `id-token: write`). It does not pass a publisher token.

Expected behavior:

- The step MUST capture the exit status of `npx jsr publish` itself.
- With `set -e`, that status MUST NOT be read from `$?` after an `if` whose
  condition was the publish command. That `if` yields 0 when the command
  failed, so the job would succeed after reporting a failed publish.
- When the last attempt fails, the step MUST exit with the captured status.
- A failed publish MUST NOT be treated as success, including when the command
  reports `actorNotScopeMember`.

Postconditions:

- A failed JSR publish fails the job.
- Tests: `scripts/jsr-publish.test.ts`.
