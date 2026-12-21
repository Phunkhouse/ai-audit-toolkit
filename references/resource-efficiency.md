# Resource efficiency across request and background work

Use when metered services, scheduled work, polling, cache reuse or growing data can materially affect a project's budget, quotas or release requirements. Adapt to the actual stack: databases, API calls, functions, queues and object storage can all exhibit the same amplification. A small, fast operation can still keep a resource active or repeat often enough to exhaust an allowance. Do not require paid services, migration or another complete audit to apply this review.

## Route the review

- **Scalability/cost:** own the resource model, no-visitor baseline, overlapping active time, quota forecast and action triggers. In Planning, use proposed schedules and explicit assumptions. In Audit, use built/deployed evidence where available and reconcile prior forecasts. A pre-launch review of built code does not need fabricated production telemetry.
- **Performance:** trace query/call counts, transferred data, cache scope, invalidation, repeated work and the cost of proposed optimizations. A mechanism can be proven statically while its runtime magnitude remains unverified.
- **Production readiness:** apply the relevant pre-launch checks and establish monitoring, remaining headroom and limit behavior. Record assumptions and unverified deployment/account state. A blocker requires supported impact on an actual release requirement; missing telemetry alone is not an automatic blocker.
- **Correctness:** inspect cache/change-detection contracts, freshness, removals, withdrawals, time transitions, failures and user/tenant boundaries. Use only these relevant sections; do not force billing tables into a logic review. Pure excess work without a behavioral violation belongs in performance/scalability evidence, not a correctness bug.

Use the current audit's report and finding IDs. Cross-reference overlapping evidence/root causes rather than issuing independent findings for the same problem in several audits. Read-only inspection and a report do not authorize production queries, extension installation, statistics resets, deployment or account changes.

## Inventory every material producer

Trace producers from the actual command or entry point to resource work, not just critical user journeys. Include timers/crons and their time zones, workers, cleanup/retention, backups, health checks, retries, client polls, session/menu/count lookups, search, prefetch, crawlers, first-render pages, build-time reads and monitoring. Include production, staging/preview, standby and local/CI consumers when they share a metered resource or quota. Disabled features may still run maintenance/discovery queries; inspect what exits before reaching the service.

For each material producer record source location, intended behavior/deadline, environment, cadence or workload driver, query/API operations, cache boundary and quota/billing dimension. Distinguish source configuration from proof that a timer is enabled, a branch deployed or a provider setting active. Map shared account/project/endpoint scope. A configured cron is evidence of a potential mechanism, not measurement of live invocations.

Explicitly assess **no visitor traffic**, representative expected use and **cold-cache/invalidation/failure** behavior when relevant. In Planning these are bounded assumptions, not observed operation; do not invent a baseline or run a load test. A permanently active resource driven by background work can be a pre-launch risk independent of audience size.

Separate zero external requests from no human visitors: crawlers and monitoring can dominate off-hours demand. Reconcile visits, HTTP requests, function invocations and actual service calls over matching windows; their ratio alone does not identify bots or database work. Attribute relevant routes, first-render/cache behavior and automated demand using existing evidence or explicit assumptions. User-agent labels describe claimed traffic classes, not verified identity or an authorization boundary.

## Model active time and quota consumption

Verify current official service semantics and applicable account settings: what activates it, what counts as activity, the idle tail, minimum capacity, autoscaling, rounding, reset window and hard-stop versus paid-overage behavior. Do not embed a universal suspend interval or infer a free plan from a driver. Check idle transactions, health/pool checks, connection attempts and provider maintenance where relevant; ordinary idle connections are not universally proof that compute stays active.

Record the configured capacity minimum and maximum and, where available, the allocation history during builds, background passes and cache rebuilds. An estimated minimum is not account configuration or observed average capacity. Reconcile earlier forecasts when that assumption was wrong. Evaluate any proposed capacity cap against total capacity-time, duration, memory, failures and delivery requirements; do not prescribe the smallest fixed size merely because it saved resources in another workload.

For a fixed-capacity service with an applicable idle tail, a conditional approximation is:

```text
active intervals = union of [activation time, end of work + verified idle tail]
compute units over horizon = capacity × duration(active intervals in hours)
```

Merge intervals from all producers for the same endpoint before charging active time. Do not add overlapping timer tails independently, or assume changing one timer creates sleep while another still wakes the service. Evaluate actual schedules, duration, time-zone/DST behavior and existing active periods. Include long-lived activity and provider-originated work where supported; if capacity varies, integrate capacity over active time rather than applying one constant. Apply provider billing rules separately and label the model's limits. Query milliseconds and active compute hours are different dimensions.

### Count wakes from an existing read log

A wake is a read that arrives after the service has been idle for longer than its verified tail. Where a log or telemetry export already has read timestamps, sort the reads, start a new wake at each such gap, and report both the number of wakes and their merged active time. Then recount without one class of reads, such as a route, loader or job, to estimate what removing that class could save.

- Wakes overlap, so savings per class do not add up. Removing either of two overlapping classes may save almost nothing while removing both saves the whole interval. Recount each combination under consideration.
- Compare active time, not only the number of wakes: removing a read that joined two wakes can raise the count while active time falls.
- Fewer reads need not mean proportionally fewer wakes. Removing repeated reads inside an active period saves little compute time, while isolated reads spread over the day, such as first visits to rarely opened pages, can each pay for a full idle tail and cost the most.
- A log of one consumer shows only that consumer's wakes. Jobs, previews, monitoring and direct connections may keep the service awake at other times, so its total is not the service's active time, and removing its reads may save less than the recount suggests. Name the consumers the log leaves out, and any sampling or gaps.

Show inputs, equations, units, horizon, ranges, source dates and confidence. Where meaningful, estimate monthly impact or usage until the next reset, with remaining shared quota and justified reserve. Mark unknown traffic, enabled schedules, account settings or prices `Not verified`; do not substitute zero or turn a projection into measured savings. Keep no-visitor fixed work separate from traffic- and dataset-driven growth and avoid double counting them.

When usage evidence exists, choose a recent observation window that represents the relevant schedules and demand; a fixed seven-day window is not mandatory. Segment material configuration, release and workload changes rather than averaging away their effects. Identify feasible responses before exhaustion while preserving required behavior. An eligible paid option is conditional, not the required fallback: verify billing-period costs, allowance treatment and upgrade/reset rules instead of assuming prorating or renewed quota. Label forecasts and missing post-fix measurements explicitly.

### Compare like windows before and after a change

Compare complete days, and like weekdays with like weekdays. Do not use a part-day figure as a pace or trend: demand and scheduled work are uneven over the day, and provider counters can lag. Check the time zone of each daily boundary. Note releases and the cold caches that follow them, and label days on which a change was only partly rolled out instead of counting them as before or after. If too few comparable days exist, report the result as preliminary and name the date or window that would settle it.

A provider's monitoring chart can miss short active periods through sampling, averaging or display resolution. Before claiming that the service slept, check the chart against read logs, activation records or metered active time for the same window. A flat line alone is not proof of sleep.

## Trace amplification and transferred data

Follow the full chain from a trigger through invalidation, cache misses, loader calls and service work. Inspect broad refreshes after no-op jobs, repeated reads for multiple windows/locales, unbounded history scans, N+1 work, oversized `SELECT` projections, redundant account/session queries and repeated external calls. Flag a broad query only with evidence that its work is unnecessary or unbounded for the stated requirement.

Map downstream phases too: matching, index rebuilding, delete/reinsert synchronization, aggregate recomputation and summary logging may repeat after every job. Record relevant input dependencies and per-phase calls, reads/writes, duration and no-op frequency where available. A stable-input replay can expose unnecessary work, but explicit requests, partial-failure recovery and required repairs may still justify execution. Do not skip all phases on one coarse fingerprint without checking those contracts.

Establish actual cache scope: request, process/instance, deployment, region, browser or shared store. Verify framework, installed hosting adapter and configured handler behavior; an annotation or nominal TTL does not establish cross-instance reuse. Inspect cold instances, deployments, cache-key cardinality, expiry, tag fan-out and concurrent refreshes. Distinguish request-triggered revalidation from an actual periodic job. Do not multiply every TTL by every instance when no requests cause refreshes.

Two patterns in a read log suggest that a cache is not shared: an entry with a long lifetime is read from the source in almost every render, or the same item is rebuilt several times within its lifetime. First rule out expiry, invalidation, releases, eviction, failed cache writes and differences in the key, such as locale, parameters or build. Then confirm by reading the cache handler of the installed hosting adapter, at its installed version. The log pattern alone is a hypothesis.

Quantify material tags or equivalent invalidation groups: affected keys/items, invalidations per window, demand for those keys and actual miss/rebuild counts across cache instances. Invalidating many entries is not evidence that they all rebuild immediately. Consider per-item invalidation only where dependencies support it; shared visible data can still require a shared tag. Preserve removals, time-based freshness and required failure fallback rather than narrowing invalidation blindly.

Evaluate retries, timeout fallbacks and speculative/parallel requests that may duplicate still-running work. Client cancellation need not stop a remote query. Prefer bounded reuse, narrower invalidation, correct projections and deduplication where they meet requirements; shared cache infrastructure or stored responses are options to compare, not mandatory fixes. Include their own function/storage/request costs and failure/freshness behavior.

Separate query calls, rows returned/affected, rows scanned, logical payload size, on-wire bytes and provider-metered transfer. `pg_stat_statements.rows` is not a byte meter; statistics can include non-read statements. Large row counts help locate candidates but do not establish a share of billed network usage. Serialized fixtures or row-width estimates need explicit assumptions and protocol/encoding limits; correlate with provider counters over the same window where available. Include backups, exports, builds and other clients rather than assuming website traffic explains all transfer.

## Verify the correctness and cost of avoiding work

For cache keys, fingerprints or change tokens, map the dependencies of actual consumers: fields, joins, derived decisions, deletions, availability/freshness bands, time windows, owner withdrawals and relevant languages/roles/tenants. A narrower refresh is correct only within its documented contract and acceptable delay. Do not require immediate refresh for every invisible change, or silently replace a real freshness requirement with a longer TTL.

Check both directions: a required visible change must trigger refresh or be covered by a justified fallback; bookkeeping-only changes should not defeat intended reuse. Include passage of time without writes, failed/partial jobs, unknown fingerprints, concurrent writes and data snapshots. Review deterministic ordering, `NULL`, field/row boundaries and canonical serialization; ambiguous serialization can hide changes even when a hash function itself works correctly. A hash is not proof of complete dependency coverage. Preserve authorization and never share personalized data just to improve hit rate.

Inspect change distributions by source/adapter and field where evidence exists. Derived identifiers that shift with a moving window, or fields alternating between a value and `NULL`, can repeatedly report changes despite equivalent intended input. Compare replayed normalized snapshots and legitimate visible changes; fix unstable normalization or identity rules rather than excluding meaningful fields from the fingerprint. Keep raw values and personal identifiers out of change summaries, and include their collection cost.

Assess the optimization's own work: before/after fingerprint scans, change-log writes, sorting/aggregation, locks, stored-response fetches, retries and fallback refreshes. Compare avoided work with added work at realistic data size and frequency, including growth. Returning a small hash limits that query's result payload but does not prove that computing it or the overall workflow is cheaper. Distinguish confirmed incorrect output, a supported waste mechanism, accepted tradeoffs and unverified runtime magnitude.

## Compare caching options and review a shared cache

Compare options in order of effort, and stop at the first that meets the requirement:

1. **Longer lifetimes or narrower invalidation**, where the freshness contract allows. This adds no service, but does not make a per-instance cache shared.
2. **A shared cache**, when evidence shows that instances repeat each other's reads. It removes repeated reads, not the first read of each item after expiry or a release. Recount wakes without the repeated reads before projecting active-time savings; if isolated first reads dominate, the saving may be small.
3. **Warming entries in one batch** after a predictable expiry or release, so that many isolated first reads become one active period. This option comes from a proposal that was not built or tested in the project behind this guidance: present it as an experiment with a measured before and after, not as a proven fix.

For warming, check that:

- it uses the same loaders and cache keys as real requests, including locale and other variants;
- expired entries are really rebuilt: under stale-while-revalidate, a request may return the old value and refresh later, or not finish refreshing before the function ends;
- the batch fits function time, concurrency and connection limits, and a partial run can resume or fail safely;
- the extra reads, cache commands, storage and transfer for items nobody opens cost less than the wakes avoided;
- entries live long enough for the batch to replace later first reads, and it runs after the expiry or release it is meant to cover.

For a shared cache, existing or proposed, such as Redis behind a framework's cache-handler interface, check:

- **Region:** where the store runs relative to the functions, and the round trips added to each render.
- **First connection:** whether the timeout allows for a fresh instance's name lookup, TCP, TLS and authentication, not only a warm command. A limit chosen from warm calls can make every new instance miss the cache. Measure the two separately.
- **Failure and timeout:** what a failed read or write falls back to, whether repeated failures back off, how much load the fallback puts on the source, and whether anyone learns of it. A silent fallback looks like a working site with a cache that does nothing.
- **Invalidation:** whether it reaches every instance, including any local layer in front of the store, and whether a slow rebuild that began before an invalidation or concurrent write can store old data after it.
- **Releases:** whether each release empties the cache, for example through a build ID in the key, and how release frequency compares with entry lifetimes. If entries survive releases, check that old and new code can both read them.
- **Data:** only public data, unless isolation by user, tenant and role is proven in the keys and access rules. Check that previews and production do not share entries unintentionally.
- **Lifetimes:** the entry's lifetime in the framework, its expiry in the store, and the store's eviction policy. The store must neither drop entries much earlier than intended nor keep dead ones without limit.
- **Allowances:** commands, storage, bandwidth and connections at the expected workload, including tag lookups, writes and post-release refills, and what happens at each limit.
- **Missing configuration:** behavior when the connection variables are absent in local, build, preview or production environments. Falling back to a per-instance cache may be right, but it should be visible in production.

Reviewing these points means reading code, configuration and existing evidence. It does not authorize connecting to the store, flushing it, warming it or querying production.

## Pre-launch evidence and safe verification

Use code/configuration, existing tests, prior reports and available read-only telemetry exports first. Record audited and deployed revisions separately: merged code, worker deployment and web release may differ. An implemented fix is not proof of production savings. Do not open production connections or run SQL (including statistics inspection), enable extensions or reset counters as part of this workflow without separate explicit authorization. Read-only polling can itself activate metered resources.

Use a disposable copy with isolated services, fixtures/fake clocks and bounded run/time/concurrency/resource budgets for useful local checks. Verify side effects and credentials before commands; a copy does not isolate external dependencies. Do not perform paid or production experiments under a generic audit request. If isolation or evidence is unavailable, record the limitation and a concrete evidence request instead.

Relevant acceptance cases include:

- No-visitor schedules and no-op jobs perform only justified work, with the required reaction/cleanup deadlines preserved.
- Repeated unchanged input does not force unnecessary expensive reloads; a visible update, deletion or withdrawal still reaches every required consumer within its promised delay.
- Time-only expiry and boundary transitions behave correctly without a database write.
- Cold or separate instances, concurrent misses, retries and timeouts do not silently invalidate the work-count model or leak cross-user data.
- A larger representative dataset exposes fingerprint/loader growth without assuming hypothetical production latency.

Record actual commands, versions, data shape, cache state, event/call counts, result equivalence and interval boundaries. Label measurements, code-proven mechanisms and conditional estimates separately. Request/call counts from an isolated run can verify amplification, but do not establish real traffic, provider billing or production cache hit rate.

## Monitoring and action triggers

Specify metric, source, observation window/reset boundary, review cadence, owner if known and a practical action. Use provider usage and active-time trends plus application aggregates such as job/refresh counts, changed versus unchanged work, query/loader calls, payload samples, cache hit/miss/fallback counts and fingerprint duration. Preserve privacy: no raw credentials, account identifiers, personal query parameters or customer payloads in reports.

Check whether evidence connects a request or job phase to its loader/service work, rather than showing only function duration. Prefer low-cardinality route templates, loader names, key classes and aggregate call/cache counters with suitable sampling and retention. Do not require a raw log per read, full user agents or dynamic keys. When attribution is missing, recommend only the instrumentation needed to resolve uncertainty; it need not block fixes already proven by code or other evidence. Instrumentation remains proposed work, not permission to change production logging during the audit.

Record statistics reset/restart behavior and collection gaps; do not assume counters are lifetime totals or that every platform persists them through suspend. Avoid creating a frequent SQL health/statistics poll that defeats the desired idle periods. Prefer existing provider telemetry or collection during already-active windows where suitable. Propose instrumentation rather than installing it during the audit.

Useful trigger forms need project-specific thresholds and sources:

- Forecast consumption until reset plus a justified reserve exceeds remaining allowance; investigate the dominant producers before considering an upgrade.
- No-visitor active time, invalidations without visible change, transfer per successful operation or fallback frequency exceeds the modeled range over a defined window.
- A newly added timer, loader field, deployment/adapter, preview consumer or data-growth pattern invalidates the resource/cache contract; rerun the relevant checks before release.

Keep current fixes, projected impact and post-release verification separate. Prefer removing demonstrated waste while meeting correctness, security and delivery requirements. A budget conflict becomes release-blocking only when the requirement, conditions and impact are supported; do not prescribe a paid plan, migration or slower user-facing behavior merely to make a free allowance fit.

## Source starting points

Primary sources checked on 2026-11-13 illustrate semantics to verify, not a fixed provider ruleset. Retrieve the relevant versions, official limits and account evidence during each audit:

- [Neon compute lifecycle](https://neon.com/docs/introduction/compute-lifecycle): activation, inactivity/suspend behavior, idle transactions and session-state considerations. Apply verified account semantics rather than copying a timeout into every project.
- [Next.js cache handlers](https://nextjs.org/docs/app/api-reference/config/next-config-js/cacheHandlers): default process-local caching and configurable shared storage; verify the actual installed adapter and deployment behavior.
- [PostgreSQL 17 pg_stat_statements](https://www.postgresql.org/docs/17/pgstatstatements.html): call/row/execution counters and reset/persistence settings, not a provider network-byte bill. Use the actual database version.

Additional source checks on 2026-11-18: [Neon autoscaling](https://neon.com/docs/introduction/autoscaling) describes configured minimum/maximum capacity; [Next.js tag revalidation](https://nextjs.org/docs/app/api-reference/functions/revalidateTag) distinguishes invalidation from request-triggered rebuilding. Recheck installed versions and actual account/deployment behavior rather than treating these as universal settings.

Shared-cache source checks on 2026-12-21, as an example of one framework's contract: the [Next.js self-hosting guide](https://nextjs.org/docs/app/guides/self-hosting) describes the default cache as effectively short-lived and per-instance on ephemeral compute, and tag revalidation as limited to the instance that called it unless a handler coordinates it. The [cache handlers reference](https://nextjs.org/docs/app/api-reference/config/next-config-js/cacheHandlers) covers coordinating tags through shared storage and leaves error handling to the handler. [Tag revalidation](https://nextjs.org/docs/app/api-reference/functions/revalidateTag) can serve stale content while it rebuilds, which matters when checking a warm-up. A hosting adapter may replace these defaults, so read the installed one.
