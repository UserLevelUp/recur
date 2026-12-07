artifact.type = lane
defines: main.command.watch.board.cli
consumer: main.command.watch.board.contract

# Run a Watch board

A board is a local directory shared by a coordinator and its participants. Each
node owns a topic, a subscriber cursor and an inbox. A parent assigns a task to a
child. The child returns its result and evidence. The parent records its decision.
Each process can start, exit and resume independently. A script or model chooses
when to drain its inbox. Board commands never run the instructions in a message.

From the Recur repository, build with
`cargo build --locked --profile release-safe --bins`. This PowerShell example
opens a new board for a design decision and reviews one contribution.

```powershell
$watch = (Resolve-Path 'target/release-safe/recur-watch.exe').Path
$core = (Resolve-Path 'target/release-safe/recur.exe').Path
$board = (New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString()))).FullName
& $watch board create 'Design review' -d $board --confirm
& $watch board add-node engineering --parent root -d $board --confirm
$job = & $watch board assign --from root --to root.engineering --task feasibility --attempt 1 --body 'Assess the offline option and record the constraint.' -d $board --confirm | ConvertFrom-Json

$notice = & $watch board drain root.engineering -d $board --confirm | ConvertFrom-Json
$inbox = Join-Path $board 'nodes/root/engineering/inbox'
& $core trace-id $notice[0].trace_ids[0] -d $inbox
Set-Content -LiteralPath (Join-Path $board 'engineering.txt') -Value 'Simulated finding: the first sync needs a connection.'
$result = & $watch board reply $job.trace_id --attempt 1 --body 'Offline use can follow the first sync.' --evidence engineering.txt -d $board --confirm | ConvertFrom-Json

& $watch board drain root -d $board --confirm
& $watch board review $result.trace_id --decision accepted --reason 'First-sync constraint is recorded in the design.' -d $board --confirm
& $watch board show -d $board
```

For a second perspective, register `product` under `root` and give it its own
assignment and evidence. A manager can register a child under its own qualified
name and include the child's review receipt as evidence in its reply. The
coordinator can use `reviewed` for a contribution that needs further work,
`blocked` for a known obstacle, or `unresolved` when an external action's
outcome is unknown. Each decision is immutable. A new attempt
can carry revised evidence or a changed conclusion. Board review records a local
evaluation. A Warp gate has its own evidence and acceptance flow.

Use `board show --json` for structured tasks and findings, `recur watch topics`
to inspect subscriptions, and `recur trace-id ID -d INBOX` to locate a publication.
The board holds the message text, evidence paths and fingerprints. The returned
notification carries only trace IDs. File paths in references are relative to
the board. Changes to referenced evidence surface during review and inspection.

## Restart and isolation

Use the same `-d` directory and label to resume. Use another directory for a
fresh board, even when its label and role names repeat. `create` accepts
`--warp-uuid UUID --revision REVISION` for an optional project reference.
Omitting `--confirm` previews a write. Use the confirmed ID for later routing.

Repeat the same assignment, reply or review after an interrupted response.
Use `replay NODE --sequence N` under `recur-watch board` to read a committed
batch again. Use the original Eventness inputs when retrying a publication.
An external command with side effects needs its own recoverable record before
an agent repeats it. A new board starts with independent subscriptions and
attempts. All participants with write access are trusted local collaborators.
