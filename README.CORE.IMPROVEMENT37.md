<!-- recur-trace-v1
defines: main.improvement.37
defines: main.improvement.37.status
defines: main.improvement.37.stats
defines: main.improvement.37.trace_inventory
defines: main.improvement.37.start
defines: main.improvement.37.validation
defines: main.improvement.37.status_warp
consumer: main.improvement.29
consumer: main.improvement.34.discovery
consumer: main.improvement.35.brownfield_onboarding
consumer: main.improvement.35.eventness_history
consumer: main.improvement.36.experience_packet
-->
# Project orientation with bare Recur commands.

**Core Improvement 37 · Design proposal · 2026-12-06**

A newcomer can type `recur tree` before knowing a project's vocabulary. Apply that pattern to four questions. **Build `recur status` first.** A path to a current work record can be useful immediately, even in a checkout with no capsules, declared trace IDs, or Warps.

| Question | Proposed first command | What the user takes away |
| --- | --- | --- |
| What needs attention? | `recur status` | A subject, its recorded markers, and a file to read |
| What is this project made of? | `recur stats` | The major directories and file types, with counts |
| Which topics can I follow? | `recur trace-id` | A declared ID family, an example ID, and its evidence path |
| What should I open first? | `recur start` | An entry point the author named, with its source |

## What ships and what this adds

The installed Recur 0.2.8 used for this review supports bare `tree`. `stats` and `trace-id` require a pattern. `recur warp status LANE` assesses a selected lane. `recur reveal` lists capsules, and `recur-reveal next ID` prepares local guidance for a selected agent or persona. Top-level `status`, `start`, and the two patternless inventories below are proposals.

- **29** gives the companion responsibility for opinionated next-step packets. A project entry point can be useful before the user chooses a role. [Improvement 29](README.CORE.IMPROVEMENT29.md)
- **34** provides path discovery, scoped relationships and explicit declarations. The bare inventory should feed those existing commands and use the same declaration reader. [Improvement 34](README.CORE.IMPROVEMENT34.md) · [Trace-ID command](docs/main.command.trace-id.readme.md)
- **35** covers brownfield orientation and Eventness history. Multiple current markers and historical complete markers can coexist. Keep counts and provenance available for inspection. [Improvement 35](README.CORE.IMPROVEMENT35.md)
- **36** proposes experience packets that explain what a team has tried. These four views locate artifacts a packet can cite. [Improvement 36](README.CORE.IMPROVEMENT36.md)

## A first visit to HOA Authority

On December 6, from `C:/src/hoa`, I ran exactly `recur tree`. It reported **16,268 valid files and 7,888 prefix rows** with complete scan coverage under its own policy. The `pose` prefix had 2,278 files and `main` had 537. Those counts describe filenames. The root README answers a different question by actually labeling a link “Watch the pilot.”

I checked the README targets for the pilot movie and series pitch (line 5), the editable v10 master (line 21), and the production status record (line 55). All four existed. The production record also names a v26 review movie. Preserve the author's labels so a user can distinguish the linked pilot, an editable snapshot and a subsequent review cut.

HOA configures `status/` with the dot separator and explicit `.current.md`, `.todo.md`, and `.complete.md` suffixes. A separate recursive filename tally there found **147 Markdown records**: 61 ended in `current`, 64 in `complete`, 19 in `future-plan`, and 3 in `recurring`. The last two are observed endings. The seven current `main.sound` records include an Adobe Foley note whose text says two music selections are candidates for audition. That sentence gives a human something to investigate; the marker alone cannot establish whether a later cut settled the question.

**Illustrative PowerShell session with the proposed commands.** The status rows below are an excerpt; the paths and counts were verified. The media-opening command is a user action.

```powershell
PS C:\src\hoa> recur start
README.md:5   Watch the pilot   outputs/HOA-Authority-Third-Notice.mp4
README.md:5   Series pitch      outputs/HOA-Authority-Series-Pitch.pdf
PS C:\src\hoa> Invoke-Item -LiteralPath 'outputs/HOA-Authority-Third-Notice.mp4'

PS C:\src\hoa> recur status
status/   147 Markdown records   12 subjects
main.scene   current 28   complete 29   observed future-plan 18   observed recurring 2
             status/main.scene.after-food.comedy-motion.o150000.current.md
main.cut     current 14   complete 15
             status/main.cut.comedy.bedroom-review.current.md
main.sound   current 7    complete 3
             status/main.sound.adobe-music.current.md
PS C:\src\hoa> Get-Content -LiteralPath 'status/main.sound.adobe-music.current.md'
```

Typing `recur status main.sound` would show the first six of ten matching record paths, starting with current records. `recur status main.sound --all` would list all ten. An existing deeper query already works from HOA: `recur trace-id main.sound.adobe_music_v16 --scope 'main.sound.**' --declared -d status` found a definition in the Adobe note and a consumer in the HOA Authority sound record.

## Common query contract

All four proposals are read-only and work before `recur init`. Use the invocation directory as the default boundary. `-d DIR` selects an explicit boundary. Resolve applicable configuration using existing lookup rules. Intersect discovered roots with the boundary and never widen an explicit `-d`. Skip links during traversal, prune generated and private directories under the existing safe discovery policy, and report applied exclusions. Keep the core order reproducible. A companion may present a preferred cut, rank subjects for a role, or schedule action.

Show up to **six result rows per view** by default, plus scope, units, a representative path or next command, and an omission line. `--all` expands presentation within the same scan budget. When six out of twelve observed groups are shown, report six more and how to see them. If scanning stopped early, say “at least” and identify the limit, omitted scope or unreadable input. The unvisited population has unknown size. An empty partial inventory must say so.

Proposed JSON uses separate versioned schemas (`recur-status-overview-v1`, `recur-stats-overview-v1`, `recur-trace-id-inventory-v1`, `recur-start-v1`). Each returns scope, units, ordered rows, presentation counts, scan coverage and diagnostics. Return root-relative paths with forward slashes and drill-down arguments as an array for safe invocation. Keep machine data separate from shell quoting. Use ordinal, case-sensitive ties on normalized paths or authored IDs. Exclude volatile timing from default output. A valid partial result exits successfully with explicit coverage; invalid input or configuration exits nonzero with a diagnostic.

For the new metadata views, propose a default 50,000-entry budget, adjustable with `--max-entries`. Count visited directory entries, including nonmatches. Prune excluded subtrees before descent. Use deterministic traversal even under budget pressure. For example, if collecting siblings would exceed the budget before sorting is possible, mark that directory incomplete and omit its unfinished sibling group. Configuration and optional README/header reads have separate limits below. Reuse existing traversal and policy traits wherever their scopes agree.

## 1. Status — recorded attention

**Scope and cost.** Prefer the configured status lane under the selected root. If none is configured, use a `status/` directory when present, otherwise scan the selected root for recognized record suffixes. An explicit scope disjoint from a configured lane is scanned locally for recognized suffixes; report the effective root. A configured lane that is missing gets a diagnostic. Read directory entries and effective configuration. The first view requires **zero artifact-body reads**, including Warp evidence, binaries and Markdown bodies.

**Unit.** Count each eligible regular record path once. Revisions and separate source/status records retain separate identities. Select records using the effective lane separator and the longest matching terminal suffix. Take explicit `[status]` suffixes first, then effective `[warp.suffixes]` groups for remaining matches. Use the shipped/default current, todo and complete conventions without configuration. An ambiguous equal-priority classification is counted once under an ambiguous label and diagnosed. Report the literal marker, classification and policy source. Inside a designated status directory, show otherwise unmapped terminal segments of hierarchical Markdown record names as **observed endings**. Outside it, include only recognized endings. Ordinary README files and asset extensions do not become lifecycle markers. [Project config](src/project_config.rs) · [Effective Warp policy](src/warp_policy.rs)

**Grouping and navigation.** Remove the extension and matched marker, then group by the first two remaining segments, or the sole segment for a shorter subject. Keep all deeper segments and order tokens on the original path. For the summary, order subjects by number of active/todo/blocked records descending, then total records descending, then subject. Within each subject choose the ordinal-first path from that attention set, falling back to the ordinal-first member. This ordering expresses counts; severity belongs to companion policy. A subject argument matches whole leading segments and lists member paths, attention set first, with the same display limit. Include the originating `-d` in follow-up commands when needed.

**Evidence labels.** A filename contributes a `recorded_marker`. In JSON, keep `subject_segments`, `record_count`, per-marker counts and policy sources, `sample_path`, `evidence_kind`, and `next_argv` on each subject row. The sum of the marker counts must equal that row's `record_count`. A board review has a decision, reason and receipt. A checked Warp gate has an explicit gate and a live evidence assessment. A status row counting ten `complete` filenames claims exactly ten matching records. When an explicit link is available, direct the reader to the receipt or `recur warp show WARP` for the separate assessment. Design v1 so its filename scan cannot emit a `checked` claim.

## 2. Stats — project composition

Bare `recur stats` reports regular file paths by first directory under the selected boundary, including a `./` bucket, and independently by final extension. Normalize extension case, give extensionless files their own bucket, and count each path once per dimension. Use one metadata traversal with zero file-body reads. For three files `README.md`, `docs/a.MD`, and `docs/LICENSE`, return folder counts `docs=2`, `./=1` and type counts `md=2`, `extensionless=1`. This stays useful for footage, PDFs and source trees alike. Divide the six default rows into three per dimension, each ordered by count descending then key. Report hidden buckets per dimension. A folder row gives a query such as `recur stats -d scenes` to repeat the same view inside it. Preserve the formatter, line counts, stdin and exit behavior of existing calls with a pattern, including `recur stats '**'`.

## 3. Trace-ID — declared families

Bare `recur trace-id` inventories accepted role declarations in the existing strict first-line Markdown header format. Use the current declared-mode scope, exclusions, byte/entry limits and diagnostics. A bounded header reader may stop at the terminator. Report oversized, malformed, unreadable or unvisited input and how it affected coverage. Use lightweight declaration parsing; the inventory has no need to hash referenced artifacts or verify revision pins.

Group an authored ID by its first two dot-separated segments. Define `files` as the number of distinct paths with any accepted role in that family, including consumers. Repeated roles or IDs in one file count once toward that family's files. Also report distinct IDs. A file may appear in several families, so their file counts need not add to the project total. Sort families by file count descending, then family. Pick the ordinal-first defined ID if available, otherwise the ordinal-first declared ID, and return a representative declaration path and line. For example, a `main.sound` family row can expose the ID `main.sound.adobe_music_v16` and the header location in `status/main.sound.adobe-music.current.md`. A suggested `recur trace-id EXAMPLE --scope '**' --declared` reaches the sites for that exact example. Keep bare inventory, patterned path discovery, scoped context, and declaration inspection independently testable.

## 4. Start — authored entry points

Recommend `recur start` as a small core view because a visitor can ask “what can I open here?” before choosing a capsule, role or persona. From the selected directory, read the root README and extract labeled, local Markdown links in author order. Return label, target, source path and one-based line. Retain distinct labels for the same target; collapse exact repeated label/target pairs at their first occurrence. A hypothetical row from HOA is `Editable screenplay → docs/main.story.third-notice.pilot.fountain`. Prefer the existing core Reveal inventory when the question is which capsules exist. Use the companion for personalized next steps.

For v1, consider only regular files in the selected root whose names match `README.md` or `README` case-insensitively. Prefer exact `README.md`, then a case variant, then bare `README`, with ordinal ties. Cap reading at 64 KiB, ignore fenced examples, and check each candidate local target inside the boundary. Keep broken links as labeled diagnostics. For plain prose pointers such as HOA's editable v10 master, offer the README itself; the author can make the pointer directly discoverable by using a Markdown link. A README with no links yields one source-backed README row. A project with no README yields an empty entry-point view with `recur tree` as a next query. No recursive hunt for a likely “latest” file is needed. Opening the exact displayed path is the user's drill-down.

## Testability and acceptance

Counting, routing, deduplication and provenance have exact oracles. One-screen usefulness needs a separate human check. Fix the fixture contents and expected paths before implementation. The following are proposed tests, with illustrative filenames.

| Fixture or check | Pass condition |
| --- | --- |
| **Unconfigured status** | Under `status/`, create `main.sound.a.current.md`, `main.sound.b.current.md`, `main.sound.c.complete.md`, `main.art.x.todo.md`, and `README.md`. Expect four records, two subjects, sound 2 current/1 complete, representative `status/main.sound.a.current.md`. A focused sound query returns exactly three existing paths. Repeat with records at the project root and no status directory. |
| **Vocabulary and scope** | Set the lane separator to `_`, current suffix to `_open.md`, and todo suffix to `_needs_open.md`. For `main_sound_a_open.md` and `main_sound_b_needs_open.md`, expect one current and one todo in `main_sound`; the longer suffix wins. Test a literal unmapped `recurring` ending, conflicting mappings, a short subject and a same-named sibling lane. Assert literal marker, policy source, segment boundary, and zero sibling paths under explicit `-d`. |
| **Noise, omissions and partial coverage** | Add 2,000 files beneath an excluded generated directory. Assert identical counted rows, zero opens in that subtree, and zero content opens for status/stats. Generate eight eligible groups; default shows six and omits two, `--all` shows eight. Force a small entry or byte limit and inject a read failure; assert partial coverage and a stable diagnostic even with zero matches. |
| **Stats and trace inventory** | In a tiny tree with mixed-case extensions and one extensionless file, both stats dimensions must reconcile to total files. Two Markdown files declaring three IDs from one family must report two files and three IDs even with a repeated role. A prose-only match contributes zero. Check the example ID/path/line and execute the returned argument array. |
| **Entry points** | Exercise README only, no README, fenced links, a path with spaces, duplicate labels, alternate labels, missing targets, an external URL, and a path escaping the scope. Check author order, exact source lines, bounded reads and which paths can actually be opened. |
| **Compatibility and purity** | Compare existing `tree`, patterned `stats`, patterned/scoped `trace-id`, `reveal` and `warp status` against pinned behavior on their current fixtures. Preserve JSON schemas, stdout/stderr and exits; normalize only temporary absolute path prefixes and platform newlines in cross-platform snapshots. Compare before/after filesystem inventories and byte hashes. Under identical arguments, reversing file creation order must produce byte-identical output for each new view. |

Use Rust unit tests for segmentation, counters, stable ordering and a walker/reader with observable entry and byte counts. Use Julia subprocess tests against the public CLI for parsing, text and JSON, scopes, real paths, exit codes and absence of writes. Use a deterministic injected failure for portable error coverage; permissions and wall-clock thresholds make poor cross-platform pass conditions here. Core fixtures live with Recur. HOA is an optional, read-only usability exercise. Any future HOA demo suite runs only when explicitly selected.

**Newcomer check.** Record two tasks separately: open the pilot, and find the evidence behind one current sound item. Give the participant only the bare command for each task. Record their next command, the file reached, and what they think the row proves. Pass each task when one further command reaches the intended artifact and the participant identifies its basis (README link or filename marker). A CLI test can prove the path resolves; record the actual human result separately when available.

## First Warp — `main.command.status.orientation`

**Initial Eventness.** Top-level `status` is absent. Bare `tree`, suffix-filtered `files`, config inspection, and selected-lane Warp queries are available. Record the current help, exit behavior, fixture paths and exact expected counts before changing command parsing.

**Predicted final Eventness.** From an unconfigured checkout, one `recur status` shows a bounded, source-labeled overview. The example path opens in one command. The subject drill-down respects the original scope. Under incomplete coverage the output states what was scanned and why it stopped. No project initialization or file edits are needed.

| Ordered slice | Depends on | Measurable gate |
| --- | --- | --- |
| 0. Baseline and contract | — | Preserve the current missing-command result and a passing legacy control. Freeze fixture totals, representative paths, JSON schema and follow-up arguments. |
| 1. Scope and vocabulary | 0 | Rust fixtures pass for default/custom separators, compound suffixes, ambiguity, explicit roots, and observed endings. Distinct path counts match the oracle. |
| 2. Bounded inventory | 1 | Counters reconcile; summary and drill-down agree. Adding excluded noise leaves counted rows and eligible visits unchanged. Content opens are zero and each budget failure is visible. |
| 3. CLI and navigation | 2 | Julia runs bare and scoped forms, checks text/JSON, six-row limit, omissions, exact sample paths, read-only snapshots and deterministic repeat output. |
| 4. Review and acceptance | 3 | Run affected existing Rust and Julia suites and the new status suite. Bind checked test evidence to the contract and tested inputs. Record the observed final Eventness separately, including deviations and the status of any human exercise. |

The baseline may be declared. Require nonzero executed checks, zero failed checks and zero skips for each new implementation gate. Report historical suite skips separately. Plan `stats`, trace inventory and `start` as independent follow-on Warps once the first overview's scope, coverage and navigation conventions have been exercised.
