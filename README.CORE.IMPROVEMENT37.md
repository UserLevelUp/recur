<!-- recur-trace-v1
defines: main.improvement.37
defines: main.improvement.37.status
defines: main.improvement.37.status.watch_runs
defines: main.improvement.37.status.watch_runs.liveness
defines: main.improvement.37.status.watch_runs.control
defines: main.improvement.37.stats
defines: main.improvement.37.trace_inventory
defines: main.improvement.37.start
defines: main.improvement.37.validation
defines: main.improvement.37.status_warp
defines: main.improvement.37.replay
consumer: main.improvement.29
consumer: main.improvement.34.discovery
consumer: main.improvement.35.brownfield_onboarding
consumer: main.improvement.35.eventness_history
consumer: main.improvement.36.experience_packet
consumer: main.command.watch.board
-->
# Project orientation with bare Recur commands.

**Core Improvement 37 · Design proposal · 2026-12-06 · Replay design added 2026-12-09**

A newcomer can type `recur tree` before knowing a project's vocabulary. Apply that pattern to four questions. **Build `recur status` first.** A path to a current work record can be useful immediately, even in a checkout with no capsules, declared trace IDs, or Warps.

**Implementation update.** The first Warp implements `recur status`, including
subject and marker filters, bounded coverage and JSON drill-downs. See the
[status Warp](warps/main.command.status.orientation.recur.md) for its gates.
The later bare commands, historical frame selector and Watch controls below are proposals.

The larger intent is to let someone **watch a Warp unfold** and make complex code changes easier for humans and agents to review. A maintainer might follow the implementation and tests. A reviewer might follow the decision, reported status and receipt. Each chooses a subject and layers according to their skills and interests. Start with the initial Eventness and the final state predicted for that Warp. Step through what the slices actually left behind. At any frame, the reader can show one layer, merge several, or open the evidence for the change. The final observed frame may fall short of the prediction. Preserve both so the next Warp can start from what was learned.

| Question | Proposed first command | What the user takes away |
| --- | --- | --- |
| What needs attention? | `recur status` | A subject, its recorded markers, and a file to read. For watch-run status, use `recur watch`. |
| What is this project made of? | `recur stats` | The major directories and file types, with counts |
| Which topics can I follow? | `recur trace-id` | A declared ID family, an example ID, and its evidence path |
| What should I open first? | `recur start` | An entry point the author named, with its source |

## What ships and what this adds

**Documentation and the expert skill are primary deliverables.** A newcomer or a fresh assistant should be able to reproduce the view from the published guidance. Keep the starting recipe near the top of the [Recur Expert skill](recur-expert/SKILL.md), route to it through the [Reveal capsule](docs/recur-expert.recur.md), and keep one executable example in the [playbook](julia-expert/references/recur-playbook.md#trace-and-merge-a-warp). Teach commands available now. Promote a proposed command into the starting recipe once it passes its CLI gate.

**Acceptance for the guidance.** From a fresh shell, discover the skill with `recur reveal recur-expert -d docs`, follow the playbook's `main.improvement.37.replay` trace and merge its results. The merged tree must take the reader to this design and the skill that consumes it. The original trace result must locate the supporting source line. In the release fixture, use `recur warp merge` to name a covered slice and the receipt reference for its gate. Label any missing receipt contents or historical inputs when explaining what was verified.

The installed Recur 0.2.8 used for this review supports bare `tree`. `stats` and `trace-id` require a pattern. `recur warp status LANE` assesses a selected lane. `recur reveal` lists capsules, and `recur-reveal next ID` prepares local guidance for a selected agent or persona. Top-level `status`, `start`, and the two patternless inventories below are proposals.

- **29** gives the companion responsibility for opinionated next-step packets. A project entry point can be useful before the user chooses a role. [Improvement 29](README.CORE.IMPROVEMENT29.md)
- **34** provides path discovery, scoped relationships and explicit declarations. The bare inventory should feed those existing commands and use the same declaration reader. [Improvement 34](README.CORE.IMPROVEMENT34.md) · [Trace-ID command](docs/main.command.trace-id.readme.md)
- **35** covers brownfield orientation and Eventness history. Multiple current markers and historical complete markers can coexist. Keep counts and provenance available for inspection. [Improvement 35](README.CORE.IMPROVEMENT35.md)
- **36** proposes experience packets that explain what a team has tried. These four views locate artifacts a packet can cite. [Improvement 36](README.CORE.IMPROVEMENT36.md)

## Replay Eventness one frame at a time

The ASCII drinks demo supplies the working model. A mug keeps its mask and cup while the fill changes from beer to water. A separate sparkle layer supplies ten frames. Demo 3 uses `recur merge` to select the layers, builds a manifest and then plays the rendered frames. The same idea applies to a Matrix-style scene with walkers and falling green characters: hold the scene at one frame and choose which layers to see, or keep the selection fixed and advance time. [ASCII drinks demo](demos/ascii-drinks/README.md) · [Layer selection and playback](demos/ascii-drinks/demo3.sh)

**Play three frames of Conway's Game of Life.** The demo writes a five-by-five board once. Julia computes a blinker and records the live cells for each generation separately. For each frame, two `recur tree` queries select the board and that generation. `recur merge --stdin` supplies the list of files that the renderer opens. The three live cells turn vertical and then horizontal again, so replay can be checked against an exact result. Follow `demo.life.replay` from the implementation to its optional test. [Demo](demos/game-of-life/demo.life.replay.jl) · [Replay test](julia-tests/main.demo.game-of-life.test.jl)

Run from the Recur checkout with Julia, JSON3 and `recur` on PATH (or set `RECUR_BIN`).

```powershell
julia demos/game-of-life/demo.life.replay.jl
julia julia-tests/runtests.jl --demo game-of-life
```

**One frame answers “what had we observed by this point?”** Give it a source revision or captured checkpoint and the exact map, contract revision, layer and evidence references available there. Keep predicted, reported, reviewed and checked states distinguishable. For a coding Warp, a source change, a reported test outcome and an independent review can arrive in different frames. Select a subject or trace ID across the sequence, hide a layer without changing the underlying Warp assessment, and follow a changed result to its receipt. Use recorded order where it exists. Expose concurrent or unknown order where history cannot distinguish it. Missing historical inputs make a frame partial.

**What works today.** Ordinary `recur merge` can assemble a hierarchy of selected artifact paths. `recur warp merge WARP` uses the map and accepted slice layers in the selected root to compute coverage and surface conflicts. I replayed the existing `demo.release` fixture in a temporary root on December 9, adding its authored layers one at a time. Coverage went from 0/3 to 1/3, 2/3 and 3/3. Reversing the two independent layers changed which slice appeared in the second frame and produced the same final coverage. This was a controlled replay of fixture inputs. The existing command reads the supplied root; the proposed follow-on would select and traverse historical frames. [Warp composition](docs/main.command.warp.readme.md) · [Fixture map](julia-tests/fixtures/warp-bubble-v1/complete/demo.release.warp-map.json)

**A spreadsheet example.** I tested four temporary revisions of a workbook and a separate review record. The subject was shot `S17`. A small adapter matched its worksheet rows by shot ID and exposed status and review as separate named layers for `recur merge`. The review values in this fixture are sample data.

| Frame | Sheet location | Workbook status | Review evidence |
| --- | --- | --- | --- |
| 1 | Row 2 | open | pending |
| 2 | Row 3 | open | pending |
| 3 | Row 3 | complete | pending |
| 4 | Row 3 | complete | checked |

A status-only replay shows one change, at frame 3. Adding the review layer shows why someone waited until frame 4. For a general adapter, retain each revision's row key, field, value and source location before merging paths. Today's tree output for two identical paths with different cell values retains the path and loses the two values. A repeated or missing row key should surface an ambiguous match. Recur's version commands already support configured CSV history. Native workbook extraction and a revision player are proposals. [Versioned subjects](docs/main.command.version.readme.md) · [Earlier frame and recomposition design](README.CORE.IMPROVEMENT15.md)

**Proposed follow-on Warp.** Start with two retained revisions and a captured receipt sequence. Project each frame with the existing merge commands, expose the source of every change, and allow stepping forward and backward. Test that replaying a receipt twice leaves coverage unchanged, independent arrival orders converge, and conflicting or stale inputs stay visible. Replay an early frame after adding a later receipt and require the identical earlier result. Use the workbook fixture to verify that reordering rows leaves the status layer unchanged. A user should be able to answer “when did the work first look complete, when did evidence arrive, and which receipt explains the gap?” Keep this history optional. The first status Warp below delivers a read-only view of the present on its original metadata budget.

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

**Filtering.** Propose `recur status --marker current` to show subjects with that exact recorded marker. Combine it with a subject and directory to list paths, for example `recur status main.sound --marker current -d .`. Match the case-sensitive marker spelling shown in the summary, including compound or project-defined markers such as `needs_open`. Apply all supplied filters together before counting, choosing sample paths or limiting rows. Preserve the marker and directory in drill-down arguments. A complete scan with zero matches returns an empty result and success. An incomplete scan still reports its coverage.

**Evidence labels.** A filename contributes a `recorded_marker`. In JSON, keep `subject_segments`, `record_count`, per-marker counts and policy sources, `sample_path`, `evidence_kind`, and `next_argv` on each subject row. The sum of the marker counts must equal that row's `record_count`. A board review has a decision, reason and receipt. A checked Warp gate has an explicit gate and a live evidence assessment. A status row counting ten `complete` filenames claims exactly ten matching records. When an explicit link is available, direct the reader to the receipt or `recur warp show WARP` for the separate assessment. Design v1 so its filename scan cannot emit a `checked` claim.

### Watch-run status — what have the watchers reported?

`recur watch` is the main app's read-only view of Watch Eventness. Use it to list runs, filter by name, or inspect a selected run and its latest observation. The existing `--filter '**.active'` also matches a stopped watcher whose ID ends in `.active`. Use the recorded `state` field for the proposed active overview. Show the observation time when the record provides it. The companion `recur-watch` runs subscriptions and owns the proposed live checks, policy decisions and process controls.

**Current behavior.** Bare `recur watch` lists every saved watcher status, including stopped coordinators. In the Recur checkout on December 7, it listed three stopped coordinators. The existing `recur watch list --filter '**.active'` returned no rows. A named filesystem watcher records its PID, watcher start time and last matching event. A dispatch coordinator records its Warp, pass count and active worker count. Neither record establishes that the same process is alive when a reader opens it. [Watch query](src/main_command_watch_query_impl.rs) · [Filesystem watcher](src/main_command_watch_impl.rs) · [Dispatch coordinator](src/recur_watch_dispatch.rs)

**Proposed view.** Give `recur status` a navigation hint, “Watch-run status: recur watch.” The hint costs zero additional reads. Bare `recur watch` reads the selected project's Watch Eventness and lists out-of-bounds runs first, then runs recorded as active, ordered by full run ID within each group. Count each run once. Show its operation or Warp, reason when flagged, and a drill-down such as `recur watch status RUN_TRACE_ID`. Keep the six-row display limit, identify omitted counts and summarize stopped runs in one line. For the observed checkout the proposed text is “No watches recorded as active. 3 stopped. Run `recur watch list` to see all 3.” Explicit `list`, its filters, friendly-name `status` lookups and existing JSON consumers retain their current behavior. The core query reads records and exits.

**One identity per launch.** Have `recur-watch` mint a trace ID such as `watch.run.r<uuid7hex>` for each managed process. A restart gets a new ID even under the same friendly name, board or parent Warp. Put the operation, optional parent trace ID, host, PID, OS process creation identity, start time, expected check-in interval and optional hard lifetime in the run's Eventness. A board task or thread can have its own trace ID and link to the owning run. Only the managed process has a process-stop policy. Keep the full run ID on requests and outcomes so a delayed request for one launch can be explained after the next. [Watch board model](docs/main.command.watch.board.readme.md)

**Proposed companion command.** `recur-watch check RUN_TRACE_ID` answers “Can this exact watch respond now?” It works on demand with built-in defaults before initialization. The companion resolves the run in the selected project, verifies the local process creation identity, then sends a fresh, single-use challenge over a local control channel bound to that launch. The watch loop must acknowledge that challenge within the deadline, even when no files are changing. A helper thread may deliver the request, but only the loop that services the watch can acknowledge it. The probe leaves application files, board messages and subscription cursors untouched.

Propose one attempt with a five-second response window by default. A project can tune `response_timeout_ms` under `[watch.liveness]` in `.recur/config.toml`. Measure elapsed time with a monotonic clock. Accept a reply only for the same run and challenge before the deadline. Record the run ID, check ID, observation time, elapsed time, effective timeout, verdict and reason in Eventness, and return them with `--json`. A fresh reply yields `responsive`; silence from an identified process yields `unresponsive`; a confirmed exit yields `exited`. A reused PID, remote host, legacy record or inaccessible control channel yields `unverified` with the specific reason.

Core `recur watch status RUN_TRACE_ID` can display “responded at TIME” from the latest receipt and give the exact companion command to check again. Keep responsiveness and outstanding work visible together. A coordinator can answer in 20 ms while a worker result is ten minutes overdue. A timeout flags the run for inspection. A hard-lifetime policy or an explicit operator request can initiate shutdown.

| Observation made by `recur-watch` | What the companion records or does |
| --- | --- |
| Check-in is current, zero matching file events | Record **active** with the last check-in. Long-lived watches can omit a hard deadline. |
| A check-in or an explicitly expected result is overdue | Record **out of bounds**, the missed expectation and when it was due. Core can filter that recorded verdict. The coordinator can follow the expected result's trace ID. |
| The configured hard lifetime has expired | Record **out of bounds** with reason `lifetime_expired`. Under the run's configured policy, `recur-watch` requests graceful shutdown, waits the grace period, then may force-stop the same owned process if it is still running. |
| The process exited, its PID was reused, or ownership cannot be verified | Record the observed exit, identity mismatch or unknown ownership. A mismatch or unknown ownership leaves the current process alone. Legacy records remain inspectable with their recorded state and unknown liveness. |

The companion records check-ins independently of file traffic. Evaluate soft deadlines against an explicit observation time and enforce a hard lifetime using elapsed time at the supervisor. Immediately before stopping, verify the run and ownership through the same OS process handle used for the action, or an equivalent race-safe mechanism. The status file alone grants no authority to signal a PID. Record the reason, stop request, observed outcome and run trace ID in Eventness. A coordinator's lifetime applies only to its own process. Per-worker lifetimes belong to their respective runs.

**Proposed companion controls.** Use the full run trace ID shown by `recur watch`. Both commands preview the target, operation and effective policy. Add `--confirm` to apply. The proposed `cancel` spelling is an alias for `stop` on a managed process.

| Operator intent | Command | Completion evidence |
| --- | --- | --- |
| Stop a wayward run and keep it stopped | `recur-watch stop RUN_TRACE_ID --confirm` | Record an intentional stop and suppress automatic restart for that run. Request graceful exit and wait the configured grace period. If still running, escalate only when policy permits and ownership is verified. Report `stopped` only after observing exit. If exit cannot be established, report the reason and leave the request inspectable. |
| Replace a run and resume watching | `recur-watch restart RUN_TRACE_ID --confirm` | Establish that the old launch exited, then use its saved managed launch settings to start one successor with a new run ID. Link both runs in Eventness. Report `restarted` after the successor answers its own liveness probe. A failed launch or probe records which step failed and whether a successor may still be running. |

Serialize control requests per run. Persist the requested action and, for restart, reserve the successor ID before launching. A retry after a lost response looks up that successor and returns or reconciles its receipt. If ownership is uncertain, surface the unresolved action. A delayed stop for A always addresses A, including after B succeeds it. Automatic restart is opt-in companion policy with a finite retry budget and backoff. An intentional stop cancels pending automatic retries.

Keep the board, logical subscription and committed cursor when replacing a watcher. If a dispatch coordinator restarts, it inspects existing attempts before scheduling. Stopping a coordinator leaves independently managed workers under their own run IDs. An interrupted external action can be inspected through the existing Warp recovery flow. [Topic cursor recovery](docs/main.command.watch.eventness.readme.md) · [Dispatch attempt recovery](docs/main.command.warp.dispatch.readme.md)

**Follow-on Watch Warp gates.** Use a fake clock and process supervisor in Rust to cover a quiet healthy run, missed check-in, overdue reply, indefinite watch, and the hard deadline plus grace boundary. Assert the exact reason and which process actions occurred. Use Julia CLI fixtures to verify the empty view, mixed active/stopped/out-of-bounds ordering, legacy records, one-command lookup and query purity. For the decisive restart test, launch disposable watcher A, restart as B under the same name, then deliver A's delayed stop request. B must answer a fresh check-in and A's trace must explain the outcome. Simulate PID reuse deterministically in Rust. Exercise graceful exit and forced termination only on fixture-owned children and assert the recorded exit. These gates belong to the Watch follow-on. The first status Warp below can ship the navigation hint on its existing metadata-only budget.

For the companion check, have Julia start a quiet fixture watcher, call `recur-watch check`, then read the same check ID and verdict through core `recur watch status`. Pause the fixture's watch loop while its process and control channel stay alive. The next check must time out, leave the child running and leave its subscription cursor unchanged. With a fake clock, verify that a replayed answer, a late answer and a reply from replacement B cannot satisfy A's new challenge. Run core's list, filter and status queries against a saved fixture with the companion offline. Each must return the recorded observation, issue zero probes and leave the Eventness files byte-identical.

For control, use fixture-owned children to verify that preview leaves A running, confirmed cancellation observes its exit, and a separately managed worker remains responsive. Submit two restarts for the same A and simulate losing the response after B launches. Require exactly one successor ID and one live replacement. Verify B resumes from the committed cursor and a recovered coordinator leaves a still-running attempt alone. Exercise launch failure, a successor that never answers, and an intentional stop during retry backoff. Verify the recorded outcome and the number of launches for each case.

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
| **Status filters** | Extend that fixture with `main.soundtrack.x.current.md`. Marker-only `current` yields three records in two subjects. `main.sound --marker current` returns exactly the two sound paths in both text and JSON. `main.sound --marker todo` returns zero. In the custom vocabulary fixture, `main_sound --marker needs_open` selects only the compound-marker path. Check that a filtered summary's drill-down reproduces its count under the same directory and scan budget. |
| **Watch filters** | With the companion offline, seed recorded states `sound.mix.active`, `sound.edit.stopped` and `art.render.active` (watch ID followed by state). Core `watch list --filter '**.active'` returns the two active IDs, `'sound.**'` returns both sound IDs and `'sound.*.active'` returns only `sound.mix`. An unmatched filter succeeds with zero rows. Assert the same selected IDs in text and JSON and unchanged file contents. |
| **Vocabulary and scope** | Set the lane separator to `_`, current suffix to `_open.md`, and todo suffix to `_needs_open.md`. For `main_sound_a_open.md` and `main_sound_b_needs_open.md`, expect one current and one todo in `main_sound`; the longer suffix wins. Test a literal unmapped `recurring` ending, conflicting mappings, a short subject and a same-named sibling lane. Assert literal marker, policy source, segment boundary, and zero sibling paths under explicit `-d`. |
| **Noise, omissions and partial coverage** | Add 2,000 files beneath an excluded generated directory. Assert identical counted rows, zero opens in that subtree, and zero content opens for status/stats. Generate eight eligible groups; default shows six and omits two, `--all` shows eight. Force a small entry or byte limit and inject a read failure; assert partial coverage and a stable diagnostic even with zero matches. |
| **Stats and trace inventory** | In a tiny tree with mixed-case extensions and one extensionless file, both stats dimensions must reconcile to total files. Two Markdown files declaring three IDs from one family must report two files and three IDs even with a repeated role. A prose-only match contributes zero. Check the example ID/path/line and execute the returned argument array. |
| **Entry points** | Exercise README only, no README, fenced links, a path with spaces, duplicate labels, alternate labels, missing targets, an external URL, and a path escaping the scope. Check author order, exact source lines, bounded reads and which paths can actually be opened. |
| **Compatibility and purity** | Compare existing `tree`, patterned `stats`, patterned/scoped `trace-id`, `reveal` and `warp status` against pinned behavior on their current fixtures. Preserve JSON schemas, stdout/stderr and exits; normalize only temporary absolute path prefixes and platform newlines in cross-platform snapshots. Compare before/after filesystem inventories and byte hashes. Under identical arguments, reversing file creation order must produce byte-identical output for each new view. |

Use Rust unit tests for segmentation, counters, stable ordering and a walker/reader with observable entry and byte counts. Use Julia subprocess tests against the public CLI for parsing, text and JSON, scopes, real paths, exit codes and absence of writes. Use a deterministic injected failure for portable error coverage; permissions and wall-clock thresholds make poor cross-platform pass conditions here. Core fixtures live with Recur. HOA is an optional, read-only usability exercise. Any future HOA demo suite runs only when explicitly selected.

**Newcomer check.** Record two tasks separately: open the pilot, and find the evidence behind one current sound item. Give the participant only the bare command for each task. Record their next command, the file reached, and what they think the row proves. Pass each task when one further command reaches the intended artifact and the participant identifies its basis (README link or filename marker). A CLI test can prove the path resolves; record the actual human result separately when available.

## First Warp — `main.command.status.orientation`

This five-slice Warp is declared. Run `recur warp slices main.command.status.orientation` for readiness or `recur warp merge main.command.status.orientation --json` for coverage and evidence. [Contract](warps/main.command.status.orientation.contract.md) · [Initial Eventness](warps/main.command.status.orientation.initial.current.md) · [Predicted final Eventness](warps/main.command.status.orientation.final.predicted.md) · [Map](warps/main.command.status.orientation.warp-map.json)

**Initial Eventness.** Top-level `status` is absent. Bare `tree`, suffix-filtered `files`, config inspection, and selected-lane Warp queries are available. Record the current help, exit behavior, fixture paths and exact expected counts before changing command parsing.

**Predicted final Eventness.** From an unconfigured checkout, one `recur status` shows a bounded, source-labeled overview. The example path opens in one command. The subject drill-down respects the original scope. Under incomplete coverage the output states what was scanned and why it stopped. No project initialization or file edits are needed.

| Ordered slice | Depends on | Measurable gate |
| --- | --- | --- |
| 0. Baseline and contract | — | Preserve the current missing-command result and a passing legacy control. Freeze fixture totals, representative paths, JSON schema and follow-up arguments. |
| 1. Scope and vocabulary | 0 | Rust fixtures pass for default/custom separators, compound suffixes, ambiguity, explicit roots, and observed endings. Distinct path counts match the oracle. |
| 2. Bounded inventory | 1 | Counters reconcile; summary and drill-down agree. Adding excluded noise leaves counted rows and eligible visits unchanged. Content opens are zero and each budget failure is visible. |
| 3. CLI and navigation | 2 | Julia runs bare, subject-only, marker-only and combined status queries. Check the filter fixtures, text/JSON agreement, six-row limit, omissions, exact sample paths, read-only snapshots and deterministic repeat output. |
| 4. Review and acceptance | 3 | Run affected Rust and Julia suites and the new status suite, update the expert skill with the verified invocation, and exercise the guidance acceptance above. Bind results to the contract and tested inputs. Record observed final Eventness, deviations and the outcome of any human exercise. |

The baseline may be declared. Require nonzero executed checks, zero failed checks and zero skips for each new implementation gate. Report historical suite skips separately. Plan `stats`, trace inventory and `start` as independent follow-on Warps once the first overview's scope, coverage and navigation conventions have been exercised.
