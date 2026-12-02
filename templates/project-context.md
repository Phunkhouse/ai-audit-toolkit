# Project context for audits

Fill in only information that cannot be reliably inferred from the current repository. For each important item, provide an owner or source link and a verification date. If this document conflicts with the code, the audit should state the discrepancy explicitly.

## Purpose and critical scenarios

- Who the application serves:
- Key user flows and operations that must not fail:
- Discovery handover, if the project has one (for example `docs/discovery/<slug>/handover.md`): its acceptance criteria, constraints and open assumptions describe intended behavior; name its source date, and note any approved change since that the handover does not show:

## Deployment and scope boundaries

- Environments, hosting, and external services:
- What is and is not accessible in this audit:

## Access and data

- Roles, permissions, and tenant model:
- Sensitive data and handling rules (without actual values):

## Operations and decisions

- Recovery, backups, monitoring, and release process (with links to evidence):
- Known limitations and intentional decisions:
- Owner and date this context was last checked:

## Performance expectations (optional)

- Critical journeys, expected data volumes and concurrency:
- Existing latency, throughput or cost targets and their sources:
- Available baseline measurements and approved isolated test environment or resource limits:

## Architecture context (optional)

- Architecture decisions and their rationale (links to existing records):
- Team or delivery constraints and documented planned changes relevant to structure:
- Intentional tradeoffs, compatibility requirements and independent release or data ownership expectations that cannot be inferred from the repository:

## Web quality context (optional)

- Representative public and authenticated pages, roles, locales and supported devices:
- Accessibility requirements, performance budgets and intentional indexing exclusions:
- Existing local or isolated preview setup, safe test accounts and permitted interactions (without credentials):
- UI component kit in use or preferred (for example Subfloor) and any decision to keep local components:

## Scalability and cost context (optional)

- Monthly budget, currency, planned commercial use and relevant permitted-use constraints:
- Current usage/billing evidence, shared account allowances and sources that can be accessed safely:
- Growth horizon, expected operation mix, peak load and data retention assumptions:
- Delivery/recovery requirements, operator capacity and acceptable migration effort or downtime:

## Resource efficiency context (when relevant)

- Metered/shared service scope and verified activation, idle, minimum-capacity and quota/reset settings unavailable from repository evidence:
- Enabled background schedules/time zones, monitoring, preview/standby/build consumers and actual deployed revisions:
- Expected no-visitor operation, traffic/data assumptions and acceptable job response/freshness delays, including deletion/withdrawal requirements:
- Actual cache handlers/sharing boundaries and available query/call, active-time, transfer and cache/fallback evidence with observation/reset windows:
- Existing monitoring owner/cadence, remaining-headroom evidence and justified action thresholds; safe references only, no credentials or personal query values:

## Test and CI context (optional)

- Optimization objective and priority among feedback, resource consumption, billed cost, reliability and maintenance; changes since earlier reviews:
- Critical regression risks, required suites, supported environments and accepted detection delay, with requirement/decision sources:
- Merge/deployment process, CI strategy and actual protection/ruleset evidence not available in the repository:
- Representative CI/test reports, first-attempt failures/retries, queue/setup durations and observation window:
- Feedback targets, available compute/billing evidence, account allowance scope and operator maintenance constraints:
- Runner ownership, shared-host workloads/port assignments, trust boundaries and verified recovery/fallback process:
- Effective CPU/memory constraints, observed worker counts and cache persistence/cleanup details unavailable from repository evidence:
- Available isolated test services and permitted local run/resource budgets (without credentials):

## Legal readiness context (for legal audits)

Prefill from evidence and ask only for material missing facts. Keep full contracts, credentials and production personal data outside this context file.

- Operator identity and establishment, target countries, review/launch date and intended document languages:
- Audience and business/consumer roles, age restrictions, paid/free/subscription model and relevant data-based monetization:
- Actual data purposes, retention, messaging and browser tracking, including services configured outside the repository:
- Suppliers and processing/transfer arrangements, with safe references to relevant agreed versions and evidence:
- Rights and licenses for code and content, and existing notices, terms, acceptance and consent records:
- Relevant specialist features or markets, known exclusions, operator statements and unresolved questions:
