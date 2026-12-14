<!-- recur-trace-v1
defines: main.release.security_029.project_writes.guide
consumer: main.release.security_029.project_writes
consumer: main.release.security_029.review
-->
# Project writes after the first security review

artifact.type = warp
warp.id = main.release.security-029.project-writes
warp.uuid = 01a275fd-9cdc-7627-9b8c-58db2294736b
warp.map = warps/main.release.security-029.project-writes.warp-map.json
pull.first = read warps/main.release.security-029.project-writes.contract.md
pull.then = compare warps/main.release.security-029.project-writes.initial.current.md with warps/main.release.security-029.project-writes.final.predicted.md
verify = recur warp show main.release.security-029.project-writes --json
observed.state = complete

Read the [observations](main.release.security-029.project-writes.verification.current.md) for tests and known limitations.
