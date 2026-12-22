# Bounded maintenance loop

## Purpose

Provide a low-maintenance watchdog for repository health while the project is still too small to justify a self-modifying agent platform. The loop is deliberately deterministic: it checks the repository, records failures in GitHub Actions, and leaves code changes to a separately reviewed pull request.

## Executable cycle

The `.github/workflows/maintenance.yml` workflow runs weekly and on manual dispatch. Each run performs, in order:

1. Run the standard-library unit tests for the invariant checker.
2. Check repository contracts: workspace MSRV, unsafe-code policy, lockfile, dependency version declarations, workflow permissions/timeouts/action pins, and Android network-permission denylist.
3. Check Rust formatting.
4. Run the locked Rust workspace test suite.
5. Run Clippy with warnings denied.

A failed stage fails the workflow. Later stages are not treated as successful, and a green result is valid only for the exact commit and workflow run shown by GitHub Actions. A later scheduled run starts a fresh cycle against the then-current default branch.

## Recursive improvement protocol

The outer cycle is recurring; the repair cycle is finite and evidence-driven:

`OBSERVE -> CLASSIFY -> PROPOSE -> PATCH -> VERIFY -> ADVERSARIAL REVIEW -> ACCEPT | REVERT`

- **Observe:** capture the failing command, exit code, exact commit SHA, workflow run URL, and relevant log excerpt.
- **Classify:** distinguish deterministic source failures, dependency/advisory failures, infrastructure/transient failures, and missing evidence.
- **Propose:** create one narrowly scoped remediation task with an expected invariant and a regression test.
- **Patch:** make changes on a dedicated branch. Never let a failed check rewrite the default branch.
- **Verify:** rerun the smallest relevant test, then the complete maintenance cycle on the proposed head.
- **Adversarial review:** check for weakened assertions, broader permissions, unpinned actions, hidden network access, and claims unsupported by the run.
- **Accept or revert:** merge only through the repository's normal reviewed PR path; otherwise revert the patch and preserve the failure evidence.

## Hard limits

- No more than **2 repair attempts per root failure**.
- No more than **3 decompositions** of one root task.
- At most **1 retry** for a clearly transient provider or runner failure; do not retry deterministic compiler, test, or policy failures without a code/configuration change.
- No indefinite polling, recursive agent spawning, automatic merge, release, secret access, or default-branch mutation.
- Never mark an unrun check as passed. Never infer Android, hardware, cryptographic, KDBX interoperability, or runtime-networking properties from these repository checks.
- A repeated identical failure with no new evidence is a stop condition, not an invitation to loop harder.

## Current autonomy boundary

This workflow is an executable recurring watchdog, **not an autonomous coding agent**. It does not call an LLM, create patches, open PRs, or merge code. Those actions require a future worker with explicit tool permissions, an isolated patch workspace, a bounded task packet, and a human-reviewed merge gate. Until that exists, GitHub Actions supplies the reliable recurring observation and verification layer without pretending that independent agents are running.

## Operator recovery

For a failed run, open the exact run from the Actions tab, retain the failing job log, and create a PR containing the smallest correction plus a regression test. Use `workflow_dispatch` after the PR head is updated. The weekly schedule is a safety net, not a substitute for validating a change before merge.
