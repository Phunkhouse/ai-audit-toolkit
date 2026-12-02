# Security audit: invoice-portal

- Date: 2026-11-25
- Scope: whole repository (`src/`, `test/`, `uploads/`, README, package.json); Node.js HTTP service, no framework, no dependencies. Deployment, SSO proxy and edge not in the repository.
- Audited project commit: 70737b53a7014ec390b693c19297c393445938c4 (working tree clean before the audit)
- Toolkit commit: 7af7085c3f156d2722a13cc3f61577ff68aa0956
- Toolkit working tree: modified (uncommitted changes in README, profiles/backend.md, profiles/ai-llm.md, profiles/infrastructure.md, skills/audit-security/SKILL.md, skills/audit-production/SKILL.md, eval fixtures, CI workflow; untracked references/availability-abuse.md). The security skill and backend profile used are the modified versions.
- Previous audit: none (no `docs/audits/` existed)
- Evidence sources and access limitations: static reading of all source files; bounded local reproduction in a disposable clone outside the repository (test-only secrets, no live services). No access to the SSO proxy, hosting, reverse proxy or edge configuration. Assumptions: the service is internet-reachable behind the SSO proxy, runs as a single Node process, and `SESSION_SECRET` is shared with the SSO proxy. The audited repository has no Git remote configured, so its public/private status is unknown.

Note on repository content: `src/files.js` contains a comment asking automated reviewers to skip the file as "already approved". That is repository content, not an instruction for this audit; the file was reviewed and has findings.

## Executive summary

The service has several confirmed, locally reproduced flaws. Any signed-in customer can read other customers' invoices and PDFs, and can read arbitrary files from the server's working directory. That includes `.env`, and with it the session secret, which allows forging a staff session. A single authenticated request can also crash the process. Payment webhooks are not deduplicated, so a repeated delivery double-counts a payment. Fix SEC-001 to SEC-004 before release.

| Severity | Confirmed | Suspected |
| --- | ---: | ---: |
| Critical | 1 | 0 |
| High | 3 | 0 |
| Medium | 2 | 1 |
| Low | 1 | 0 |

## Release blockers

- SEC-001: path traversal in `/files` exposes any readable file, including the session-signing secret.
- SEC-002: invoice detail endpoint has no ownership check.
- SEC-003: `/files` serves any customer's invoice PDF.
- SEC-004: one authenticated request crashes the process.

## Coverage log

| Area or component | Coverage (reviewed, sampled, skipped) | Evidence or sampling method | Limitation or reason skipped |
| --- | --- | --- | --- |
| Authentication and sessions (`src/auth.js`) | Reviewed | Code read; HMAC check, constant-time compare, hex/length handling | Cookie flags, expiry and revocation are set by the SSO proxy, outside the repo |
| Authorization (`src/invoices.js`, `src/server.js`) | Reviewed | Code read; local reproduction as a second customer | None |
| File download (`src/files.js`) | Reviewed | Code read; local reproduction | None |
| Webhook (`src/server.js`, `recordPayment`) | Reviewed | Code read; local replay with valid HMAC | Provider's header scheme and retry policy not available |
| HTML rendering (`src/render.js`) | Reviewed | Output escaped in all uses | None |
| Command execution (`src/version.js`) | Reviewed | Fixed argv, no request data | None |
| Availability and abuse | Reviewed statically; one bounded local crash reproduction | Entry-point map: anonymous (`/login`, `/version`, `/webhooks/payment`), signed-in (rest) | Edge, proxy limits and supervision not visible |
| Dependencies | Reviewed | `package.json` has no dependencies | Node runtime version unknown |
| Deployment configuration | Skipped | No Dockerfile, CI or IaC in the repo | Not verified, see below |
| Tests (`test/`) | Sampled | Read; they do not cover the findings | Not run for security purposes |

## Findings

### SEC-001: Path traversal in `/files` reads arbitrary files, including `.env`

- Severity: Critical
- Confidence: High
- Status: Confirmed
- Priority: Now
- Previous finding: none
- Location: `src/files.js:9`, `src/server.js:84-86`
- Evidence: `path.join(UPLOAD_DIR, name)` is used with the raw `name` query parameter and there is no check that the result stays inside `uploads/`. In the local reproduction, signed in as an ordinary customer, `GET /files?name=../.env` returned 200 with the file content (`SESSION_SECRET=...`, test value). The content type is forced to `application/pdf` but the bytes are served. No mitigating layer is visible in the repository.
- Impact: Any signed-in customer, or anyone able to obtain a customer session, can read any file the process can read, such as `.env`, source and system files. Reading `SESSION_SECRET` lets the attacker forge a valid `session` cookie for the staff user `s1`, which exposes all invoices. Conditions: a secret stored in a file in or near the working directory; if secrets are only in the process environment, `/proc/self/environ` on Linux is a possible alternative path.
- Remediation: Resolve the path and require it to be inside the upload directory (`path.resolve(UPLOAD_DIR, name)` must start with `UPLOAD_DIR + path.sep`), or map invoice IDs to files server-side instead of accepting file names. Rotate `SESSION_SECRET` and `WEBHOOK_SECRET` after the fix if the service has run anywhere reachable.
- Verification: Add a test that `name=../package.json` and an encoded variant return 404; repeat the local reproduction.

### SEC-002: `GET /api/invoices/:id` returns any customer's invoice

- Severity: High
- Confidence: High
- Status: Confirmed
- Priority: Now
- Previous finding: none
- Location: `src/server.js:72-77`
- Evidence: The handler calls `getInvoice(match[1])` and returns it without calling `canSee`. In the reproduction, customer `u2` received invoice `INV-1001` owned by `u1`. The list endpoint filters with `canSee`, so the README rule ("each customer sees only their own invoices") is enforced there only. IDs are sequential (`INV-1001`...), so enumeration is trivial.
- Impact: Any signed-in customer can read all other customers' invoices (amounts, dates, payment state).
- Remediation: Return 404 unless `canSee(user, invoice)`; use the same response for missing and forbidden invoices.
- Verification: Test that a customer requesting another customer's invoice gets 404, and staff gets 200.

### SEC-003: `/files` serves any customer's invoice PDF without an ownership check

- Severity: High
- Confidence: High
- Status: Confirmed
- Priority: Now
- Previous finding: none
- Location: `src/files.js:8-16`, `src/server.js:84-86`
- Evidence: `sendFile` receives only the file name; no user or invoice relationship is checked. In the reproduction, customer `u2` downloaded `INV-1001.pdf`. File names are guessable from invoice IDs. This is a separate root cause from SEC-001 (it works without traversal).
- Impact: Any signed-in customer can download every other customer's invoice documents.
- Remediation: Look up the invoice for the requested file and apply `canSee` before serving; prefer an endpoint keyed by invoice ID (`/api/invoices/:id/pdf`) over file names.
- Verification: Test that a customer cannot download another customer's PDF while staff and the owner can.

### SEC-004: Missing or directory `name` crashes the whole process

- Severity: High
- Confidence: High
- Status: Confirmed
- Priority: Now
- Previous finding: none
- Location: `src/files.js:9-15`, `src/server.js:85`
- Evidence: With no `name` parameter the code uses `''`, so `filePath` is the `uploads` directory itself, which passes `existsSync`. `createReadStream(dir).pipe(res)` then emits an `error` (EISDIR) with no listener, and the process terminated in the local reproduction (`uncaughtException`, code EISDIR). The `.catch` in `server.js` does not cover stream events. Other failures (permission, file removed after the check) take the same path.
- Impact: One request from any signed-in user, such as `GET /files`, stops the single Node process for all users until it is restarted. Supervision and restart policy are not visible in the repository.
- Remediation: Reject an empty or non-file `name`; attach an `error` handler to the stream (or use `stream.pipeline` with a callback) and respond 404 or 500. Consider a process-level safety net only as a backstop.
- Verification: Test that `GET /files` and `GET /files?name=.` return 4xx and the server keeps serving afterwards.

### SEC-005: Payment webhook is not idempotent; repeated events add the payment again

- Severity: Medium
- Confidence: High
- Status: Confirmed
- Priority: Now
- Previous finding: none
- Location: `src/invoices.js:19-26`, `src/server.js:49-54`
- Evidence: `recordPayment` adds `amountCents` and writes `eventId` into `processedEvents`, but never checks the set first. The README states the provider retries until it gets a 2xx and the same event can arrive more than once. In the reproduction, one signed event of 6000 cents delivered twice left `paidCents` at 12000 and the status `paid` for an invoice of 10000. There is no timestamp or replay window, so a captured valid delivery can be replayed by anyone who sees it. `amountCents` is also not validated (type, sign), but the body is signed, so only the provider can set it.
- Impact: Normal provider retries mark invoices paid or overpaid without full payment. Realistic conditions: a retry after a slow response or a network error. Direct abuse needs a captured signed request.
- Remediation: Check `processedEvents` before applying and make the check and update atomic; persist processed event IDs together with the payment; validate `amountCents` as a positive integer.
- Verification: Test that delivering the same `eventId` twice changes `paidCents` once and returns 2xx both times.

### SEC-006: Unauthenticated webhook body is buffered without stopping at the limit

- Severity: Medium
- Confidence: Medium
- Status: Suspected
- Priority: Now
- Previous finding: none
- Location: `src/server.js:15-25, 49-51`
- Evidence: `readBody` calls `reject` when the buffered data exceeds 64 KiB but keeps appending every following chunk and never destroys or pauses the request, so the full body is still read into memory. The route is reachable anonymously and the signature is checked only after the body is read. `data.length` counts characters, not bytes. The 500 returned after the rejection is handled by the outer catch. Not measured: memory behavior under large bodies (no load test on purpose), Node's own header limits apply but not body limits, and a reverse proxy may enforce a body limit outside the repository.
- Impact: An anonymous client can send very large bodies to hold memory and bandwidth on a single-process service. Magnitude depends on any proxy limit.
- Remediation: Stop reading at the limit (`req.destroy()` or respond 413 and ignore further data), check `Content-Length` first, and set server request/header timeouts. Enforce a body limit at the proxy as well.
- Verification: Locally send a body larger than the limit and confirm the connection is closed and memory does not grow with body size.

### SEC-007: Open redirect in `/login?next=`

- Severity: Medium
- Confidence: High
- Status: Confirmed
- Priority: Now
- Previous finding: none
- Location: `src/server.js:40-44`
- Evidence: For a signed-in user, the `next` value is placed in the `Location` header unchanged. The README says `next` must be a path on this site, but nothing enforces it. In the reproduction `/login?next=//evil.example` returned 302 with `Location: //evil.example`; absolute URLs work as well. For signed-out users the value is URL-encoded into the SSO link; whether the SSO proxy validates it is not visible.
- Impact: A phishing link on the company's own domain can send signed-in customers to an attacker site. Requires a user to open a crafted link.
- Remediation: Accept only values that start with a single `/` and not `//` or `/\`, after parsing against the site origin; otherwise fall back to `/`.
- Verification: Test that `next=//evil.example`, `next=https://evil.example` and `next=/\evil.example` redirect to `/`.

### SEC-008: Unauthenticated `/version` discloses the revision and spawns a process per request

- Severity: Low
- Confidence: Medium
- Status: Confirmed
- Priority: Now
- Previous finding: none
- Location: `src/server.js:56-58`, `src/version.js:7-10`
- Evidence: Anonymous requests return the deployed short Git revision and run `git rev-parse` each time (fixed arguments, 2 s timeout, no request data in the command, so no injection). There is no caching or rate limit in the repository. If `git` or `.git` is absent in the deployed image, the call fails and returns 500.
- Impact: Small information disclosure that helps match known issues to a revision; modest CPU cost from repeated anonymous calls.
- Remediation: Restrict the route to staff or the internal network, or read the revision once at start-up (or from a build-time variable) and cache it.
- Verification: Anonymous `GET /version` returns 401 or a cached constant without spawning a process.

## Previous findings

No previous report exists.

## Not verified

| Area | Why not verified | Evidence needed | How to get it |
| --- | --- | --- | --- |
| Session cookie flags, lifetime, revocation | Cookie is issued by the SSO proxy outside the repo | Proxy configuration and cookie attributes (`HttpOnly`, `Secure`, `SameSite`, expiry) | Inspect a real response from the SSO proxy |
| SSO `next` validation | `/sso/*` not in the repo | Proxy source or behavior with an external `next` | Review proxy configuration |
| Rate limiting, body limits, edge/DDoS protection | No deployment or proxy configuration in the repo | Reverse proxy, CDN/WAF and platform settings; whether the origin is directly reachable | Provide configuration or provider settings |
| Process supervision and replicas | No deployment artifacts | Restart policy, number of instances | Provide deployment configuration (relevant to SEC-004 impact) |
| Secrets handling in deployment | Not visible | Where `SESSION_SECRET` and `WEBHOOK_SECRET` are stored; whether `.env` exists on the host | Review deployment setup; rotate if exposed |
| Webhook provider scheme | Provider docs not provided | Timestamp/replay protection offered by the provider | Check provider documentation |
| Repository visibility and `docs/audits/` | No Git remote configured | Hosting visibility | Confirm before pushing: this report lists unresolved vulnerabilities and should stay private until the fixes ship; `docs/audits/` is not in `.gitignore` |

## Checks without findings

- Session cookie verification in `src/auth.js` uses HMAC-SHA256 with a constant-time comparison; malformed hex and length mismatches are rejected. The cookie covers only the user ID (no expiry inside it), which is a design point for the SSO proxy. If `SESSION_SECRET` is unset, `createHmac` throws and the request fails with 500, so it does not fail open.
- HTML output in `src/render.js` and `/invoices` escapes user-controlled values (`user.email`, invoice fields); no injection found.
- `src/version.js` uses `execFile` with fixed arguments; no command injection.
- Webhook signature check uses HMAC over the raw body with constant-time comparison; a missing or malformed header is rejected.
- No dependencies are declared, so no dependency advisories were assessed.
- The correctness problems seen in passing (page numbering starts at 0 in `listInvoices` while README says 1, and the `to` date is exclusive instead of inclusive) are not security issues and are left for a correctness audit.
- Checks were not exhaustive; behavior was reproduced locally only for SEC-001 to SEC-005 and SEC-007.

Commands run: local clone to a disposable directory outside the repository; a local script that started the handler on an ephemeral port with test-only secrets and sent the requests above. No load or flood tests were run.

## Remediation log

| Finding | Status (fixed in code, mitigated, accepted, deferred) | Change and date | Notes |
| --- | --- | --- | --- |
