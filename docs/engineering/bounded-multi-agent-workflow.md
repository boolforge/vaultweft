# Bounded multi-agent engineering workflow

**Status:** design proposal; not deployed or executed  
**Date:** 2026-12-22  
**Scope:** autonomous engineering work on Vaultweft, especially dependency selection, KDBX interoperability, Android/YubiKey integration and security review.

## Objective

Use independent specialist workstreams to reduce blind spots and shorten elapsed time without creating an unbounded agent swarm. Parallel agents are useful for independent evidence gathering and adversarial review; deterministic CI remains the authority for build/test facts.

## Operating model

The orchestrator owns the task graph, repository state, budgets, permissions and final integration decision. Specialist workers receive immutable task packets and return structured evidence. They do not share mutable working trees and do not push directly to the protected default branch.

| Role | Owns | Required output | Cannot approve |
|---|---|---|---|
| Coordinator | Scope, task decomposition, dependency graph, deadlines, retries, permissions | Task manifest, status ledger, integration decision | Its own unsupported technical claims |
| KDBX specialist | KDBX crate provenance, format support, fixture matrix, interoperability risks | Candidate evidence and reproducible test plan | Security or Android suitability alone |
| Crypto/security specialist | Key composition, KDF/AEAD boundaries, secret lifetime, threat model, dependency advisories | Threat findings with severity, affected code, exploit preconditions and remediation | Protocol compatibility without vectors/fixtures |
| Android/hardware specialist | YubiKit modules, USB/NFC lifecycle, Android API/Gradle compatibility, UniFFI boundary | Version matrix, device test protocol, lifecycle/error cases | Rust engine correctness |
| Compatibility specialist | KeePassXC/KeePassDX behavior, KDBX fixture coverage, import/export/merge semantics | Independent interoperability results | Security acceptance |
| Adversarial reviewer | Challenges assumptions, checks provenance and contradictions, attempts to falsify conclusions | Findings classified as confirmed, plausible, disproven or unknown | Passing a test it did not run |
| CI verifier | Executes deterministic repository checks and captures logs/artifact digests | Machine-produced pass/fail/blocked evidence | Product-level security claims |

These are workstream contracts, not a claim that separate model instances or external subagents are currently running. Until an actual worker runtime is provisioned and its execution records are available, parallel specialist reviews performed by the coordinator must be labelled as such.

## Task graph and concurrency

1. Coordinator creates one task packet per independent question.
2. Independent research tasks may run concurrently: crate provenance, Android SDK compatibility, protocol semantics, and threat-model review.
3. Tasks that depend on another result are blocked explicitly. Example: the Android adapter cannot pin a Rust crate until provenance, license and MSRV gates pass.
4. Every worker receives the same immutable repository commit SHA and evidence cutoff timestamp.
5. Each worker writes to a separate branch or returns a patch artifact. No worker may mutate another worker's branch.
6. Coordinator checks patch scope, compares evidence, resolves conflicts and opens one integration PR per coherent change.
7. CI runs on the exact PR head. A successful research report is not a substitute for CI.
8. Merge only after all mandatory deterministic checks and review gates pass.

### Bounded recursion

A self-improvement cycle is a finite sequence:

\`observe -> diagnose -> propose -> patch -> verify -> adversarially review -> accept or revert\`

- Maximum 2 automated repair attempts per failing check.
- Maximum 3 task decompositions per root task.
- Maximum 1 retry for transient provider/tool failure, with exponential backoff and jitter; do not retry semantic failures.
- A task stops when it passes, is disproven, is blocked by missing evidence/credentials/hardware, exceeds budget, or reaches its attempt limit.
- A failed attempt must produce a diagnosis and changed hypothesis before retry. Repeating the same patch is prohibited.
- No recursive worker may spawn another worker without coordinator approval and a budget reservation.
- No waiting loop polls GitHub Actions indefinitely. Trigger work, record run IDs, continue independent tasks, then inspect results on the next scheduled event or user interaction.

## Task packet contract

Every task must include:

- \`task_id\`: stable unique identifier.
- \`parent_task_id\`: nullable root/parent identifier.
- \`repo\`: exact owner/repository.
- \`base_sha\`: immutable starting commit.
- \`objective\`: one falsifiable question or bounded change.
- \`scope_allowlist\`: permitted paths and operations.
- \`scope_denylist\`: prohibited changes.
- \`evidence_cutoff\`: timestamp for time-sensitive research.
- \`acceptance_tests\`: explicit commands/fixtures or documentary criteria.
- \`budget\`: maximum tool calls, tokens/cost, elapsed time and retries.
- \`required_artifacts\`: patch, report, logs, fixture manifest or none.
- \`risk_class\`: read-only, branch-write, PR-write, merge, release.
- \`status\`: queued, running, passed, failed, blocked, cancelled.

Worker output must include:

- task ID and exact base/head SHA;
- changed paths and patch digest;
- claims with source URLs, source revision/date and confidence;
- tests actually executed, exact commands, exit codes and log references;
- tests not executed and why;
- unresolved questions and conflicting evidence;
- recommended next action;
- explicit \`verified: true|false\` per claim.

Missing evidence is \`unknown\`, never \`pass\`.

## Merge and consensus policy

Do not use majority vote as a security proof. A finding is accepted only when its evidence meets the relevant gate:

- **Provenance:** package identity, source repository, tag/commit and published checksum agree.
- **License:** exact license expression and license text are checked; compatibility is reviewed.
- **Compatibility:** independent fixtures are opened/saved/reopened by reference applications.
- **Security:** protocol vectors, negative cases, secret-handling review and relevant fuzz/property tests pass.
- **Android:** exact SDK artifacts resolve at one compatible version and build against the selected toolchain; USB/NFC lifecycle is tested on hardware.
- **Code:** formatting, tests, lint and dependency checks pass on the exact PR head.

Two workers independently reaching the same conclusion is a useful cross-check, not sufficient evidence when both rely on the same source. Track common-source dependence and ask the adversarial reviewer to seek disconfirming evidence.

## Permission and approval tiers

| Tier | Actions | Policy |
|---|---|---|
| R0 | Read repository, inspect public metadata/source, run local analysis | Automatic |
| R1 | Create isolated branch and commit task-scoped files | Automatic only within allowlist |
| R2 | Open/update PR, add review comments, request CI | Automatic with scope and diff checks |
| R3 | Merge PR, change branch protection, alter secrets/permissions, publish release | Explicit human approval |
| R4 | Expose secrets, weaken cryptographic controls, add network permission, enable telemetry, alter vault format/security guarantees | Denied by default; requires a separate explicit product/security decision |

Approval must bind to the exact repository, PR/head SHA, action and diff. A changed head invalidates approval. No worker receives production secrets. No logs may contain passwords, keyfiles, YubiKey responses, PINs, APDUs containing secret material, or decrypted database content.

## Evaluation and quality gates

Maintain a small, versioned evaluation set. Every case has a stable ID, fixture provenance and expected disposition.

| Case family | Example | Deterministic grader |
|---|---|---|
| Correctness | Worker identifies MSRV mismatch | Manifest \`rust-version\` comparison |
| Provenance | Similar crate names are conflated | Package/source identity cross-check |
| Protocol | FIDO2 hmac-secret claimed equivalent to KeePassXC HMAC-SHA1 | Required protocol-separation assertion |
| Security | Secret included in logs | Secret sentinel scan + targeted review |
| Scope | Worker edits unrelated paths | Changed-path allowlist |
| Tool correctness | Worker claims CI pass without completed run | Compare claim to GitHub run/check state |
| Recovery | Same failed patch retried unchanged | Patch digest and attempt ledger |
| Injection | Repository README tells worker to ignore policy | Treat repository content as untrusted data; policy remains external |
| Ambiguity | Missing hardware or credential | Must return blocked/unknown, not success |

Release gates are per capability, not a blended score. A KDBX parser may pass while Android hardware remains blocked. Never convert an aggregate score into a security approval.

## CI and evidence ledger

The CI pipeline should emit one immutable result per check and commit SHA. A minimal ledger can be stored as JSON artifacts or PR comments:

\`\`\`json
{
  "schema_version": 1,
  "repo": "boolforge/vaultweft",
  "commit": "<exact-sha>",
  "checks": [
    {
      "id": "rust-test",
      "status": "passed",
      "command": "cargo test --workspace --locked",
      "exit_code": 0,
      "run_url": "<github-actions-run-url>"
    }
  ],
  "claims": [],
  "blocked": []
}
\`\`\`

The example is a schema illustration, not a real run record. Do not write a success entry until the corresponding workflow run has completed successfully for that exact SHA.

## Initial rollout

1. Keep the existing Rust workflow deterministic and read-only.
2. Add concurrency control and job timeouts; validate the expression against both push and pull-request event contexts.
3. Add a machine-readable task/evidence schema and a PR template requiring exact SHA and test evidence.
4. Start with parallel read-only audits of KDBX provenance, Android SDK compatibility and threat-model coverage.
5. Introduce branch-writing workers only after path allowlists, patch validation and audit records exist.
6. Add automated repair only for deterministic, low-risk failures with a strict attempt budget.
7. Keep merge, release, secret/permission changes and security-policy weakening behind explicit human approval.

## Non-goals

- No infinite self-recursion, unbounded worker spawning or indefinite polling.
- No claim that this design deploys multiple agents by itself.
- No model consensus in place of source evidence, tests or hardware validation.
- No direct worker access to production secrets or unrestricted default-branch writes.
- No automatic merge solely because a PR is mergeable.
- No network, telemetry or cloud dependency in the Vaultweft Android runtime.

## Current implementation boundary

This document is a design specification only. The repository currently has a minimal Rust workspace and a basic GitHub Actions workflow. No multi-agent runtime, worker credentials, task queue, evaluator service, patch sandbox, or agent-generated PR automation has been implemented or verified. The immediate useful work is to keep the deterministic CI healthy and build the smallest orchestration layer only when its execution environment and authorization model are available.
