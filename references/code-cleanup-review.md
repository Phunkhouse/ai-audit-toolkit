# Code cleanup review

Review the code in the context of supported releases and expected changes. For each candidate, document where it lives, what currently depends on it, what would become easier to maintain and how the project would verify the change. Include style issues only when an established project standard or concrete maintenance impact makes them actionable.

## Establish reachability before recommending removal

- Start from entry points and manifests. Follow routes, commands, package exports, workspace consumers, job definitions, migrations, generators, CI and deployment configuration. Search string-based references, framework discovery, plugin registration, reflection, glob imports, side-effect imports and files consumed by external tools.
- Check supported flags, platforms, locales and build modes. A path may be dormant under one configuration and required under another. Check published APIs and external consumers before recommending removal or a deprecation path. Keep migration history, generated artifacts and compatibility code governed by their actual lifecycle. Their absence from normal calls provides limited evidence.
- Record the scope and limits of any analyzer, including scanned entry points and ignored files. Zero matches or missing test coverage may leave reachability unresolved. Name the exact evidence that would establish it, such as deployment settings or an owner-confirmed consumer inventory. For verified candidates, propose removal in small batches with relevant build, startup, route or consumer checks.

## Compare duplication and comments against intent

Trace all relevant copies of a candidate rule or pattern. Look for inconsistent fixes, diverging edge cases or documented changes that must be repeated. Consolidate only when there is a stable shared contract and a suitable owner. Compare a small shared helper or existing primitive with continuing to keep the implementations local. Account for independently changing modules, test readability and the cost of adding indirection.

Check comments and TODOs against the current code, tests and decisions. Preserve rationale, external constraints, accessibility notes, workarounds, invariants, generated-file markers, tool directives and required notices. Flag stale explanations, redundant narration and completed TODOs with evidence. If a comment is the only record of an important constraint, retain it or propose documenting the constraint where maintainers will find it.

## Prefer clearer supported language features

Use the project's toolchain, runtime and deploy/build targets to assess language features. For JavaScript and TypeScript, candidates include block-scoped bindings where scope and initialization remain safe, or simplification of explicit nullish handling where `?.` or `??` express the existing contract. Check falsy values, default evaluation, short-circuit behavior, evaluation order, binding and mutation as relevant. For example, changing `||` to `??` changes how `0`, `false` and empty strings are handled. Recommend a modernization when the code becomes easier to follow and the relevant behavior can be verified. Apply the same principle to other languages using their supported idioms.

## Identify UI patterns worth sharing

Inspect the existing components, theme and token definitions. Compare concrete instances such as tables, focusable scroll regions, form fields or spacing values. Identify what should change together, where the current implementations drift and which variants have their own requirements. For a table, the frame, cell styling and scroll affordance may be shared while sorting, data and mobile layouts remain owned by each view.

Choose the smallest fit: adopt an existing primitive, share a semantic token, extract a focused component or keep the current local pattern. A repeated literal is evidence of a token candidate only when its uses express the same design intent. A shared component needs a stable role and a manageable set of variants. Estimate adoption cost and coupling. Specify representative verification for semantics, keyboard/focus behavior, responsive states, theming and visual parity or intentional visual changes. Record deferred candidates with the evidence that would justify revisiting them. Propose a broader design system only when the maintenance problem extends beyond individual patterns and there is a realistic owner and adoption path.

## Optional Subfloor coordination

[Subfloor](https://github.com/Phunkhouse/subfloor) is a native-first, accessible component kit for React, Astro and plain HTML (`@subfloor/core` with `@subfloor/react` or `@subfloor/astro`). When it applies, it is the preferred option for a shared UI candidate it covers. Its kit already carries keyboard, focus, scroll-lock, touch and no-JavaScript behavior that a local extraction would have to rebuild and test. Missing access to Subfloor does not block this audit, and nothing here requires a project to adopt it.

Read the component list and usage rules from the version you assess, never from memory or an earlier report: `node_modules/@subfloor/core/consumer-rules.md` when it is installed (from `0.3.1`), otherwise the [documentation](https://phunkhouse.github.io/subfloor/) and the [consumer rules](https://github.com/Phunkhouse/subfloor/blob/main/packages/core/consumer-rules.md) at a recorded revision. Record that version or revision and the applicability decision for each candidate.

Decide by the project's current state:

- **Already uses Subfloor.** Its installed consumer rules are the project's standard. A hand-rolled equivalent of a component it covers, or a rule violation with a concrete effect, is a finding. Examples include an unlayered global reset or unscoped `button`/`input`/`a` rules that restyle kit parts, `disabled` instead of `busy` on a running action, `onChange` where the rules require `onValueChange`, and an own scroll lock, focus trap or `inert` handling. Route kit defects and missing features to Subfloor instead of recommending a local patch. Flag an ejected component without a recorded reason, because it no longer receives fixes.
- **No component kit.** Prefer Subfloor for a covered candidate when the applicability checks below pass. Still compare it with keeping the pattern local, and estimate adoption cost, including base styles, tokens and existing tests.
- **Another kit (for example Radix, MUI or shadcn/ui).** Assess the existing kit first. Mention Subfloor only where the current kit fails a concrete requirement, such as a documented accessibility, no-JavaScript or bundle constraint. Do not recommend a migration for preference alone.

Applicability checks, each verified from project evidence:

- The rendering layer is React 19 (including Next.js), Astro, or plain HTML with script.
- The project's supported browsers fall within Subfloor's stated support for the assessed version.
- The candidate is a component type the assessed version covers. Patterns it does not cover, such as data tables, follow the general guidance above.
- The project accepts pre-1.0 upgrade terms where applicable: a new minor version can contain breaking changes.

When a check fails or cannot be verified, record which one and fall back to the general guidance; use `Not verified` when missing evidence blocks the decision. Do not install packages, eject components or alter Subfloor during an audit.
