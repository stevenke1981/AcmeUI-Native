# Optimization checklist audit — 2026-11-10

## Goal
Produce a Traditional Chinese, evidence-backed optimization checklist for AcmeUI-Native. This is a read-only implementation audit plus new documentation, not a request to change SDK code or release artifacts.

## Baseline and execution
- Baseline HEAD: `7171d4b` (resolve full SHA when reporting).
- Existing untracked evidence/runtime files and result reports belong to the current workspace; do not modify or remove them.
- Lead owns only this brief, `docs/status/optimization-checklist-20261110.md`, and the new timestamped final report.
- Research worker is read-only, with no write lease. No git add/commit/stash/checkout, dependency installation, external publication or native UI action.
- Host task API does not expose model/effort selection. Do not claim a particular model or team-* runtime identity. Global workflow kit files were access-denied; use accessible repository contracts without bypassing restrictions.

## Read-only references
Read `AGENTS.md`, `.agents/README.md`, `.agents/roles/architecture.md`, `docs/agent-team/WORKFLOW.md`, `docs/specs/{spec,plan}.md`, `docs/status/{todos,STATUS}.md`, `docs/agent-team/ROADMAP.md` and relevant code/tests. Grep before reading larger files.

## Research scope
Summarize architecture and identify 8–12 concrete improvement candidates in runtime, retained/layout/event pipeline, text/atlas, CPU/GPU rendering, SDK API and performance. Inspect current source before calling an old TODO a current defect. Return only a concise summary with repository paths/line numbers, finding classification, impact and acceptance suggestions. Identify recently fixed areas that should not be reopened.

## Shared findings contract
- OBSERVED: visible in current code/configuration.
- REPRODUCED: backed by a command actually run during this audit.
- TRACKED/NOT_RUN: explicitly documented limitation or manual evidence gap, not reproduced here.
- HYPOTHESIS: requires measurement or reproduction; never claim a verified defect.
- P0 only for confirmed build/data-loss/critical safety failures. P1 for core workflow/reliability or release acceptance gaps. P2 for measured performance, maintainability and usability. P3 for optional scope expansion.
- Each checklist task must have a concrete completion condition. No arbitrary FPS targets, mandatory crate extraction, rewrites, new GPUI dependency, or public platform-specific types.

## Verification and report
No Rust source changes, so a fresh full workspace test is not required for this documentation task. Record source SHA, actual commands/checks, and NOT_RUN for native IME/DPI/GPU/screen-reader acceptance or unexecuted CI. Existing passing logs are historical, not a pass on this audit SHA. Validate all cited paths and checklist structure before delivery.
